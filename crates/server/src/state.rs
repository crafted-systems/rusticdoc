use std::sync::Arc;
use std::time::Instant;

use rusticdoc_core::config::RenderMode;
use rusticdoc_core::render::Renderer;
use rusticdoc_core::{Config, Engines, Pipeline};

use crate::metrics::Metrics;

/// Office templates' tags by the SHA-256 of the file.
pub type OfficeTags = Arc<std::sync::Mutex<std::collections::HashMap<[u8; 32], Arc<Vec<String>>>>>;

/// Shared by every handler. Cheap to clone.
#[derive(Clone)]
pub struct AppState {
    pub config: Arc<Config>,
    pub engines: Arc<Engines>,
    pub pipeline: Pipeline,
    pub metrics: Arc<Metrics>,
    pub started: Instant,
    /// What an outbound URL must get past.
    pub url_policies: crate::webhook::UrlPolicies,
    /// Places for webhook jobs.
    pub jobs: crate::jobs::JobLimiter,
    /// Room for request bodies held in memory.
    pub admission: crate::admission::Admission,
    /// The loaded fonts and stand-in rules, scanned on first use and again on
    /// a reload or a change to the stored fonts. HTML layout shares it.
    pub fonts: rusticdoc_core::fonts::FontCatalog,
    /// The signature of the fonts and rules directories, and when a reload last ran.
    pub fonts_reload: Arc<tokio::sync::Mutex<Option<(String, Instant)>>>,
    /// Uploaded templates and fonts, when `RUSTICDOC_STORE` names a place.
    pub store: Option<Arc<rusticdoc_core::store::Store>>,
    /// True once this replica's copy of the stored fonts is complete, which is
    /// what `/ready` waits for: documents rendered before it would silently use
    /// a fallback font.
    pub fonts_synced: Arc<std::sync::atomic::AtomicBool>,
    /// Where templates and pages find the assets they name.
    pub assets: rusticdoc_core::assets::AssetDirs,
    /// The asset libraries requests brought.
    pub libraries: rusticdoc_core::libraries::Libraries,
    /// The font libraries requests brought.
    pub font_libraries: rusticdoc_core::libraries::FontLibraries,
    /// True once this replica's copy of the stored assets is complete, which
    /// `/ready` waits for too: without it documents would lack their logos.
    pub assets_synced: Arc<std::sync::atomic::AtomicBool>,
    /// One asset upload at a time, for the same reason as fonts.
    pub asset_uploads: Arc<tokio::sync::Semaphore>,
    /// One font upload at a time: unpacking holds a whole package in memory.
    pub font_uploads: Arc<tokio::sync::Semaphore>,
    /// The translation dictionaries in `RUSTICDOC_TRANSLATIONS_DIR`.
    pub dictionaries: Arc<rusticdoc_core::dictionaries::Dictionaries>,
    /// The EN 16931 validator `RUSTICDOC_EINVOICE_VALIDATOR_URL` names.
    pub xml_validator: Option<crate::validator::XmlValidator>,
    /// The tags of Office templates seen lately, by the SHA-256 of the file,
    /// so finding the partials of a stored template reads it once.
    pub office_tags: OfficeTags,
}

impl AppState {
    pub fn new(config: Config) -> Self {
        let mut engines = Engines::from_config(&config);
        // Timestamps and validation data go out under the outbound rules.
        engines.signing.set_outbound(Arc::new(
            crate::signing::PolicyOutbound::from_config(&config)
                .expect("patterns are checked before the service starts"),
        ));
        let engines = Arc::new(engines);
        let libreoffice = engines.libreoffice.clone();
        let renderer = match config.render_mode {
            RenderMode::InProcess => Renderer::in_process(),
            RenderMode::Isolated => Renderer::isolated(
                config
                    .render_worker_bin
                    .clone()
                    .unwrap_or_else(|| "rusticdoc".into()),
                config.render_memory,
                config.render_workers,
            ),
        };
        // HTML layout in the workers sees the mounted fonts and the stored ones,
        // as LibreOffice does.
        let mut font_dirs = vec![config.fonts_dir.clone()];
        if config.store.is_some() {
            font_dirs.push(config.font_cache_dir.clone());
        }
        let renderer = match renderer
            .clone()
            .with_font_dirs(&font_dirs, config.font_rules_dir.as_deref())
        {
            Ok(renderer) => renderer,
            Err(e) => {
                tracing::warn!(error = %e, "HTML layout uses the system fonts only");
                renderer
            }
        };
        let mut assets = config.asset_dirs();
        if let Some(dir) = &assets.stored
            && let Err(e) = rusticdoc_core::store::prepare_asset_copy(dir)
        {
            tracing::error!(dir = %dir.display(), error = %e, "stored assets are not used");
            assets.stored = None;
        }
        let fonts = rusticdoc_core::fonts::FontCatalog::new(config.catalog_dirs());
        let pipeline = Pipeline::new(engines.clone(), config.api_timeout)
            .with_max_output(config.max_render_bytes)
            .with_fonts(fonts.clone())
            .with_renderer(renderer)
            .with_assets(assets.clone());
        Self {
            url_policies: crate::webhook::UrlPolicies::from_config(&config)
                .expect("patterns are checked before the service starts"),
            jobs: crate::jobs::JobLimiter::new(config.max_async_jobs),
            admission: crate::admission::Admission::new(config.max_inflight_bytes),
            store: config.store.as_deref().map(|url| {
                Arc::new(
                    rusticdoc_core::store::Store::open(url)
                        .expect("the store is checked before the service starts"),
                )
            }),
            fonts_synced: Default::default(),
            assets,
            libraries: rusticdoc_core::libraries::Libraries::new(config.max_asset_library_space),
            font_libraries: rusticdoc_core::libraries::FontLibraries::new(
                config.max_font_library_space,
            ),
            assets_synced: Default::default(),
            asset_uploads: Arc::new(tokio::sync::Semaphore::new(1)),
            font_uploads: Arc::new(tokio::sync::Semaphore::new(1)),
            dictionaries: Arc::new(
                rusticdoc_core::dictionaries::Dictionaries::open(config.translations_dir.clone())
                    .unwrap_or_else(|e| {
                        // `Config::check` refuses this before `serve` starts.
                        tracing::error!(error = %e, "translations not loaded");
                        rusticdoc_core::dictionaries::Dictionaries::none()
                    }),
            ),
            xml_validator: crate::validator::XmlValidator::from_config(&config),
            office_tags: Arc::default(),
            config: Arc::new(config),
            engines,
            pipeline,
            metrics: Arc::new({
                let metrics = Metrics::new();
                metrics.watch(libreoffice);
                metrics
            }),
            started: Instant::now(),
            fonts,
            fonts_reload: Default::default(),
        }
    }
}
