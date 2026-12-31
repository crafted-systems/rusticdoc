//! Conversion with LibreOffice.
//!
//! A pool of warm `soffice` processes, each driven over UNO by a small
//! Python bridge (`bridge/unobridge.py`, embedded in the binary) that
//! reads JSON requests on stdin and answers on stdout. Workers start
//! lazily, in parallel, from a seed profile that is initialised once;
//! they are replaced after a number of jobs, after a timeout, or when they
//! die. The interface is the one the per-process version had.

mod options;
pub mod protection;
mod sandbox;
mod sheets;
mod worker;

pub use sandbox::Status as SandboxStatus;

use std::fmt;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::{Duration, Instant};

use serde_json::Map;
use tokio::sync::{Mutex, OnceCell, OwnedSemaphorePermit, Semaphore};

use crate::error::{Error, Result};
use crate::job::{Document, Format, PdfaLevel};
use crate::libraries::SentFonts;
use crate::process;

pub use options::{ConvertOptions, IMAGE_RESOLUTIONS};
use worker::{Launch, Request, Worker};

/// The bridge script, written next to the seed profile at first use.
const BRIDGE: &str = include_str!("../../bridge/unobridge.py");

/// LibreOffice's exit code when it has just created a profile and wants a
/// second start.
const EXIT_RESTART_REQUESTED: i32 = 81;

/// Jobs a worker serves before it is replaced, unless
/// `RUSTICDOC_LIBREOFFICE_MAX_JOBS` says otherwise.
pub const DEFAULT_MAX_JOBS: u64 = 10;

/// How long a worker may take to start and accept its first connection.
const DEFAULT_START_TIMEOUT: Duration = Duration::from_secs(60);

/// How long a worker started with a request's font library is kept idle for
/// the next request that brings the same library.
const DEFAULT_FONT_LIBRARY_IDLE: Duration = Duration::from_secs(120);

/// How often a running conversion's files are measured. LibreOffice has been seen
/// writing 90 MB a second, so a conversion passes its limit by little.
const DISK_POLL: Duration = Duration::from_millis(100);

/// Settings written into the seed profile: no macros, no link updates, no
/// links from untrusted documents, so a crafted document cannot make
/// LibreOffice fetch a URL or read a local file during conversion.
///
/// The link-update enumerations differ per application: Writer's
/// `Content/Update/Link` is 0 = never, 1 = on request, 2 = always, while
/// Calc's is 0 = always, 1 = never, 2 = on request.
///
/// None of that stops the HTML loader, whose `<link rel="stylesheet">` and frames
/// fetch whatever they name with no check of their own. So everything LibreOffice
/// fetches also goes through a proxy on a port where nothing listens, and the image
/// goes further and removes its network content providers.
const PROFILE_SETTINGS: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<oor:items xmlns:oor="http://openoffice.org/2001/registry" xmlns:xs="http://www.w3.org/2001/XMLSchema" xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance">
<item oor:path="/org.openoffice.Office.Common/Security/Scripting"><prop oor:name="MacroSecurityLevel" oor:op="fuse"><value>3</value></prop></item>
<item oor:path="/org.openoffice.Office.Common/Security/Scripting"><prop oor:name="DisableMacrosExecution" oor:op="fuse"><value>true</value></prop></item>
<item oor:path="/org.openoffice.Office.Common/Security/Scripting"><prop oor:name="BlockUntrustedRefererLinks" oor:op="fuse"><value>true</value></prop></item>
<item oor:path="/org.openoffice.Office.Writer/Content/Update"><prop oor:name="Link" oor:op="fuse"><value>0</value></prop></item>
<item oor:path="/org.openoffice.Office.Calc/Content/Update"><prop oor:name="Link" oor:op="fuse"><value>1</value></prop></item>
<item oor:path="/org.openoffice.Office.Common/Misc"><prop oor:name="FirstRun" oor:op="fuse"><value>false</value></prop></item>
<item oor:path="/org.openoffice.Inet/Settings"><prop oor:name="ooInetProxyType" oor:op="fuse"><value>1</value></prop></item>
<item oor:path="/org.openoffice.Inet/Settings"><prop oor:name="ooInetHTTPProxyName" oor:op="fuse"><value>127.0.0.1</value></prop></item>
<item oor:path="/org.openoffice.Inet/Settings"><prop oor:name="ooInetHTTPProxyPort" oor:op="fuse"><value>1</value></prop></item>
<item oor:path="/org.openoffice.Inet/Settings"><prop oor:name="ooInetHTTPSProxyName" oor:op="fuse"><value>127.0.0.1</value></prop></item>
<item oor:path="/org.openoffice.Inet/Settings"><prop oor:name="ooInetHTTPSProxyPort" oor:op="fuse"><value>1</value></prop></item>
<item oor:path="/org.openoffice.Inet/Settings"><prop oor:name="ooInetFTPProxyName" oor:op="fuse"><value>127.0.0.1</value></prop></item>
<item oor:path="/org.openoffice.Inet/Settings"><prop oor:name="ooInetFTPProxyPort" oor:op="fuse"><value>1</value></prop></item>
<item oor:path="/org.openoffice.Inet/Settings"><prop oor:name="ooInetNoProxy" oor:op="fuse"><value></value></prop></item>
</oor:items>
"#;

/// What LibreOffice is sent, with the dot. Its loaders take far more than documents,
/// so anything else stays away from it.
pub const ALLOWED_EXTENSIONS: &[&str] = &[
    ".123", ".602", ".abw", ".bib", ".bmp", ".cdr", ".cgm", ".cmx", ".csv", ".cwk", ".dbf", ".dif",
    ".doc", ".docm", ".docx", ".dot", ".dotm", ".dotx", ".dxf", ".emf", ".eps", ".epub", ".fodg",
    ".fodp", ".fods", ".fodt", ".fopd", ".gif", ".htm", ".html", ".hwp", ".jpeg", ".jpg", ".key",
    ".ltx", ".lwp", ".mcw", ".met", ".mml", ".mw", ".numbers", ".odd", ".odg", ".odm", ".odp",
    ".ods", ".odt", ".otg", ".oth", ".otp", ".ots", ".ott", ".pages", ".pbm", ".pcd", ".pct",
    ".pcx", ".pdb", ".pdf", ".pgm", ".png", ".pot", ".potm", ".potx", ".ppm", ".pps", ".ppsm",
    ".ppsx", ".ppt", ".pptm", ".pptx", ".psd", ".psw", ".pub", ".pwp", ".pxl", ".ras", ".rtf",
    ".sda", ".sdc", ".sdd", ".sdp", ".sdw", ".sgl", ".slk", ".smf", ".stc", ".std", ".sti", ".stw",
    ".svg", ".svm", ".swf", ".sxc", ".sxd", ".sxg", ".sxi", ".sxm", ".sxw", ".tga", ".tif",
    ".tiff", ".txt", ".uof", ".uop", ".uos", ".uot", ".vdx", ".vor", ".vsd", ".vsdm", ".vsdx",
    ".wb2", ".wk1", ".wks", ".wmf", ".wpd", ".wpg", ".wps", ".xbm", ".xhtml", ".xls", ".xlsb",
    ".xlsm", ".xlsx", ".xlt", ".xltm", ".xltx", ".xlw", ".xml", ".xpm", ".zabw",
];

/// True when LibreOffice may be sent a file named like `doc`.
pub fn accepts(doc: &Document) -> bool {
    let ext = format!(".{}", doc.extension());
    ALLOWED_EXTENSIONS.contains(&ext.as_str())
}

/// A pool of warm LibreOffice workers. Cheap to clone; clones share the
/// pool.
#[derive(Clone)]
pub struct LibreOffice {
    inner: Arc<Inner>,
}

/// What the builders set; fixed once a worker exists.
#[derive(Debug, Clone)]
struct Settings {
    bin: PathBuf,
    python: PathBuf,
    /// A bridge script to run instead of the embedded one; it also skips
    /// the profile warm-up. For tests.
    bridge: Option<PathBuf>,
    workers: usize,
    max_jobs: u64,
    start_timeout: Duration,
    /// Most one conversion may add to its worker's directory.
    max_disk: u64,
    /// Address space of one worker (python bridge and its soffice), in bytes,
    /// capped with `RLIMIT_AS` on Linux; 0 leaves it uncapped.
    memory: u64,
    /// Added to every worker's fontconfig.
    font_dirs: Vec<PathBuf>,
    /// Directories of fontconfig rules, read after the system's.
    rule_dirs: Vec<PathBuf>,
    /// Confine workers with Landlock where the kernel has it.
    sandbox: bool,
    /// Most idle workers kept with a font library, each for jobs that bring
    /// the same library.
    library_workers: usize,
    /// How long an idle worker with a font library is kept.
    library_idle: Duration,
    /// Most workers a warm-up starts at the same moment.
    starts_at_once: usize,
}

struct Inner {
    settings: Settings,
    /// One permit per worker: holding one entitles the holder to a worker.
    slots: Arc<Semaphore>,
    idle: Mutex<Vec<Worker>>,
    seed: OnceCell<Seed>,
    next_id: AtomicU64,
    /// Bumped when fonts change; workers from older generations retire.
    generation: AtomicU64,
    started: AtomicU64,
    restarts: AtomicU64,
    /// Conversions waiting for a worker.
    queued: AtomicU64,
    /// True while a task ends idle workers with font libraries.
    reaping: AtomicBool,
}

/// One conversion waiting for a worker, counted while it lives.
struct Queued<'a>(&'a AtomicU64);

impl<'a> Queued<'a> {
    fn enter(count: &'a AtomicU64) -> Self {
        count.fetch_add(1, Ordering::Relaxed);
        Self(count)
    }
}

impl Drop for Queued<'_> {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::Relaxed);
    }
}

/// The seed directory: the bridge script and the initialised profile.
struct Seed {
    _dir: tempfile::TempDir,
    launch: Launch,
}

impl fmt::Debug for LibreOffice {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("LibreOffice")
            .field("settings", &self.inner.settings)
            .finish()
    }
}

/// The least address space a LibreOffice worker is capped at. LibreOffice
/// reserves far more address space than the memory it uses: measured on the
/// 0.10.3 image, it opens no Word file under about 1.3 GB and no spreadsheet
/// with a chart under about 1.8 GB, so a lower cap made every conversion
/// fail with nothing in the answer to say why.
pub const MIN_WORKER_MEMORY: u64 = 2 * 1024 * 1024 * 1024;

/// The cap a LibreOffice worker gets for a configured cap of `bytes`: none
/// for 0, and never less than [`MIN_WORKER_MEMORY`]. qpdf and pdfcpu, which
/// work in far less, keep the configured cap as it is.
pub fn worker_memory(bytes: u64) -> u64 {
    if bytes == 0 {
        0
    } else {
        bytes.max(MIN_WORKER_MEMORY)
    }
}

/// `message` with the workers' cap named after it, when one is set and the
/// failure is one a worker out of address space gives: LibreOffice gone, a
/// document it could not open, or a bridge that went away. The caller of the
/// API is told none of this; it is for whoever reads the log.
fn with_cap_named(message: String, memory: u64) -> String {
    const OUT_OF_MEMORY_LOOKS_LIKE: [&str; 4] = [
        "libreoffice gone",
        "could not open the document",
        "the bridge went away",
        "the bridge exited",
    ];
    if memory == 0
        || !OUT_OF_MEMORY_LOOKS_LIKE
            .iter()
            .any(|sign| message.starts_with(sign))
    {
        return message;
    }
    format!(
        "{message}; each LibreOffice worker is capped at {} MB of address space (RUSTICDOC_ENGINE_MEMORY), and a conversion that needs more fails like this",
        memory / (1024 * 1024)
    )
}

impl LibreOffice {
    /// A pool of `workers` LibreOffice processes started from `bin`, each
    /// replaced after [`DEFAULT_MAX_JOBS`] jobs unless
    /// [`LibreOffice::with_max_jobs`] says otherwise. Reads `RUSTICDOC_PYTHON`
    /// (the interpreter that runs the bridge, default `python3`) from the
    /// environment.
    pub fn new(bin: PathBuf, workers: usize) -> Self {
        let workers = workers.max(1);
        let python = std::env::var_os("RUSTICDOC_PYTHON")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("python3"));
        Self::from_settings(Settings {
            bin,
            python,
            bridge: None,
            workers,
            max_jobs: DEFAULT_MAX_JOBS,
            start_timeout: DEFAULT_START_TIMEOUT,
            max_disk: crate::limits::DEFAULT_LIBREOFFICE_MAX_DISK,
            memory: 0,
            font_dirs: Vec::new(),
            rule_dirs: Vec::new(),
            sandbox: true,
            library_workers: (workers / 2).max(1),
            library_idle: DEFAULT_FONT_LIBRARY_IDLE,
            // One for each processor this process may use. A container held to
            // one processor, or to part of one, starts them one after another.
            starts_at_once: std::thread::available_parallelism().map_or(1, usize::from),
        })
    }

    fn from_settings(settings: Settings) -> Self {
        let workers = settings.workers;
        Self {
            inner: Arc::new(Inner {
                settings,
                slots: Arc::new(Semaphore::new(workers)),
                idle: Mutex::new(Vec::with_capacity(workers)),
                seed: OnceCell::new(),
                next_id: AtomicU64::new(1),
                generation: AtomicU64::new(0),
                started: AtomicU64::new(0),
                restarts: AtomicU64::new(0),
                queued: AtomicU64::new(0),
                reaping: AtomicBool::new(false),
            }),
        }
    }

    /// Builders apply before any worker exists, so the pool is rebuilt.
    fn rebuild(self, change: impl FnOnce(&mut Settings)) -> Self {
        let mut settings = self.inner.settings.clone();
        change(&mut settings);
        Self::from_settings(settings)
    }

    /// Jobs a worker serves before it is replaced.
    pub fn with_max_jobs(self, max_jobs: u64) -> Self {
        self.rebuild(|s| s.max_jobs = max_jobs.max(1))
    }

    /// How long a worker may take to start.
    pub fn with_start_timeout(self, timeout: Duration) -> Self {
        self.rebuild(|s| s.start_timeout = timeout)
    }

    /// Most workers a warm-up starts at the same moment; by default one for
    /// each processor the process may use. See [`LibreOffice::warm_up`].
    pub fn with_starts_at_once(self, workers: usize) -> Self {
        self.rebuild(|s| s.starts_at_once = workers.max(1))
    }

    /// Most one conversion may write to disk. Past it the worker is killed and
    /// the conversion refused.
    pub fn with_max_disk(self, bytes: u64) -> Self {
        self.rebuild(|s| s.max_disk = bytes.max(1))
    }

    /// Caps each worker's address space at `bytes` (Linux `RLIMIT_AS`, applied
    /// to the python bridge and inherited by its soffice); 0 leaves it
    /// uncapped. A cap under [`MIN_WORKER_MEMORY`] is raised to it: see
    /// [`worker_memory`].
    pub fn with_memory(self, bytes: u64) -> Self {
        self.rebuild(|s| s.memory = worker_memory(bytes))
    }

    /// Runs `script` as the bridge instead of the embedded one and skips
    /// the LibreOffice profile warm-up, so the pool can be exercised
    /// without LibreOffice. Meant for tests.
    pub fn with_bridge(self, script: PathBuf) -> Self {
        self.rebuild(|s| s.bridge = Some(script))
    }

    /// Adds a directory of fonts to every worker's fontconfig.
    pub fn with_fonts_dir(self, dir: PathBuf) -> Self {
        self.rebuild(|s| s.font_dirs.push(dir))
    }

    /// Adds a directory of fontconfig rules to every worker's fontconfig, read
    /// after the system's, so its stand-ins come ahead of the image's.
    pub fn with_rules_dir(self, dir: PathBuf) -> Self {
        self.rebuild(|s| s.rule_dirs.push(dir))
    }

    /// Most idle workers kept with a font library, at least one. By default
    /// half the pool.
    pub fn with_font_library_workers(self, workers: usize) -> Self {
        self.rebuild(|s| s.library_workers = workers.max(1))
    }

    /// How long an idle worker with a font library waits for another job that
    /// brings the same library before it is ended and a plain worker takes its
    /// place. Two minutes by default.
    pub fn with_font_library_idle(self, idle: Duration) -> Self {
        self.rebuild(|s| s.library_idle = idle)
    }

    /// Confines workers with Landlock where the kernel has it; on by default.
    pub fn with_sandbox(self, on: bool) -> Self {
        self.rebuild(|s| s.sandbox = on)
    }

    /// Whether workers started now are confined, and with which Landlock ABI.
    pub fn sandbox_status(&self) -> SandboxStatus {
        sandbox::status(self.inner.settings.sandbox)
    }

    /// Makes workers see a changed fonts directory: idle workers go now and
    /// restart, and busy ones are replaced when their job ends.
    pub async fn reload_fonts(&self) -> Result<()> {
        self.inner.generation.fetch_add(1, Ordering::Relaxed);
        let idle: Vec<Worker> = self.inner.idle.lock().await.drain(..).collect();
        let dropped = idle.len() as u64;
        for mut worker in idle {
            worker.kill().await;
        }
        self.inner.restarts.fetch_add(dropped, Ordering::Relaxed);
        self.warm_up().await
    }

    /// Conversions waiting for a worker, and workers replaced so far.
    pub fn stats(&self) -> (u64, u64) {
        (
            self.inner.queued.load(Ordering::Relaxed),
            self.inner.restarts.load(Ordering::Relaxed),
        )
    }

    /// The `soffice` binary.
    pub fn bin(&self) -> &PathBuf {
        &self.inner.settings.bin
    }

    /// Converts `doc` to `to`. A `pdfa` level makes the PDF export a PDF/A
    /// export; it is ignored for other targets.
    pub async fn convert(
        &self,
        doc: &Document,
        to: Format,
        pdfa: Option<PdfaLevel>,
        timeout: Duration,
    ) -> Result<Document> {
        self.convert_with(doc, to, &ConvertOptions::pdfa(pdfa), timeout)
            .await
    }

    /// Converts `doc` to `to` with every option. The conversion itself
    /// must finish within `timeout`; a worker that does not answer in time
    /// is killed and [`Error::Timeout`] returned. A document LibreOffice
    /// rejects gives [`Error::Engine`] and keeps the worker.
    ///
    /// With a font library, the job runs on a worker started with that
    /// library's directory as a font directory. It is kept warm for the next
    /// job with the same library, and never serves any other.
    pub async fn convert_with(
        &self,
        doc: &Document,
        to: Format,
        options: &ConvertOptions,
        timeout: Duration,
    ) -> Result<Document> {
        let out = self.export(doc, to, options, timeout).await?;
        match options.pdfa {
            Some(level) if to == Format::Pdf && level.is_unicode() => {
                tokio::task::spawn_blocking(move || {
                    crate::pdfops::lopdf::declare_unicode(&out, level.part())
                })
                .await
                .map_err(|e| Error::Engine {
                    engine: "libreoffice",
                    message: e.to_string(),
                })?
            }
            _ => Ok(out),
        }
    }

    /// What LibreOffice writes, on a worker of the pool.
    async fn export(
        &self,
        doc: &Document,
        to: Format,
        options: &ConvertOptions,
        timeout: Duration,
    ) -> Result<Document> {
        let ext = doc.extension();
        if ext.is_empty() {
            return Err(Error::InvalidRequest(format!(
                "'{}' has no extension, so its format is unknown",
                doc.name
            )));
        }
        options.validate()?;
        // Counted out by a guard, so a caller that hangs up while it waits
        // leaves the queue too, rather than inflating it for good.
        let waiting = Queued::enter(&self.inner.queued);
        let permit = self.inner.slots.clone().acquire_owned().await;
        drop(waiting);
        let permit =
            permit.map_err(|_| Error::EngineUnavailable("LibreOffice pool closed".into()))?;
        let dedicated = !options.fonts.is_empty();
        let mut worker = if dedicated {
            self.start_dedicated(&options.fonts).await?
        } else {
            self.checkout(options.font_library.as_ref()).await?
        };

        let job_dir = worker.dir().join(format!("job-{}", worker.jobs));
        tokio::fs::create_dir(&job_dir).await?;
        let input = job_dir.join(format!("input.{ext}"));
        let output = job_dir.join(format!("output.{}", to.export_extension()));
        if options.single_page_sheets {
            let (bytes, ext) = (doc.bytes.clone(), ext.clone());
            let bytes = tokio::task::spawn_blocking(move || sheets::reset_scroll(bytes, &ext))
                .await
                .map_err(|e| Error::Engine {
                    engine: "libreoffice",
                    message: e.to_string(),
                })?;
            tokio::fs::write(&input, &bytes).await?;
        } else {
            tokio::fs::write(&input, &doc.bytes).await?;
        }
        let empty = Map::new();
        let req = Request {
            id: worker.next_request_id(),
            input: &input,
            output: &output,
            filter: to.export_extension(),
            filter_options: if to == Format::Pdf {
                &options.filter_data()
            } else {
                &empty
            },
            password: options.password.as_deref(),
            landscape: options.landscape,
            paper: options.page_size().map(|p| [p.width, p.height]),
            margins: options.margins.map(|m| [m.top, m.right, m.bottom, m.left]),
            fit_to_width: options.fit_to_width,
            update_indexes: options.update_indexes,
        };
        let started = Instant::now();
        let max_disk = self.inner.settings.max_disk;
        let worker_dir = worker.dir().to_path_buf();
        let before = disk_use_off_thread(&worker_dir).await;
        let call = async {
            tokio::select! {
                reply = worker.call(&req) => Some(reply),
                () = disk_passes(&worker_dir, before.saturating_add(max_disk)) => None,
            }
        };
        let result = match tokio::time::timeout(timeout, call).await {
            Err(_) => {
                if dedicated {
                    worker.kill().await;
                } else {
                    self.retire(worker, permit, "timed out");
                }
                return Err(Error::Timeout(timeout));
            }
            Ok(None) => {
                if dedicated {
                    worker.kill().await;
                } else {
                    self.retire(worker, permit, "wrote too much to disk");
                }
                return Err(Error::InvalidRequest(format!(
                    "converting '{}' wrote more than the limit of {max_disk} bytes to disk, so it was stopped",
                    doc.name
                )));
            }
            Ok(Some(Err(e))) => {
                if dedicated {
                    worker.kill().await;
                } else {
                    self.retire(worker, permit, &e.to_string());
                }
                return Err(match e {
                    Error::Engine { engine, message } => Error::Engine {
                        engine,
                        message: with_cap_named(message, self.inner.settings.memory),
                    },
                    other => other,
                });
            }
            Ok(Some(Ok(resp))) if !resp.ok => Err(Error::Engine {
                engine: "libreoffice",
                message: with_cap_named(
                    resp.error.unwrap_or_else(|| "unknown error".into()),
                    self.inner.settings.memory,
                ),
            }),
            Ok(Some(Ok(resp))) => {
                tracing::debug!(
                    worker = worker.id,
                    pages = resp.pages,
                    bridge_ms = resp.ms,
                    total_ms = started.elapsed().as_millis(),
                    "converted"
                );
                match tokio::fs::read(&output).await {
                    Err(_) => Err(Error::Engine {
                        engine: "libreoffice",
                        message: format!("no {} was produced for {}", to.extension(), doc.name),
                    }),
                    Ok(bytes) => match to.packed() {
                        None => Ok(Document::new(doc.with_extension(to.extension()), bytes)),
                        Some(packed) => {
                            let dir = job_dir.clone();
                            tokio::task::spawn_blocking(move || {
                                let files = beside(&dir, &["input.", "output."]);
                                crate::htmlpack::pack(
                                    &bytes,
                                    &files,
                                    &[],
                                    packed,
                                    crate::limits::MAX_OUTPUT_BYTES,
                                )
                            })
                            .await
                            .map_err(|e| Error::Engine {
                                engine: "libreoffice",
                                message: e.to_string(),
                            })?
                            .map(|bytes| Document::new(doc.with_extension(to.extension()), bytes))
                        }
                    },
                }
            }
        };
        let _ = tokio::fs::remove_dir_all(&job_dir).await;
        worker.jobs += 1;
        worker.last_used = Instant::now();
        if dedicated {
            worker.kill().await;
            drop(permit);
            return result;
        }
        if worker.generation != self.inner.generation.load(Ordering::Relaxed) {
            self.retire(worker, permit, "fonts changed");
        } else if !worker.is_alive() {
            self.retire(worker, permit, "the bridge exited");
        } else if worker.jobs >= self.inner.settings.max_jobs {
            self.retire(worker, permit, "served its jobs");
        } else {
            self.park(worker, permit).await;
        }
        result
    }

    /// Puts a worker back among the idle ones. Past the most workers kept with
    /// a font library, the one of those used longest ago gives way to a plain
    /// worker.
    async fn park(&self, worker: Worker, permit: OwnedSemaphorePermit) {
        let with_library = worker.library.is_some();
        let mut idle = self.inner.idle.lock().await;
        idle.push(worker);
        if !with_library {
            drop(idle);
            drop(permit);
            return;
        }
        let oldest = idle
            .iter()
            .enumerate()
            .filter(|(_, w)| w.library.is_some())
            .min_by_key(|(_, w)| w.last_used)
            .map(|(at, _)| at);
        let kept = idle.iter().filter(|w| w.library.is_some()).count();
        match oldest {
            Some(at) if kept > self.inner.settings.library_workers => {
                let oldest = idle.remove(at);
                drop(idle);
                self.retire(
                    oldest,
                    permit,
                    "more workers with font libraries than are kept",
                );
            }
            _ => {
                drop(idle);
                drop(permit);
                self.reap_later();
            }
        }
    }

    /// Ends idle workers with font libraries once they have waited their time,
    /// from a task that runs while there are any.
    fn reap_later(&self) {
        if self.inner.reaping.swap(true, Ordering::AcqRel) {
            return;
        }
        let pool = Arc::downgrade(&self.inner);
        let every = (self.inner.settings.library_idle / 4)
            .clamp(Duration::from_millis(20), Duration::from_secs(15));
        tokio::spawn(async move {
            loop {
                tokio::time::sleep(every).await;
                let Some(inner) = pool.upgrade() else {
                    return;
                };
                let pool = LibreOffice { inner };
                if pool.reap().await {
                    continue;
                }
                pool.inner.reaping.store(false, Ordering::Release);
                // One parked since the look above found the flag still set.
                let left = pool
                    .inner
                    .idle
                    .lock()
                    .await
                    .iter()
                    .any(|w| w.library.is_some());
                if !left || pool.inner.reaping.swap(true, Ordering::AcqRel) {
                    return;
                }
            }
        });
    }

    /// Ends the idle workers with font libraries that have waited their time,
    /// and starts plain ones in their place. True while any are left.
    async fn reap(&self) -> bool {
        let max_idle = self.inner.settings.library_idle;
        let (expired, left) = {
            let mut idle = self.inner.idle.lock().await;
            let (expired, kept): (Vec<Worker>, Vec<Worker>) = idle
                .drain(..)
                .partition(|w| w.library.is_some() && w.last_used.elapsed() >= max_idle);
            *idle = kept;
            let left = idle.iter().any(|w| w.library.is_some());
            (expired, left)
        };
        if expired.is_empty() {
            return left;
        }
        self.inner
            .restarts
            .fetch_add(expired.len() as u64, Ordering::Relaxed);
        for mut worker in expired {
            tracing::info!(
                worker = worker.id,
                "LibreOffice worker with a font library was idle; ending it"
            );
            worker.kill().await;
        }
        if let Err(e) = self.warm_up().await {
            tracing::warn!(error = %e, "LibreOffice workers could not be started");
        }
        left
    }

    /// Starts every worker that is not running yet, so the first requests
    /// find them warm.
    ///
    /// No more start at the same moment than there are processors to start
    /// them on (`starts_at_once`), and each is handed over as soon as it is
    /// up. Starting LibreOffice is processor work: on one processor four
    /// started together take four times as long as one, and all of them come
    /// up at the same late moment. The first request after a start used to
    /// wait for every worker; it now waits for the first. With a processor
    /// for each worker they all start together, as before.
    pub async fn warm_up(&self) -> Result<()> {
        let mut permits = Vec::new();
        while let Ok(permit) = self.inner.slots.clone().try_acquire_owned() {
            permits.push(permit);
        }
        let missing = permits
            .len()
            .saturating_sub(self.inner.idle.lock().await.len());
        // A place whose worker is already there is free at once. The places
        // kept are those being filled: one permit for each worker to start.
        permits.truncate(missing);
        let mut starts = tokio::task::JoinSet::new();
        let mut waiting = missing;
        let start = |starts: &mut tokio::task::JoinSet<Result<Worker>>| {
            let pool = self.clone();
            starts.spawn(async move { pool.start_worker(None).await });
        };
        for _ in 0..missing.min(self.inner.settings.starts_at_once) {
            start(&mut starts);
            waiting -= 1;
        }
        let mut first_error = None;
        while let Some(started) = starts.join_next().await {
            // The next one starts as this one's processor comes free.
            if waiting > 0 {
                start(&mut starts);
                waiting -= 1;
            }
            match started {
                Ok(Ok(worker)) => {
                    // Into the pool first and its place freed after, so a job
                    // that takes the place finds the worker there.
                    self.inner.idle.lock().await.push(worker);
                    permits.pop();
                }
                Ok(Err(e)) => first_error = first_error.or(Some(e)),
                Err(e) => {
                    first_error = first_error.or(Some(Error::Engine {
                        engine: "libreoffice",
                        message: format!("worker start: {e}"),
                    }))
                }
            }
        }
        drop(permits);
        first_error.map_or(Ok(()), Err)
    }

    /// Pool state for a health endpoint: `workers`, `idle`, `busy`,
    /// `started`, `restarts`, `max_jobs`.
    pub async fn health(&self) -> serde_json::Value {
        let i = &self.inner;
        serde_json::json!({
            "workers": i.settings.workers,
            "idle": i.idle.lock().await.len(),
            "busy": i.settings.workers - i.slots.available_permits(),
            "started": i.started.load(Ordering::Relaxed),
            "restarts": i.restarts.load(Ordering::Relaxed),
            "max_jobs": i.settings.max_jobs,
        })
    }

    /// An idle worker with the font library asked for, or with none, or a new
    /// one. The caller holds a permit. A worker with a library never serves a
    /// job without it, whose document could then be drawn in another
    /// caller's fonts. When no idle worker fits and no place is free, one that
    /// doesn't fit makes way, so the pool never runs more workers than it has
    /// places: a worker with a library first, the one used longest ago.
    async fn checkout(&self, library: Option<&SentFonts>) -> Result<Worker> {
        let fits = |worker: &Worker| match (&worker.library, library) {
            (None, None) => true,
            (Some(has), Some(wanted)) => has.hash() == wanted.hash(),
            _ => false,
        };
        loop {
            let (found, gives_way) = {
                let mut idle = self.inner.idle.lock().await;
                match idle.iter().rposition(fits) {
                    Some(at) => (Some(idle.remove(at)), None),
                    // A place is free for a new one.
                    None if idle.len() <= self.inner.slots.available_permits() => (None, None),
                    None => {
                        let other = idle
                            .iter()
                            .enumerate()
                            .min_by_key(|(_, w)| (w.library.is_none(), w.last_used))
                            .map(|(at, _)| at);
                        (None, other.map(|at| idle.remove(at)))
                    }
                }
            };
            if let Some(mut other) = gives_way {
                tracing::info!(
                    worker = other.id,
                    "LibreOffice worker makes way for one with other fonts"
                );
                self.inner.restarts.fetch_add(1, Ordering::Relaxed);
                other.kill().await;
            }
            let Some(mut worker) = found else {
                return self.start_worker(library).await;
            };
            if worker.is_alive() {
                return Ok(worker);
            }
            tracing::info!(worker = worker.id, "LibreOffice worker died; replacing it");
            self.inner.restarts.fetch_add(1, Ordering::Relaxed);
            worker.kill().await;
        }
    }

    /// A worker with extra fonts, for one job.
    async fn start_dedicated(&self, fonts: &[(String, Vec<u8>)]) -> Result<Worker> {
        let seed = self.seed().await?;
        let mut launch = seed.launch.clone();
        launch.extra_fonts = fonts.to_vec();
        let id = self.inner.next_id.fetch_add(1, Ordering::Relaxed);
        Worker::start(id, &launch, self.inner.settings.start_timeout).await
    }

    /// A worker with the service's fonts, and the font library's when one is
    /// given. The library's directory is the one more thing it may read.
    async fn start_worker(&self, library: Option<&SentFonts>) -> Result<Worker> {
        let seed = self.seed().await?;
        let id = self.inner.next_id.fetch_add(1, Ordering::Relaxed);
        let started = Instant::now();
        let generation = self.inner.generation.load(Ordering::Relaxed);
        let mut launch = std::borrow::Cow::Borrowed(&seed.launch);
        if let Some(library) = library {
            launch
                .to_mut()
                .font_dirs
                .insert(0, library.dir().to_path_buf());
        }
        let mut worker = Worker::start(id, &launch, self.inner.settings.start_timeout).await?;
        worker.generation = generation;
        worker.library = library.cloned();
        self.inner.started.fetch_add(1, Ordering::Relaxed);
        tracing::info!(
            worker = id,
            ms = started.elapsed().as_millis(),
            font_library = library.map(SentFonts::hash),
            "LibreOffice worker started"
        );
        Ok(worker)
    }

    /// Kills `worker` and starts its replacement in the background, holding
    /// the permit meanwhile so the pool never exceeds its size.
    fn retire(&self, mut worker: Worker, permit: OwnedSemaphorePermit, reason: &str) {
        tracing::info!(
            worker = worker.id,
            jobs = worker.jobs,
            reason,
            "LibreOffice worker restarting"
        );
        self.inner.restarts.fetch_add(1, Ordering::Relaxed);
        let pool = self.clone();
        tokio::spawn(async move {
            worker.kill().await;
            // Frees the worker's files now; a replacement can take seconds to start.
            drop(worker);
            match pool.start_worker(None).await {
                Ok(fresh) => pool.inner.idle.lock().await.push(fresh),
                Err(e) => tracing::warn!(error = %e, "LibreOffice worker could not be replaced"),
            }
            drop(permit);
        });
    }

    /// The seed directory, made on first use: the bridge script and a
    /// profile initialised by starting LibreOffice once and letting it
    /// exit.
    async fn seed(&self) -> Result<&Seed> {
        let inner = &self.inner;
        let settings = &inner.settings;
        inner
            .seed
            .get_or_try_init(|| async {
                // A fresh directory with a random name and mode 0700, so no
                // other local user can plant a path or a symlink there.
                let dir = tempfile::Builder::new()
                    .prefix("rusticdoc-seed-")
                    .tempdir()?;
                let (script, seed_profile) = match &settings.bridge {
                    Some(script) => (script.clone(), None),
                    None => {
                        let script = dir.path().join("unobridge.py");
                        tokio::fs::write(&script, BRIDGE).await?;
                        let profile = dir.path().join("profile");
                        init_profile(&settings.bin, &profile, settings.start_timeout).await?;
                        (script, Some(profile))
                    }
                };
                let mut launch = Launch {
                    python: settings.python.clone(),
                    script,
                    soffice: settings.bin.clone(),
                    seed_profile,
                    memory: settings.memory,
                    font_dirs: settings.font_dirs.clone(),
                    rule_dirs: settings.rule_dirs.clone(),
                    extra_fonts: Vec::new(),
                    sandbox: settings.sandbox,
                };
                match sandbox::status(settings.sandbox) {
                    SandboxStatus::On(abi) => match worker::check_sandbox(&launch).await {
                        worker::Check::Readable => {
                            tracing::info!(abi, "LibreOffice workers are confined with Landlock")
                        }
                        // Landlock can't follow some file systems, such as Docker
                        // Desktop's bind mounts from macOS. A worker that can't read
                        // its fonts would be worse than one that isn't confined, so
                        // only a path the check names turns confinement off.
                        worker::Check::Unreadable(path) => {
                            launch.sandbox = false;
                            tracing::warn!(
                                path,
                                "a confined LibreOffice worker can't read this, so workers aren't confined and can read what the service's user can"
                            )
                        }
                        worker::Check::Failed(reason) => tracing::warn!(
                            abi,
                            reason,
                            "LibreOffice workers are confined with Landlock, but the check that they can read their fonts didn't run"
                        ),
                    },
                    SandboxStatus::Unavailable if cfg!(target_os = "linux") => tracing::warn!(
                        "Landlock is unavailable, so LibreOffice workers can read what the service's user can"
                    ),
                    SandboxStatus::Unavailable => {}
                    SandboxStatus::Disabled => tracing::warn!(
                        "RUSTICDOC_LIBREOFFICE_SANDBOX_DISABLED is set, so LibreOffice workers can read what the service's user can"
                    ),
                }
                Ok::<_, Error>(Seed {
                    launch,
                    _dir: dir,
                })
            })
            .await
    }
}

/// Writes the settings into a new profile at `dir` and lets LibreOffice
/// finish it with `--terminate_after_init`.
async fn init_profile(bin: &Path, dir: &Path, timeout: Duration) -> Result<()> {
    tokio::fs::create_dir_all(dir.join("user")).await?;
    let mut options = tokio::fs::OpenOptions::new();
    options.write(true).create_new(true);
    let mut file = options
        .open(dir.join("user/registrymodifications.xcu"))
        .await?;
    tokio::io::AsyncWriteExt::write_all(&mut file, PROFILE_SETTINGS.as_bytes()).await?;
    drop(file);
    let args = vec![
        format!("-env:UserInstallation=file://{}", dir.display()),
        "--headless".into(),
        "--norestore".into(),
        "--nologo".into(),
        "--terminate_after_init".into(),
    ];
    let env = [("HOME", dir.display().to_string())];
    // A first start can ask to be restarted. Start it once more then, so the
    // profile is finished here: a confined worker that restarted couldn't
    // remove the pipe its first start left in /tmp.
    for _ in 0..2 {
        match process::run("libreoffice", bin, &args, dir, &env, timeout).await {
            Ok(()) => break,
            Err(Error::Engine { message, .. }) if is_restart_request(&message) => {}
            Err(e) => return Err(e),
        }
    }
    tracing::info!(path = %dir.display(), "LibreOffice profile initialised");
    Ok(())
}

fn is_restart_request(message: &str) -> bool {
    let code = message.strip_prefix("exit ").map(|rest| {
        rest.split(|c: char| !c.is_ascii_digit())
            .next()
            .unwrap_or("")
    });
    code.and_then(|c| c.parse::<i32>().ok()) == Some(EXIT_RESTART_REQUESTED)
}

/// Bytes in the files under `dir`, without following links. Files may vanish
/// during the walk, and those just do not count.
fn disk_use(dir: &Path) -> u64 {
    let mut total = 0u64;
    let mut pending = vec![dir.to_path_buf()];
    while let Some(next) = pending.pop() {
        let Ok(entries) = std::fs::read_dir(&next) else {
            continue;
        };
        for entry in entries.flatten() {
            let Ok(meta) = entry.metadata() else {
                continue;
            };
            if meta.is_dir() {
                pending.push(entry.path());
            } else {
                total = total.saturating_add(meta.len());
            }
        }
    }
    total
}

async fn disk_use_off_thread(dir: &Path) -> u64 {
    let dir = dir.to_path_buf();
    tokio::task::spawn_blocking(move || disk_use(&dir))
        .await
        .unwrap_or(0)
}

/// Returns once the files under `dir` pass `limit` bytes.
async fn disk_passes(dir: &Path, limit: u64) {
    loop {
        tokio::time::sleep(DISK_POLL).await;
        if disk_use_off_thread(dir).await > limit {
            return;
        }
    }
}

/// The regular files directly in `dir`, by name, except those whose names
/// start with one of `skip`: the images an HTML export writes beside the page.
/// Links and directories are left out, so nothing outside `dir` is read.
fn beside(dir: &Path, skip: &[&str]) -> crate::htmlpack::Files {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Default::default();
    };
    entries
        .flatten()
        .filter(|e| e.file_type().is_ok_and(|t| t.is_file()))
        .filter_map(|e| {
            let name = e.file_name().into_string().ok()?;
            if skip.iter().any(|s| name.starts_with(s)) {
                return None;
            }
            let bytes = std::fs::read(e.path()).ok()?;
            Some((name, bytes::Bytes::from(bytes)))
        })
        .collect()
}

fn copy_dir(from: &Path, to: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(to)?;
    for entry in std::fs::read_dir(from)? {
        let entry = entry?;
        let kind = entry.file_type()?;
        let dest = to.join(entry.file_name());
        if kind.is_dir() {
            copy_dir(&entry.path(), &dest)?;
        } else if kind.is_file() {
            std::fs::copy(entry.path(), dest)?;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_worker_is_never_capped_below_what_libreoffice_opens_a_document_in() {
        assert_eq!(worker_memory(0), 0, "no cap stays no cap");
        assert_eq!(worker_memory(1), MIN_WORKER_MEMORY);
        assert_eq!(worker_memory(1024 * 1024 * 1024), MIN_WORKER_MEMORY);
        assert_eq!(worker_memory(MIN_WORKER_MEMORY), MIN_WORKER_MEMORY);
        assert_eq!(worker_memory(MIN_WORKER_MEMORY + 1), MIN_WORKER_MEMORY + 1);
    }

    #[test]
    fn a_failure_under_a_cap_names_the_cap_and_no_other_failure_does() {
        let capped = 2 * 1024 * 1024 * 1024;
        for gone in [
            "libreoffice gone",
            "could not open the document (wrong password, damaged or unsupported)",
            "the bridge went away: broken pipe",
            "the bridge exited during the conversion",
        ] {
            let said = with_cap_named(gone.to_string(), capped);
            assert!(said.starts_with(gone), "{said}");
            assert!(said.contains("2048 MB"), "{said}");
            assert!(said.contains("RUSTICDOC_ENGINE_MEMORY"), "{said}");
            assert_eq!(with_cap_named(gone.to_string(), 0), gone, "no cap, no hint");
        }
        let other = "the filter is not known".to_string();
        assert_eq!(with_cap_named(other.clone(), capped), other);
    }

    #[test]
    fn the_profile_sends_every_fetch_to_a_dead_proxy() {
        for scheme in ["HTTP", "HTTPS", "FTP"] {
            let name = format!("ooInet{scheme}ProxyName\" oor:op=\"fuse\"><value>127.0.0.1<");
            let port = format!("ooInet{scheme}ProxyPort\" oor:op=\"fuse\"><value>1<");
            assert!(PROFILE_SETTINGS.contains(&name), "{scheme}");
            assert!(PROFILE_SETTINGS.contains(&port), "{scheme}");
        }
        assert!(PROFILE_SETTINGS.contains("ooInetProxyType\" oor:op=\"fuse\"><value>1<"));
    }

    #[test]
    fn restart_requests_are_recognised() {
        assert!(is_restart_request("exit 81: some log line"));
        assert!(!is_restart_request("exit 1"));
        assert!(!is_restart_request("exit 811"));
    }

    #[tokio::test]
    async fn missing_binary_is_an_engine_error() {
        let lo = LibreOffice::new(PathBuf::from("/nonexistent/soffice"), 1);
        let doc = Document::new("a.txt", b"hi".to_vec());
        let err = lo
            .convert(&doc, Format::Pdf, None, Duration::from_secs(5))
            .await
            .unwrap_err();
        assert!(
            matches!(
                err,
                Error::Engine {
                    engine: "libreoffice",
                    ..
                }
            ),
            "{err}"
        );
        assert_eq!(lo.health().await["busy"], 0);
    }

    #[test]
    fn disk_use_counts_nested_files_and_not_links() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(dir.path().join("a/b")).unwrap();
        std::fs::write(dir.path().join("one"), vec![0; 10]).unwrap();
        std::fs::write(dir.path().join("a/b/two"), vec![0; 5]).unwrap();
        let elsewhere = tempfile::tempdir().unwrap();
        std::fs::write(elsewhere.path().join("big"), vec![0; 1000]).unwrap();
        std::os::unix::fs::symlink(elsewhere.path(), dir.path().join("link")).unwrap();
        let links = std::fs::symlink_metadata(dir.path().join("link"))
            .unwrap()
            .len();
        assert_eq!(disk_use(dir.path()), 15 + links);
        assert_eq!(disk_use(&dir.path().join("missing")), 0);
    }

    #[test]
    fn copy_dir_copies_nested_files() {
        let src = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(src.path().join("a/b")).unwrap();
        std::fs::write(src.path().join("a/b/c.txt"), b"x").unwrap();
        let dst = tempfile::tempdir().unwrap();
        copy_dir(src.path(), &dst.path().join("p")).unwrap();
        assert_eq!(std::fs::read(dst.path().join("p/a/b/c.txt")).unwrap(), b"x");
    }

    #[test]
    fn bridge_script_is_embedded() {
        assert!(BRIDGE.contains("--socket-path"));
        assert!(BRIDGE.lines().count() <= 315, "keep the bridge small");
    }
}
