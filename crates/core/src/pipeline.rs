//! The pipeline: template stage, then the steps in order.

use std::sync::Arc;
use std::time::{Duration, Instant};

use crate::config::Config;
use crate::convert::{ConvertOptions, LibreOffice};
use crate::error::{Error, Result};
use crate::job;
use crate::job::{Document, Format, Output, PdfaLevel, RenderRequest, Step};
use crate::limits;
use crate::pdfops::MultiEngine;
use crate::pdfops::sign::Signing;
use crate::render::Renderer;
use crate::template;

/// The engines the service found at start. Absent engines make their steps
/// fail with [`Error::EngineUnavailable`] rather than stopping the service.
#[derive(Debug, Default)]
pub struct Engines {
    pub libreoffice: Option<LibreOffice>,
    /// PDF operations, tried in order: lopdf, then qpdf and pdfcpu when
    /// configured.
    pub pdf: MultiEngine,
    /// `RUSTICDOC_CONVERT_DISABLED`: conversion steps refuse.
    pub office_routes_disabled: bool,
    /// The keys for cryptographic signatures, from `RUSTICDOC_SIGNING_*`, and
    /// what levels beyond B-B need. Without a key, `sign` steps answer 503.
    pub signing: Signing,
}

impl Engines {
    pub fn from_config(config: &Config) -> Self {
        Self {
            libreoffice: config.libreoffice_bin.clone().map(|bin| {
                let pool = LibreOffice::new(bin, config.workers)
                    .with_max_jobs(config.libreoffice_max_jobs)
                    .with_max_disk(config.libreoffice_max_disk)
                    .with_memory(config.engine_memory)
                    .with_sandbox(!config.libreoffice_sandbox_disabled)
                    .with_fonts_dir(config.fonts_dir.clone());
                let pool = match &config.font_rules_dir {
                    Some(dir) => pool.with_rules_dir(dir.clone()),
                    None => pool,
                };
                if config.store.is_some() {
                    pool.with_fonts_dir(config.font_cache_dir.clone())
                } else {
                    pool
                }
            }),
            pdf: MultiEngine::standard(
                config.qpdf_bin.clone(),
                config.pdfcpu_bin.clone(),
                config.engine_memory,
            )
            .with_lists(
                config.qpdf_bin.clone(),
                config.pdfcpu_bin.clone(),
                config.engine_memory,
                &config.engine_orders,
            ),
            office_routes_disabled: config.convert_disabled,
            // `Config::check` has refused a key that does not load before a
            // service starts; a library or CLI caller that skipped it gets no
            // signer and a 503 that says why.
            signing: config.signing().unwrap_or_else(|problem| {
                tracing::error!("{problem}");
                Signing::default()
            }),
        }
    }

    /// What `/v1/version` reports.
    pub fn describe(&self) -> serde_json::Value {
        serde_json::json!({
            "libreoffice": self.libreoffice.as_ref().map(|l| l.bin().display().to_string()),
            "pdf": self.pdf.names(),
            "templates": { "text": template::TEXT_FORMATS, "office": template::OFFICE_FORMATS },
            "signing": self.signing.is_configured(),
        })
    }

    /// Refuses a step list before any work is done: `sign` must come last,
    /// cannot be combined with `encrypt`, and needs a key.
    pub fn check_steps(&self, steps: &[Step]) -> Result<()> {
        check_steps(steps)?;
        // After `ubl` the document is XML, and `sign` makes an XAdES signature.
        let xml = steps.iter().any(|s| matches!(s, Step::Ubl { .. }));
        for step in steps {
            if let Step::Sign { options } = step {
                if xml {
                    self.signing.check_xml(options)?;
                } else {
                    self.signing.check(options)?;
                }
            }
        }
        Ok(())
    }

    fn libreoffice(&self) -> Result<&LibreOffice> {
        if self.office_routes_disabled {
            return Err(Error::EngineUnavailable(
                "LibreOffice conversion is disabled on this service".into(),
            ));
        }
        self.libreoffice.as_ref().ok_or_else(|| {
            Error::EngineUnavailable(
                "LibreOffice is not configured; set RUSTICDOC_LIBREOFFICE_BIN".into(),
            )
        })
    }
}

/// Most steps one request may run.
pub const MAX_STEPS: usize = 50;
/// Most documents one request may have in flight after splits.
pub const MAX_DOCUMENTS: usize = 1_000;

#[derive(Debug, Clone)]
pub struct Pipeline {
    engines: Arc<Engines>,
    timeout: Duration,
    /// Most bytes a text template may write.
    max_output: usize,
    /// Where template code runs.
    renderer: Renderer,
    assets: rusticdoc_template::assets::AssetDirs,
    /// The fonts and stand-in rules, for HTML layout's stand-ins.
    fonts: Option<crate::fonts::FontCatalog>,
}

impl Pipeline {
    pub fn new(engines: Arc<Engines>, timeout: Duration) -> Self {
        Self {
            engines,
            timeout,
            max_output: crate::limits::DEFAULT_MAX_RENDER_BYTES,
            renderer: Renderer::in_process(),
            assets: Default::default(),
            fonts: None,
        }
    }

    /// Gives HTML layout the stand-ins LibreOffice would draw with, for fonts
    /// a page names that the service lacks.
    pub fn with_fonts(mut self, fonts: crate::fonts::FontCatalog) -> Self {
        self.fonts = Some(fonts);
        self
    }

    pub fn with_max_output(mut self, bytes: usize) -> Self {
        self.max_output = bytes;
        self
    }

    pub fn with_renderer(mut self, renderer: Renderer) -> Self {
        self.renderer = renderer;
        self
    }

    /// Where HTML pages find the images and stylesheets they name.
    pub fn with_assets(mut self, assets: rusticdoc_template::assets::AssetDirs) -> Self {
        self.assets = assets;
        self
    }

    pub fn renderer(&self) -> &Renderer {
        &self.renderer
    }

    pub fn engines(&self) -> &Engines {
        &self.engines
    }

    /// Runs the request. The caller applies the overall time limit; each
    /// engine call gets the configured timeout on its own.
    ///
    /// Documents flow as a list: `split` fans one out into several, and
    /// every later step runs on each; `merge` collapses them again. Several
    /// documents at the end come back as a ZIP.
    pub async fn run(&self, req: RenderRequest) -> Result<Output> {
        let started = Instant::now();
        let mut timings: Vec<(String, u128)> = Vec::new();
        req.convert_options.validate()?;
        if req.steps.len() > MAX_STEPS {
            return Err(Error::InvalidRequest(format!(
                "{} steps is more than the {MAX_STEPS} one request may run",
                req.steps.len()
            )));
        }
        self.engines.check_steps(&req.steps)?;

        let has_data = !is_empty_object(&req.data);
        let ext = req.template.extension();
        let first = if !req.templating {
            req.template.clone()
        } else if has_data || template::is_text_template(&ext) {
            // Rendering is CPU work on client code: it runs in a worker or off
            // the async threads, and its output is capped as it is written.
            self.renderer
                .render(
                    &req.template,
                    &req.data,
                    &req.ctx,
                    self.max_output,
                    self.timeout,
                    &req.render_options,
                )
                .await?
        } else if template::is_office_format(&ext) {
            // An Office file with no data is rendered when it holds tags, so a
            // caller who forgot the data, or sent it under the wrong name, hears
            // which value is missing instead of getting the template back. A
            // file with no tags is a plain document on its way to the steps,
            // and goes on as it came.
            let mut session = self.renderer.session(self.timeout).await?;
            if session.tags(&req.template).await?.is_empty() {
                req.template.clone()
            } else {
                session
                    .render(
                        &req.template,
                        &req.data,
                        &req.ctx,
                        self.max_output,
                        &req.render_options,
                    )
                    .await?
            }
        } else {
            req.template.clone()
        };
        timings.push(("template".into(), started.elapsed().as_millis()));

        let mut current: Vec<Document> = vec![first];
        let mut extra: Vec<Document> = req.extra.clone();
        let timeout = self.timeout;
        for (at, step) in req.steps.iter().enumerate() {
            let t = Instant::now();
            let options = options_for(&req.steps, at, &req.convert_options)?;
            current = match step {
                Step::Merge => {
                    let mut docs = std::mem::take(&mut current);
                    docs.append(&mut extra);
                    if docs.len() == 1 && docs[0].extension() == "pdf" {
                        docs
                    } else {
                        vec![self.engines.pdf.merge(&docs, timeout).await?]
                    }
                }
                Step::Split { mode } => {
                    let mut out: Vec<Document> = Vec::new();
                    let mut produced = 0;
                    for doc in &current {
                        let parts = self.engines.pdf.split(doc, mode, timeout).await?;
                        for part in &parts {
                            limits::charge_output(
                                &mut produced,
                                part.bytes.len(),
                                limits::MAX_OUTPUT_BYTES,
                            )?;
                        }
                        out.extend(parts);
                        if out.len() > MAX_DOCUMENTS {
                            return Err(Error::InvalidRequest(format!(
                                "splitting would leave more than {MAX_DOCUMENTS} documents in flight"
                            )));
                        }
                    }
                    out
                }
                _ => {
                    // A step that adds to each document (an underlay's base, a
                    // stamp) multiplies across many: the step's outputs share one
                    // budget, as split's parts do.
                    let mut out = Vec::with_capacity(current.len());
                    let mut produced = 0;
                    for doc in &current {
                        let next = self.one(step, doc, &options).await?;
                        limits::charge_output(
                            &mut produced,
                            next.bytes.len(),
                            limits::MAX_OUTPUT_BYTES,
                        )?;
                        out.push(next);
                    }
                    out
                }
            };
            timings.push((step.name().into(), t.elapsed().as_millis()));
        }

        let stem = req.output_name.clone().unwrap_or_else(|| {
            std::path::Path::new(&req.template.name)
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("document")
                .to_string()
        });
        let result = match current.len() {
            0 => {
                return Err(Error::Engine {
                    engine: "pipeline",
                    message: "no document left".into(),
                });
            }
            1 => {
                let doc = current.remove(0);
                Document::new(format!("{stem}.{}", doc.extension()), doc.bytes)
            }
            _ => {
                let parts: Vec<Document> = current
                    .into_iter()
                    .enumerate()
                    .map(|(i, d)| {
                        Document::new(format!("{stem}_{}.{}", i + 1, d.extension()), d.bytes)
                    })
                    .collect();
                job::zip_off_thread(&stem, parts, timeout).await?
            }
        };
        tracing::info!(
            output = %result.name,
            total_ms = started.elapsed().as_millis(),
            ?timings,
            "pipeline finished"
        );
        Ok(Output {
            name: result.name.clone(),
            content_type: result.content_type(),
            bytes: result.bytes,
            timings,
        })
    }

    /// True when Fagus lays out `doc`: HTML, Fagus chosen, and no PDF/A or
    /// PDF/UA-2, which LibreOffice writes.
    fn fagus_takes(&self, doc: &Document, options: &ConvertOptions) -> bool {
        crate::html::is_html(doc)
            && options.html_engine == crate::html::HtmlEngine::Fagus
            && options.pdfa.is_none()
            && options.pdfua_level != crate::job::PdfuaLevel::Ua2
    }

    /// HTML to PDF in the render workers, with the request's assets and fonts.
    async fn fagus(
        &self,
        doc: &Document,
        options: &ConvertOptions,
        pdfua: bool,
    ) -> Result<Document> {
        if self.engines.office_routes_disabled {
            return Err(Error::EngineUnavailable(
                "conversion is disabled on this service".into(),
            ));
        }
        let assets: Vec<Document> = options
            .assets
            .iter()
            .map(|(name, bytes)| Document::new(name.clone(), bytes.clone()))
            .chain(
                options
                    .fonts
                    .iter()
                    .map(|(name, bytes)| Document::new(name.clone(), bytes.clone())),
            )
            .collect();
        let stand_ins = match &self.fonts {
            Some(fonts) => match fonts.get().await {
                Ok(catalog) => catalog.stand_ins.clone(),
                Err(e) => {
                    tracing::warn!(error = %e, "HTML layout runs without stand-in fonts");
                    Vec::new()
                }
            },
            None => Vec::new(),
        };
        let html_options = crate::html::HtmlOptions {
            landscape: options.landscape,
            paper_size: options.page_size(),
            margins: options.margins,
            pdfua,
            library: rusticdoc_template::assets::AssetDirs {
                sent: options.sent_assets.clone(),
                ..self.assets.clone()
            },
            stand_ins,
            library_fonts: options
                .font_library
                .as_ref()
                .map(|library| library.fonts().to_vec())
                .unwrap_or_default(),
        };
        let pdf = self
            .renderer
            .html_to_pdf(doc, &assets, &html_options, self.timeout)
            .await?;
        Ok(Document::new(doc.with_extension("pdf"), pdf))
    }

    /// An HTML page as one HTML file or one email, with no engine: its
    /// assets, sent or held by the service, go inside it. LibreOffice would
    /// rewrite the page's markup, which an email's author chose with care.
    async fn pack_page(
        &self,
        doc: &Document,
        packed: crate::htmlpack::Packed,
        options: &ConvertOptions,
        ext: &str,
    ) -> Result<Document> {
        if self.engines.office_routes_disabled {
            return Err(Error::EngineUnavailable(
                "conversion is disabled on this service".into(),
            ));
        }
        let html = doc.bytes.clone();
        let sent = options.assets.clone();
        let library = rusticdoc_template::assets::AssetDirs {
            sent: options.sent_assets.clone(),
            ..self.assets.clone()
        };
        let bytes =
            tokio::task::spawn_blocking(move || page_with_assets(&html, &sent, &library, packed))
                .await
                .map_err(|e| Error::Engine {
                    engine: "html",
                    message: e.to_string(),
                })??;
        Ok(Document::new(doc.with_extension(ext), bytes))
    }

    /// One document through one step; `Merge` and `Split` are handled by
    /// the caller because they change the number of documents.
    async fn one(&self, step: &Step, doc: &Document, options: &ConvertOptions) -> Result<Document> {
        let t = self.timeout;
        let pdf = &self.engines.pdf;
        Ok(match step {
            Step::Convert { to: Format::Pdf } if self.fagus_takes(doc, options) => {
                self.fagus(doc, options, options.pdfua).await?
            }
            Step::Convert { to } if crate::html::is_html(doc) && to.packed().is_some() => {
                let packed = to.packed().expect("checked");
                self.pack_page(doc, packed, options, to.extension()).await?
            }
            Step::Convert { to } => {
                check_convertible(doc)?;
                self.engines
                    .libreoffice()?
                    .convert_with(doc, *to, options, t)
                    .await?
            }
            Step::Pdfua if self.fagus_takes(doc, options) => self.fagus(doc, options, true).await?,
            Step::Pdfa { level } => {
                check_convertible(doc)?;
                let mut o = options.clone();
                o.pdfa = Some(*level);
                self.engines
                    .libreoffice()?
                    .convert_with(doc, Format::Pdf, &o, t)
                    .await?
            }
            Step::Pdfua => {
                check_convertible(doc)?;
                let mut o = options.clone();
                o.pdfua = true;
                self.engines
                    .libreoffice()?
                    .convert_with(doc, Format::Pdf, &o, t)
                    .await?
            }
            Step::Watermark { overlay } => pdf.watermark(doc, overlay, t).await?,
            Step::Stamp { overlay } => pdf.stamp(doc, overlay, t).await?,
            Step::Underlay { base, name } => underlay(doc, base, name, t).await?,
            Step::Rotate { rotation, pages } => pdf.rotate(doc, *rotation, pages, t).await?,
            Step::Flatten => pdf.flatten(doc, t).await?,
            Step::Optimize => pdf.optimize(doc, t).await?,
            Step::Bookmarks { bookmarks } => pdf.write_bookmarks(doc, bookmarks, t).await?,
            Step::Metadata { metadata } => pdf.write_metadata(doc, metadata, t).await?,
            Step::Embed { files } => pdf.embed(doc, files, t).await?,
            Step::Facturx { xml, profile } => pdf.facturx(doc, xml, *profile, t).await?,
            Step::Orderx { xml, profile, kind } => pdf.orderx(doc, xml, *profile, *kind, t).await?,
            Step::Ubl { xml } => ubl(doc, xml, t).await?,
            Step::Encrypt {
                user_password,
                owner_password,
            } => pdf.encrypt(doc, user_password, owner_password, t).await?,
            Step::Sign { options } => self.engines.signing.sign(doc, options, t).await?,
            Step::Merge | Step::Split { .. } => unreachable!("handled by run"),
        })
    }
}

/// Lays every page of `doc` over the matching page of the base PDF, as
/// `/v1/pdf/overlay` does. The result is the base, with its page sizes and
/// any pages past the end of `doc`; pages of `doc` past the end of the base
/// are appended.
async fn underlay(doc: &Document, base: &[u8], name: &str, timeout: Duration) -> Result<Document> {
    crate::pdfops::require_pdf(doc).map_err(|_| {
        Error::InvalidRequest(format!(
            "'underlay' needs a PDF, and '{}' is not one; put 'convert' before it",
            doc.name
        ))
    })?;
    let base = Document::new(name, base.to_vec());
    crate::pdfops::require_pdf(&base)?;
    let over = doc.bytes.clone();
    let bytes = crate::pdfops::blocking(timeout, move |_| {
        crate::pdfform::overlay(&base.bytes, &over)
    })
    .await?;
    Ok(Document::new(doc.with_extension("pdf"), bytes))
}

/// The UBL document with the PDF in flight attached, as the result.
async fn ubl(doc: &Document, xml: &[u8], timeout: Duration) -> Result<Document> {
    crate::pdfops::require_pdf(doc).map_err(|_| {
        Error::InvalidRequest(format!(
            "'ubl' attaches a PDF, and '{}' is not one; put 'convert' before it",
            doc.name
        ))
    })?;
    let (pdf, xml, name) = (doc.bytes.clone(), xml.to_vec(), doc.with_extension("pdf"));
    let out = crate::pdfops::blocking(timeout, move |_| crate::ubl::attach_pdf(&xml, &pdf, &name))
        .await?;
    Ok(Document::new(doc.with_extension("xml"), out))
}

/// The order rules that need no engine to check.
///
/// A signature covers the exact bytes it is made over, so any step after it
/// would break it; and signing an encrypted file, or encrypting a signed one,
/// is not something this service does.
///
/// A Factur-X invoice or an Order-X order is a PDF/A-3 with the XML inside:
/// a PDF/A level other than 3 before it can't hold the XML, and a conversion
/// or encryption after it would drop the XML or break the PDF/A.
pub fn check_steps(steps: &[Step]) -> Result<()> {
    check_facturx_steps(steps)?;
    if let Some(at) = steps.iter().position(|s| matches!(s, Step::Ubl { .. }))
        && let Some(later) = steps[at + 1..]
            .iter()
            .find(|s| !matches!(s, Step::Sign { .. }))
    {
        return Err(Error::InvalidRequest(format!(
            "'{}' cannot follow 'ubl': the result is the UBL document, and only 'sign' may follow it",
            later.name()
        )));
    }
    let Some(at) = steps.iter().position(|s| matches!(s, Step::Sign { .. })) else {
        return Ok(());
    };
    if steps.iter().any(|s| matches!(s, Step::Encrypt { .. })) {
        return Err(Error::InvalidRequest(
            "'sign' and 'encrypt' cannot be combined: this service does not sign encrypted files or encrypt signed ones".into(),
        ));
    }
    if at != steps.len() - 1 {
        return Err(Error::InvalidRequest(format!(
            "'sign' must be the last step, and here '{}' follows it: a later step would change the signed bytes",
            steps[at + 1].name()
        )));
    }
    Ok(())
}

/// `factur-x` and `order-x`: steps that embed a Cross Industry document in a
/// PDF/A-3.
fn embeds_cross_industry(step: &Step) -> bool {
    matches!(step, Step::Facturx { .. } | Step::Orderx { .. })
}

/// The PDF/A levels a Cross Industry document can be embedded in.
fn holds_cross_industry(level: PdfaLevel) -> bool {
    matches!(level, PdfaLevel::A3b | PdfaLevel::A3u)
}

fn check_facturx_steps(steps: &[Step]) -> Result<()> {
    let Some(at) = steps.iter().position(embeds_cross_industry) else {
        return Ok(());
    };
    let step = &steps[at];
    if let Some(other) = steps
        .iter()
        .filter(|s| embeds_cross_industry(s))
        .find(|s| s.name() != step.name())
    {
        return Err(Error::InvalidRequest(format!(
            "'{}' and '{}' cannot be combined: a PDF holds one invoice or one order",
            step.name(),
            other.name()
        )));
    }
    if let Some(Step::Pdfa { level }) = steps[..at]
        .iter()
        .rev()
        .find(|s| matches!(s, Step::Pdfa { .. }))
        && !holds_cross_industry(*level)
    {
        return Err(facturx_level_error(step, *level));
    }
    if let Some(later) = steps[at + 1..].iter().find(|s| {
        matches!(
            s,
            Step::Convert { .. } | Step::Pdfa { .. } | Step::Pdfua | Step::Encrypt { .. }
        )
    }) {
        return Err(Error::InvalidRequest(format!(
            "'{}' cannot follow '{}': it would drop the XML or break the PDF/A-3 the document needs",
            later.name(),
            step.name()
        )));
    }
    Ok(())
}

fn facturx_level_error(step: &Step, level: PdfaLevel) -> Error {
    let standard = match step {
        Step::Orderx { .. } => "Order-X",
        _ => "Factur-X",
    };
    Error::InvalidRequest(format!(
        "{standard} needs PDF/A-3b or PDF/A-3u, and the request asks for {}; send one of those or leave the PDF/A level out",
        level.name()
    ))
}

/// The conversion options for the step at `at`. A conversion to PDF that a
/// `factur-x` step follows, with no `pdfa` step between them, exports
/// PDF/A-3b: the invoice needs it, so asking for it is not left to the client.
fn options_for<'a>(
    steps: &[Step],
    at: usize,
    options: &'a ConvertOptions,
) -> Result<std::borrow::Cow<'a, ConvertOptions>> {
    if steps[at] != (Step::Convert { to: Format::Pdf }) {
        return Ok(std::borrow::Cow::Borrowed(options));
    }
    let Some(fed) = steps[at + 1..]
        .iter()
        .take_while(|s| !matches!(s, Step::Pdfa { .. } | Step::Convert { .. }))
        .find(|s| embeds_cross_industry(s))
    else {
        return Ok(std::borrow::Cow::Borrowed(options));
    };
    match options.pdfa {
        Some(level) if holds_cross_industry(level) => Ok(std::borrow::Cow::Borrowed(options)),
        Some(level) => Err(facturx_level_error(fed, level)),
        None => {
            let mut o = options.clone();
            o.pdfa = Some(PdfaLevel::A3b);
            Ok(std::borrow::Cow::Owned(o))
        }
    }
}

/// A step may send LibreOffice what `/v1/convert` would, or a text template it
/// has just filled.
/// Packs a page with the assets it names: those sent, then those the library
/// holds. A stylesheet sent and not linked applies to the whole page, as it
/// does when Fagus lays the page out.
fn page_with_assets(
    html: &[u8],
    sent: &[(String, bytes::Bytes)],
    library: &rusticdoc_template::assets::AssetDirs,
    packed: crate::htmlpack::Packed,
) -> Result<Vec<u8>> {
    use crate::htmlpack::{self, Files};
    use rusticdoc_template::assets::{AssetKind, kind_of};

    let mut files: Files = sent.iter().cloned().collect();
    let linked = htmlpack::stylesheet_names(html);
    let sheets: Vec<bytes::Bytes> = sent
        .iter()
        .filter(|(name, _)| kind_of(name) == Some(AssetKind::Stylesheet))
        .filter(|(name, _)| !linked.contains(name))
        .map(|(_, bytes)| bytes.clone())
        .collect();
    let mut held = 0;
    let mut fetch = |name: &str, files: &mut Files| -> Result<()> {
        if files.contains_key(name) || kind_of(name).is_none() || library.is_empty() {
            return Ok(());
        }
        let Some(bytes) = library.read(name).map_err(Error::InvalidRequest)? else {
            return Ok(());
        };
        held += 1;
        if held > crate::html::MAX_ASSETS {
            return Err(Error::InvalidRequest(format!(
                "the page names more than the {} assets one conversion may carry",
                crate::html::MAX_ASSETS
            )));
        }
        files.insert(name.to_string(), bytes.into());
        Ok(())
    };
    for name in &linked {
        fetch(name, &mut files)?;
    }
    let mut images = htmlpack::image_names(html);
    for sheet in linked.iter().filter_map(|n| files.get(n)).chain(&sheets) {
        images.extend(htmlpack::image_names(sheet));
    }
    for name in images {
        if kind_of(&name) == Some(AssetKind::Image) {
            fetch(&name, &mut files)?;
        }
    }
    htmlpack::pack(html, &files, &sheets, packed, limits::MAX_OUTPUT_BYTES)
}

fn check_convertible(doc: &Document) -> Result<()> {
    if crate::convert::accepts(doc) || template::is_text_template(&doc.extension()) {
        return Ok(());
    }
    Err(Error::InvalidRequest(format!(
        "'{}' is not a file type this service converts",
        doc.name
    )))
}

fn is_empty_object(v: &serde_json::Value) -> bool {
    match v {
        serde_json::Value::Null => true,
        serde_json::Value::Object(m) => m.is_empty(),
        _ => false,
    }
}

/// A document with no steps and no data is returned as it came in.
pub fn passthrough(doc: Document) -> Output {
    Output {
        name: doc.name.clone(),
        content_type: doc.content_type(),
        bytes: doc.bytes,
        timings: Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn pipeline() -> Pipeline {
        Pipeline::new(Arc::new(Engines::default()), Duration::from_secs(5))
    }

    #[tokio::test]
    async fn text_template_without_steps_returns_the_filled_text() {
        let mut req = RenderRequest::new(Document::new("hello.txt", b"Hi {{ name }}".to_vec()));
        req.data = json!({"name": "Ada"});
        req.output_name = Some("greeting".into());
        let out = pipeline().run(req).await.unwrap();
        assert_eq!(out.name, "greeting.txt");
        assert_eq!(&out.bytes[..], b"Hi Ada");
        assert_eq!(out.timings[0].0, "template");
    }

    #[tokio::test]
    async fn runaway_templates_are_stopped() {
        // A loop with 10^9 iterations exhausts the fuel budget.
        let mut req = RenderRequest::new(Document::new(
            "big.txt",
            b"{% for i in range(1000000000) %}x{% endfor %}".to_vec(),
        ));
        req.data = json!({"a": 1});
        let err = pipeline().run(req).await.unwrap_err();
        assert!(matches!(err, Error::Template(_)), "{err}");

        // Output over the cap is refused even when the fuel allows it.
        let mut req = RenderRequest::new(Document::new(
            "wide.txt",
            b"{% for i in range(2000) %}0123456789{% endfor %}".to_vec(),
        ));
        req.data = json!({"a": 1});
        let err = pipeline()
            .with_max_output(10_000)
            .run(req)
            .await
            .unwrap_err();
        assert!(matches!(err, Error::InvalidRequest(_)), "{err}");
    }

    use crate::template::tests::tiny_docx;

    const TAGGED: &str = r#"<w:p><w:r><w:t>Dear {{ customer.name }},</w:t></w:r></w:p>"#;

    #[tokio::test]
    async fn office_template_with_tags_and_no_data_names_the_missing_value() {
        for data in [json!(null), json!({})] {
            let mut req = RenderRequest::new(Document::new("letter.docx", tiny_docx(TAGGED)));
            req.data = data;
            let err = pipeline().run(req).await.unwrap_err();
            assert!(matches!(err, Error::Template(_)), "{err}");
            assert!(err.to_string().contains("customer"), "{err}");
        }
    }

    #[tokio::test]
    async fn office_template_with_no_data_prints_blanks_when_asked() {
        let mut req = RenderRequest::new(Document::new("letter.docx", tiny_docx(TAGGED)));
        req.data = json!({});
        req.render_options.undefined_as_empty = true;
        let out = pipeline().run(req).await.unwrap();
        let mut archive = zip::ZipArchive::new(std::io::Cursor::new(out.bytes.to_vec())).unwrap();
        let mut xml = String::new();
        std::io::Read::read_to_string(&mut archive.by_name("word/document.xml").unwrap(), &mut xml)
            .unwrap();
        assert!(xml.contains("Dear ,"), "{xml}");
        assert!(!xml.contains("{{"), "{xml}");
    }

    #[tokio::test]
    async fn office_file_without_tags_or_data_passes_through_to_the_steps() {
        let plain = tiny_docx(r#"<w:p><w:r><w:t>Nothing to fill</w:t></w:r></w:p>"#);
        let req = RenderRequest::new(Document::new("report.docx", plain.clone()));
        let out = pipeline().run(req).await.unwrap();
        assert_eq!(&out.bytes[..], &plain[..], "returned as it came");

        let mut req = RenderRequest::new(Document::new("report.docx", plain));
        req.steps = vec![Step::Convert { to: Format::Pdf }];
        let err = pipeline().run(req).await.unwrap_err();
        assert!(matches!(err, Error::EngineUnavailable(_)), "{err}");
    }

    #[tokio::test]
    async fn office_file_is_not_read_when_templating_is_off() {
        // A convert route hands any file to the steps, tags and all.
        let mut req = RenderRequest::new(Document::new("letter.docx", tiny_docx(TAGGED)));
        req.templating = false;
        req.steps = vec![Step::Convert { to: Format::Pdf }];
        let err = pipeline().run(req).await.unwrap_err();
        assert!(matches!(err, Error::EngineUnavailable(_)), "{err}");
    }

    #[tokio::test]
    async fn office_file_with_data_goes_through_the_template_engine() {
        // Not a real ZIP, so the engine reports a template error rather
        // than converting it as it is.
        let mut req = RenderRequest::new(Document::new("report.docx", vec![0x50, 0x4b, 3, 4]));
        req.data = json!({"a": 1});
        let err = pipeline().run(req).await.unwrap_err();
        assert!(matches!(err, Error::Template(_)), "{err}");
    }

    fn sign_step() -> Step {
        Step::Sign {
            options: crate::pdfops::sign::SignOptions::default(),
        }
    }

    #[test]
    fn sign_comes_last_and_never_with_encrypt() {
        let encrypt = Step::Encrypt {
            user_password: "u".into(),
            owner_password: "o".into(),
        };
        assert!(check_steps(&[Step::Flatten, sign_step()]).is_ok());
        assert!(check_steps(&[Step::Flatten, encrypt.clone()]).is_ok());
        let err = check_steps(&[sign_step(), Step::Flatten]).unwrap_err();
        assert!(err.is_client_error());
        assert!(err.to_string().contains("last step"), "{err}");
        for steps in [
            vec![encrypt.clone(), sign_step()],
            vec![sign_step(), encrypt.clone()],
        ] {
            let err = check_steps(&steps).unwrap_err();
            assert!(err.to_string().contains("cannot be combined"), "{err}");
        }
    }

    fn facturx_step() -> Step {
        Step::Facturx {
            xml: b"<rsm:CrossIndustryInvoice/>".to_vec(),
            profile: crate::pdfops::FacturxProfile::En16931,
        }
    }

    #[test]
    fn facturx_needs_pdfa_3b_before_it_and_nothing_that_undoes_it_after() {
        let convert = Step::Convert { to: Format::Pdf };
        let pdfa = |level| Step::Pdfa { level };
        let encrypt = Step::Encrypt {
            user_password: "u".into(),
            owner_password: "o".into(),
        };
        assert!(check_steps(&[convert.clone(), facturx_step()]).is_ok());
        assert!(check_steps(&[pdfa(PdfaLevel::A3b), facturx_step(), sign_step()]).is_ok());
        assert!(
            check_steps(&[
                facturx_step(),
                Step::Metadata {
                    metadata: Default::default()
                }
            ])
            .is_ok()
        );
        let err = check_steps(&[pdfa(PdfaLevel::A2b), facturx_step()]).unwrap_err();
        assert!(err.is_client_error());
        assert!(err.to_string().contains("PDF/A-2b"), "{err}");
        for later in [convert, pdfa(PdfaLevel::A3b), Step::Pdfua, encrypt] {
            let name = later.name();
            let err = check_steps(&[facturx_step(), later]).unwrap_err();
            assert!(
                err.to_string()
                    .contains(&format!("'{name}' cannot follow 'factur-x'")),
                "{err}"
            );
        }
    }

    #[test]
    fn orderx_follows_the_facturx_rules_and_never_goes_with_it() {
        let orderx = Step::Orderx {
            xml: b"<order/>".to_vec(),
            profile: crate::pdfops::OrderxProfile::Comfort,
            kind: crate::pdfops::OrderxKind::Order,
        };
        let convert = Step::Convert { to: Format::Pdf };
        assert!(check_steps(&[convert.clone(), orderx.clone()]).is_ok());
        let err = check_steps(&[
            Step::Pdfa {
                level: PdfaLevel::A2b,
            },
            orderx.clone(),
        ])
        .unwrap_err();
        assert!(err.to_string().contains("Order-X needs PDF/A-3b"), "{err}");
        let err = check_steps(&[orderx.clone(), Step::Pdfua]).unwrap_err();
        assert!(err.to_string().contains("cannot follow 'order-x'"), "{err}");
        let err = check_steps(&[convert.clone(), facturx_step(), orderx.clone()]).unwrap_err();
        assert!(err.to_string().contains("cannot be combined"), "{err}");
        let steps = [convert, orderx];
        let options = ConvertOptions::default();
        assert_eq!(
            options_for(&steps, 0, &options).unwrap().pdfa,
            Some(PdfaLevel::A3b)
        );
    }

    #[test]
    fn a_conversion_feeding_facturx_exports_pdfa_3b() {
        let convert = Step::Convert { to: Format::Pdf };
        let plain = ConvertOptions::default();
        let steps = [convert.clone(), Step::Flatten, facturx_step()];
        assert_eq!(
            options_for(&steps, 0, &plain).unwrap().pdfa,
            Some(PdfaLevel::A3b)
        );
        assert_eq!(options_for(&steps, 1, &plain).unwrap().pdfa, None);
        // A conversion with no invoice after it, or a `pdfa` step in between
        // that does the export, is left as it was.
        let steps = [convert.clone(), Step::Flatten];
        assert_eq!(options_for(&steps, 0, &plain).unwrap().pdfa, None);
        let steps = [
            convert.clone(),
            Step::Pdfa {
                level: PdfaLevel::A3b,
            },
            facturx_step(),
        ];
        assert_eq!(options_for(&steps, 0, &plain).unwrap().pdfa, None);
        // A level the client chose must be PDF/A-3b.
        let steps = [convert, facturx_step()];
        let chosen = |level| ConvertOptions {
            pdfa: Some(level),
            ..Default::default()
        };
        assert!(options_for(&steps, 0, &chosen(PdfaLevel::A3b)).is_ok());
        assert!(options_for(&steps, 0, &chosen(PdfaLevel::A3u)).is_ok());
        assert!(
            check_steps(&[
                Step::Pdfa {
                    level: PdfaLevel::A3u
                },
                steps[1].clone()
            ])
            .is_ok()
        );
        let err = options_for(&steps, 0, &chosen(PdfaLevel::A4)).unwrap_err();
        assert!(err.to_string().contains("PDF/A-4"), "{err}");
    }

    #[tokio::test]
    async fn sign_without_a_key_is_refused_before_any_work() {
        let mut req =
            RenderRequest::new(Document::new("in.pdf", crate::pdfops::fixtures::pages(1)));
        req.steps = vec![sign_step()];
        let err = pipeline().run(req).await.unwrap_err();
        assert!(matches!(err, Error::Status(503, _)), "{err}");
    }

    #[tokio::test]
    async fn underlay_lays_the_document_over_the_base_page_by_page() {
        // One rendered page over a two-page letterhead: the result keeps
        // both base pages and draws the document over the first.
        let mut req = RenderRequest::new(Document::new(
            "letter.pdf",
            crate::pdfops::fixtures::pages(1),
        ));
        req.templating = false;
        req.steps = vec![Step::Underlay {
            base: crate::pdfops::fixtures::pages(2),
            name: "letterhead.pdf".into(),
        }];
        let out = pipeline().run(req).await.unwrap();
        assert_eq!(out.name, "letter.pdf");
        let doc = lopdf::Document::load_mem(&out.bytes).unwrap();
        let pages = doc.get_pages();
        assert_eq!(pages.len(), 2);
        let first = String::from_utf8_lossy(&doc.get_page_content(pages[&1])).into_owned();
        assert!(first.contains("/RdOv1 Do"), "{first}");
        let second = String::from_utf8_lossy(&doc.get_page_content(pages[&2])).into_owned();
        assert!(!second.contains(" Do"), "{second}");

        // A document that is not a PDF yet is refused with what to do.
        let mut req = RenderRequest::new(Document::new("letter.txt", b"Hello".to_vec()));
        req.templating = false;
        req.steps = vec![Step::Underlay {
            base: crate::pdfops::fixtures::pages(1),
            name: "letterhead.pdf".into(),
        }];
        let err = pipeline().run(req).await.unwrap_err();
        assert!(err.to_string().contains("put 'convert' before it"), "{err}");

        // So is a base that is not a PDF.
        let mut req = RenderRequest::new(Document::new(
            "letter.pdf",
            crate::pdfops::fixtures::pages(1),
        ));
        req.templating = false;
        req.steps = vec![Step::Underlay {
            base: b"not a pdf".to_vec(),
            name: "letterhead.png".into(),
        }];
        let err = pipeline().run(req).await.unwrap_err();
        assert!(err.to_string().contains("letterhead.png"), "{err}");
    }

    #[tokio::test]
    async fn sign_as_a_step_appends_a_signature() {
        let key = rcgen::KeyPair::generate_for(&rcgen::PKCS_ECDSA_P256_SHA256).unwrap();
        let cert = rcgen::CertificateParams::new(vec!["signer.test".to_string()])
            .unwrap()
            .self_signed(&key)
            .unwrap();
        let signer = crate::pdfops::sign::Signer::from_pem(
            key.serialize_pem().as_bytes(),
            cert.pem().as_bytes(),
        )
        .unwrap();
        let engines = Engines {
            signing: Signing::with_default(signer),
            ..Engines::default()
        };
        let original = crate::pdfops::fixtures::pages(1);
        let mut req = RenderRequest::new(Document::new("in.pdf", original.clone()));
        req.templating = false;
        req.steps = vec![sign_step()];
        let out = Pipeline::new(Arc::new(engines), Duration::from_secs(5))
            .run(req)
            .await
            .unwrap();
        assert!(out.bytes.starts_with(&original));
        assert!(out.bytes.windows(19).any(|w| w == b"ETSI.CAdES.detached"));
    }
}
