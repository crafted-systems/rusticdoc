//! One warm LibreOffice: a `python3 unobridge.py` child that owns a
//! `soffice` and speaks JSON lines on its stdin and stdout.

use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader, Lines};
use tokio::process::{Child, ChildStdin, ChildStdout, Command};

use crate::error::{Error, Result};

/// What a worker needs to start.
#[derive(Debug, Clone)]
pub(super) struct Launch {
    pub python: PathBuf,
    pub script: PathBuf,
    pub soffice: PathBuf,
    /// An initialised profile to copy, or `None` to start from an empty one.
    pub seed_profile: Option<PathBuf>,
    /// Address space the worker is capped to, in bytes; 0 leaves it uncapped.
    pub memory: u64,
    /// Directories of fonts added to the worker's fontconfig: the mounted one,
    /// and the copy of the stored fonts.
    pub font_dirs: Vec<PathBuf>,
    /// Directories of fontconfig rules, included after the system's.
    pub rule_dirs: Vec<PathBuf>,
    /// Fonts for this worker alone, written to its private directory. A
    /// worker with these serves one job and is thrown away.
    pub extra_fonts: Vec<(String, Vec<u8>)>,
    /// Confine the worker with Landlock where the kernel has it.
    pub sandbox: bool,
}

/// One conversion request, as the bridge reads it.
#[derive(Debug, Serialize)]
pub(super) struct Request<'a> {
    pub id: u64,
    pub input: &'a Path,
    pub output: &'a Path,
    /// An export filter name, or a bare target extension the bridge
    /// resolves against the application that opened the document.
    pub filter: &'a str,
    pub filter_options: &'a Map<String, Value>,
    pub password: Option<&'a str>,
    pub landscape: bool,
    /// Width and height every page style gets, in hundredths of a
    /// millimetre, already turned for `landscape`.
    pub paper: Option<[u32; 2]>,
    /// Top, right, bottom and left margins, in hundredths of a millimetre.
    pub margins: Option<[u32; 4]>,
    /// Scale each sheet's columns to the page width.
    pub fit_to_width: bool,
    pub update_indexes: bool,
}

/// The bridge's answer to a request.
#[derive(Debug, Deserialize)]
pub(super) struct Response {
    pub id: u64,
    pub ok: bool,
    #[serde(default)]
    pub error: Option<String>,
    #[serde(default)]
    pub pages: Option<u64>,
    #[serde(default)]
    pub ms: Option<u64>,
}

#[derive(Debug, Deserialize)]
struct Ready {
    ready: bool,
    #[serde(default)]
    error: Option<String>,
    #[serde(default)]
    soffice_pid: Option<u32>,
}

pub(super) struct Worker {
    pub id: u64,
    child: Child,
    stdin: ChildStdin,
    stdout: Lines<BufReader<ChildStdout>>,
    /// Profile and job files; removed with the worker.
    dir: tempfile::TempDir,
    /// The pool's font generation when this worker started.
    pub generation: u64,
    /// Conversions served so far.
    pub jobs: u64,
    pub last_used: Instant,
    next_request: u64,
    /// The `soffice` the bridge reported, in its own session; killed by pid.
    soffice_pid: Option<u32>,
    /// The font library this worker was started with, kept on disk while the
    /// worker lives. Such a worker serves only jobs that bring the same one.
    pub library: Option<crate::libraries::SentFonts>,
}

/// A fontconfig file for one worker: the system's configuration, plus the
/// mounted directory and any fonts for this worker alone. File names are
/// generated, never taken from the upload.
async fn write_fontconfig(dir: &Path, launch: &Launch) -> Result<Option<PathBuf>> {
    if launch.font_dirs.is_empty() && launch.rule_dirs.is_empty() && launch.extra_fonts.is_empty() {
        return Ok(None);
    }
    let mut conf = String::from(
        "<?xml version=\"1.0\"?>\n<fontconfig>\n<include ignore_missing=\"yes\">/etc/fonts/fonts.conf</include>\n",
    );
    for fonts_dir in &launch.font_dirs {
        conf.push_str(&format!(
            "<dir>{}</dir>\n",
            xml_escape(&fonts_dir.display().to_string())
        ));
    }
    if !launch.extra_fonts.is_empty() {
        let extra = dir.join("fonts");
        tokio::fs::create_dir(&extra).await?;
        for (i, (_, bytes)) in launch.extra_fonts.iter().enumerate() {
            tokio::fs::write(extra.join(format!("font-{i}.ttf")), bytes).await?;
        }
        conf.push_str(&format!(
            "<dir>{}</dir>\n",
            xml_escape(&extra.display().to_string())
        ));
    }
    // Last, so an operator's stand-in comes ahead of the image's: an `<accept>`
    // read later is put directly after the family it names.
    for rules in &launch.rule_dirs {
        conf.push_str(&format!(
            "<include ignore_missing=\"yes\">{}</include>\n",
            xml_escape(&rules.display().to_string())
        ));
    }
    conf.push_str("</fontconfig>\n");
    let path = dir.join("fonts.conf");
    tokio::fs::write(&path, conf).await?;
    Ok(Some(path))
}

/// What [`check_sandbox`] found.
#[derive(Debug, PartialEq, Eq)]
pub(super) enum Check {
    /// A confined worker reads everything it needs.
    Readable,
    /// A confined worker can't read this path: the check named it, or the
    /// interpreter couldn't be run for lack of permission.
    Unreadable(String),
    /// The check couldn't run, for another reason.
    Failed(String),
}

/// Checks that a worker confined as `launch` says can read everything it needs:
/// the interpreter, the bridge, LibreOffice and the fonts.
pub(super) async fn check_sandbox(launch: &Launch) -> Check {
    const CHECK: &str = r#"
import os, sys
for p in sys.argv[1:]:
    try:
        if os.path.isdir(p):
            os.listdir(p)
        elif os.path.exists(p):
            open(p, "rb").close()
    except OSError:
        print(p)
        sys.exit(3)
"#;
    let dir = match tempfile::Builder::new()
        .prefix("rusticdoc-check-")
        .tempdir()
    {
        Ok(dir) => dir,
        Err(e) => return Check::Failed(e.to_string()),
    };
    let paths = readable_paths(launch);
    let readable: Vec<&Path> = paths.iter().map(PathBuf::as_path).collect();
    let sandbox = match super::sandbox::Sandbox::new(true, dir.path(), &readable) {
        Ok(sandbox) => sandbox,
        Err(e) => return Check::Failed(e.to_string()),
    };
    let mut cmd = Command::new(&launch.python);
    crate::process::clean_env(&mut cmd);
    cmd.arg("-I")
        .arg("-c")
        .arg(CHECK)
        .args(&paths)
        .env("HOME", dir.path())
        .current_dir(dir.path())
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .kill_on_drop(true);
    #[cfg(target_os = "linux")]
    if let Some(fd) = sandbox.raw_fd() {
        // SAFETY: the closure only calls prctl and landlock_restrict_self.
        unsafe {
            cmd.pre_exec(move || super::sandbox::enter(fd));
        }
    }
    #[cfg(not(target_os = "linux"))]
    let _ = &sandbox;
    let out = match tokio::time::timeout(Duration::from_secs(20), cmd.output()).await {
        Ok(Ok(out)) => out,
        Ok(Err(e)) if e.kind() == std::io::ErrorKind::PermissionDenied => {
            return Check::Unreadable(launch.python.display().to_string());
        }
        Ok(Err(e)) => return Check::Failed(e.to_string()),
        Err(_) => return Check::Failed("timed out".into()),
    };
    let named = String::from_utf8_lossy(&out.stdout).trim().to_string();
    match out.status.code() {
        Some(0) => Check::Readable,
        Some(3) if !named.is_empty() => Check::Unreadable(named),
        _ => Check::Failed(format!("the check exited with {}", out.status)),
    }
}

/// What a worker reads beyond the system directories: the fonts and their
/// rules, the bridge script, and the interpreter and LibreOffice wherever
/// they are installed.
fn readable_paths(launch: &Launch) -> Vec<PathBuf> {
    let mut paths: Vec<PathBuf> = launch.font_dirs.clone();
    paths.extend(launch.rule_dirs.iter().cloned());
    paths.push(launch.script.clone());
    if launch.python.is_absolute() {
        paths.push(launch.python.clone());
    }
    // soffice.bin sits in program/ under the installation, which it reads.
    if let Some(dir) = launch.soffice.parent() {
        let install = match dir.file_name() {
            Some(name) if name == "program" => dir.parent().unwrap_or(dir),
            _ => dir,
        };
        paths.push(install.to_path_buf());
    }
    // Never the whole file system.
    paths.retain(|p| p.parent().is_some());
    paths
}

fn xml_escape(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

impl Worker {
    /// Starts the bridge and waits for its ready line.
    pub async fn start(id: u64, launch: &Launch, start_timeout: Duration) -> Result<Self> {
        let dir = tempfile::Builder::new()
            .prefix("rusticdoc-worker-")
            .tempdir()?;
        let profile = dir.path().join("profile");
        match &launch.seed_profile {
            Some(seed) => {
                let (from, to) = (seed.clone(), profile.clone());
                tokio::task::spawn_blocking(move || super::copy_dir(&from, &to))
                    .await
                    .map_err(|e| engine(format!("profile copy: {e}")))??;
            }
            None => tokio::fs::create_dir(&profile).await?,
        }
        // LibreOffice honours TMPDIR for its temporary files; the private
        // worker directory keeps them away from other local users.
        let tmp = dir.path().join("tmp");
        tokio::fs::create_dir(&tmp).await?;
        let pipe = format!(
            "rusticdoc-{}-{id}-{}",
            std::process::id(),
            uuid::Uuid::new_v4().simple()
        );
        let readable = readable_paths(launch);
        let readable: Vec<&Path> = readable.iter().map(PathBuf::as_path).collect();
        let sandbox = super::sandbox::Sandbox::new(launch.sandbox, dir.path(), &readable)
            .map_err(|e| engine(format!("cannot build the worker's sandbox: {e}")))?;
        let mut cmd = Command::new(&launch.python);
        crate::process::clean_env(&mut cmd);
        if let Some(conf) = write_fontconfig(dir.path(), launch).await? {
            cmd.env("FONTCONFIG_FILE", conf);
        }
        cmd.arg(&launch.script)
            .arg("--socket-path")
            .arg(&pipe)
            .arg("--profile")
            .arg(&profile)
            .arg("--soffice")
            .arg(&launch.soffice)
            .env("HOME", dir.path())
            .env("TMPDIR", &tmp)
            .current_dir(dir.path())
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .process_group(0)
            .kill_on_drop(true);
        // Cap the worker's address space and confine it with Landlock. soffice,
        // launched by the bridge, inherits both. Linux enforces RLIMIT_AS; macOS
        // accepts but ignores it, and has no Landlock.
        #[cfg(target_os = "linux")]
        {
            let memory = launch.memory;
            let landlock = sandbox.raw_fd();
            if memory > 0 || landlock.is_some() {
                // SAFETY: the closure only calls setrlimit, prctl and
                // landlock_restrict_self, which are async-signal-safe, and
                // allocates nothing. The ruleset stays open until spawn returns.
                unsafe {
                    cmd.pre_exec(move || {
                        if memory > 0 {
                            let limit = libc::rlimit {
                                rlim_cur: memory as _,
                                rlim_max: memory as _,
                            };
                            if libc::setrlimit(libc::RLIMIT_AS, &limit) != 0 {
                                return Err(std::io::Error::last_os_error());
                            }
                        }
                        if let Some(fd) = landlock {
                            super::sandbox::enter(fd)?;
                        }
                        Ok(())
                    });
                }
            }
        }
        // macOS does not enforce the cap; keep the fields read so they are not dead.
        #[cfg(not(target_os = "linux"))]
        let _ = (launch.memory, &sandbox);
        let mut child = cmd.spawn().map_err(|e| {
            engine(format!(
                "cannot start the bridge {}: {e}",
                launch.python.display()
            ))
        })?;
        #[cfg(target_os = "linux")]
        drop(sandbox);
        if let Some(stderr) = child.stderr.take() {
            tokio::spawn(log_stderr(id, stderr));
        }
        let stdin = child.stdin.take().ok_or_else(|| engine("bridge stdin"))?;
        let stdout = child.stdout.take().ok_or_else(|| engine("bridge stdout"))?;
        let mut worker = Self {
            id,
            child,
            stdin,
            stdout: BufReader::new(stdout).lines(),
            dir,
            generation: 0,
            jobs: 0,
            last_used: Instant::now(),
            next_request: 1,
            soffice_pid: None,
            library: None,
        };
        let line = match tokio::time::timeout(start_timeout, worker.stdout.next_line()).await {
            Ok(Ok(Some(line))) => line,
            Ok(Ok(None)) | Ok(Err(_)) => {
                worker.kill().await;
                return Err(engine("the bridge exited before it was ready"));
            }
            Err(_) => {
                worker.kill().await;
                return Err(engine(format!(
                    "LibreOffice did not start within {start_timeout:?}"
                )));
            }
        };
        let ready: Ready = serde_json::from_str(&line)
            .map_err(|e| engine(format!("unexpected bridge greeting '{line}': {e}")))?;
        worker.soffice_pid = ready.soffice_pid;
        if !ready.ready {
            worker.kill().await;
            return Err(engine(format!(
                "LibreOffice did not start: {}",
                ready.error.unwrap_or_default()
            )));
        }
        Ok(worker)
    }

    /// Where this worker's job files go.
    pub fn dir(&self) -> &Path {
        self.dir.path()
    }

    /// False once the bridge process has exited.
    pub fn is_alive(&mut self) -> bool {
        matches!(self.child.try_wait(), Ok(None))
    }

    pub fn next_request_id(&mut self) -> u64 {
        let id = self.next_request;
        self.next_request += 1;
        id
    }

    /// Sends one request and reads its answer. An error means the bridge
    /// is gone; a `Response` with `ok: false` means the document failed
    /// and the worker is still usable.
    pub async fn call(&mut self, req: &Request<'_>) -> Result<Response> {
        let mut line = serde_json::to_vec(req).map_err(|e| engine(e.to_string()))?;
        line.push(b'\n');
        self.stdin
            .write_all(&line)
            .await
            .map_err(|e| engine(format!("the bridge went away: {e}")))?;
        let reply = self
            .stdout
            .next_line()
            .await
            .map_err(|e| engine(format!("the bridge went away: {e}")))?
            .ok_or_else(|| engine("the bridge exited during the conversion"))?;
        let resp: Response = serde_json::from_str(&reply)
            .map_err(|e| engine(format!("unexpected bridge reply '{reply}': {e}")))?;
        if resp.id != req.id {
            return Err(engine(format!(
                "bridge answered request {} instead of {}",
                resp.id, req.id
            )));
        }
        Ok(resp)
    }

    /// Kills the bridge's process group and its `soffice`, and reaps the
    /// bridge.
    pub async fn kill(&mut self) {
        self.kill_tree();
        let _ = self.child.wait().await;
    }

    /// SIGKILLs the bridge's process group (the bridge leads it) and the
    /// group of the `soffice` it reported, which runs in a session of its own.
    fn kill_tree(&mut self) {
        // The bridge's process group is ours to signal: the bridge stays a
        // zombie until this side reaps it, so its group id cannot be
        // reused. The soffice pid is only signalled while the bridge is
        // still running; once the bridge has exited, PDEATHSIG and the
        // bridge's own cleanup have dealt with soffice, and the pid could
        // already belong to someone else.
        let bridge_alive = matches!(self.child.try_wait(), Ok(None));
        let mut targets: Vec<i32> = Vec::with_capacity(2);
        if let Some(pid) = self.child.id() {
            targets.push(-(pid as i32));
        }
        if let Some(pid) = self.soffice_pid.take()
            && bridge_alive
        {
            // The bridge starts it in a session of its own, so it leads a
            // group: whatever it started goes with it. When the binary is the
            // `soffice` wrapper, that is where the real `soffice.bin` is.
            targets.push(-(pid as i32));
            targets.push(pid as i32);
        }
        for target in targets {
            // SAFETY: kill(2) takes two integers and touches no memory.
            unsafe {
                libc::kill(target, libc::SIGKILL);
            }
        }
    }
}

/// Longest line of a worker's stderr that is logged.
const MAX_STDERR_LINE: usize = 2048;

/// Logs what the bridge and its LibreOffice print to stderr, a line at a time,
/// as the value of a field. Left as the service's own stderr, a child that
/// works on clients' documents could write lines that read as the service's.
async fn log_stderr(worker: u64, mut stderr: tokio::process::ChildStderr) {
    use tokio::io::AsyncReadExt as _;
    let emit = |line: &mut Vec<u8>| {
        let text = String::from_utf8_lossy(line);
        let text = text.trim_end();
        if !text.is_empty() {
            tracing::info!(worker, line = text, "libreoffice stderr");
        }
        line.clear();
    };
    let mut line = Vec::new();
    let mut chunk = vec![0u8; 4096];
    while let Ok(n) = stderr.read(&mut chunk).await {
        if n == 0 {
            break;
        }
        for &byte in &chunk[..n] {
            if byte == b'\n' {
                emit(&mut line);
            } else if line.len() < MAX_STDERR_LINE {
                line.push(byte);
            }
        }
    }
    emit(&mut line);
}

impl Drop for Worker {
    fn drop(&mut self) {
        self.kill_tree();
    }
}

fn engine(message: impl Into<String>) -> Error {
    Error::Engine {
        engine: "libreoffice",
        message: message.into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn launch(soffice: &str) -> Launch {
        Launch {
            python: PathBuf::from("python3"),
            script: PathBuf::from("/tmp/seed/unobridge.py"),
            soffice: PathBuf::from(soffice),
            seed_profile: None,
            memory: 0,
            font_dirs: vec![PathBuf::from("/fonts")],
            rule_dirs: Vec::new(),
            extra_fonts: Vec::new(),
            sandbox: true,
        }
    }

    #[test]
    fn a_worker_reads_the_installation_and_never_the_whole_file_system() {
        let paths = readable_paths(&launch("/usr/lib/libreoffice/program/soffice.bin"));
        assert!(
            paths.contains(&PathBuf::from("/usr/lib/libreoffice")),
            "{paths:?}"
        );
        let paths = readable_paths(&launch("/nonexistent/soffice"));
        assert!(paths.contains(&PathBuf::from("/nonexistent")), "{paths:?}");
        for soffice in ["/soffice", "soffice", "/program/soffice.bin"] {
            let paths = readable_paths(&launch(soffice));
            assert!(
                !paths.iter().any(|p| p == Path::new("/")),
                "{soffice}: {paths:?}"
            );
            assert!(
                !paths.iter().any(|p| p.as_os_str().is_empty()),
                "{soffice}: {paths:?}"
            );
        }
    }
}
