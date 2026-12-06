//! The LibreOffice worker pool, driven against a fake bridge: a Python
//! script that speaks the bridge's JSON-lines protocol and writes the
//! request it received as the "converted" file. Needs `python3` on PATH,
//! not LibreOffice.

use std::path::PathBuf;
use std::time::{Duration, Instant};

use rusticdoc_core::convert::{ConvertOptions, LibreOffice};
use rusticdoc_core::{Document, Error, Format};

/// A fake bridge in `mode`: `ok` answers every request; `fail` answers
/// `ok:false`; `hang` never answers and keeps a `sleep` child in its own
/// session, reported as the soffice pid; `slow` answers after 300 ms;
/// `slow-start` takes 500 ms to say it is ready; `die-after:N` exits after
/// N answers. It appends its own pid and its
/// child's to `pids-<mode>` next to the script, and echoes each request,
/// plus its `TMPDIR` and profile, as the "converted" file.
fn fake_bridge(dir: &tempfile::TempDir, mode: &str) -> PathBuf {
    let script = format!(
        r#"
import json, os, subprocess, sys, time
MODE = {mode:?}
args = sys.argv[1:]
assert "--socket-path" in args and "--profile" in args and "--soffice" in args, args
profile = args[args.index("--profile") + 1]
assert os.path.isdir(profile), "profile directory missing"
child = os.getpid()
if MODE == "hang":
    child = subprocess.Popen(["sleep", "3600"], start_new_session=True).pid
with open(os.path.join(os.path.dirname(os.path.abspath(__file__)), "pids-" + MODE), "a") as f:
    f.write("%d %d\n" % (os.getpid(), child))
if MODE == "slow-start":
    time.sleep(0.5)
print(json.dumps({{"ready": True, "soffice_pid": child}}), flush=True)
served = 0
for line in sys.stdin:
    req = json.loads(line)
    req["tmpdir"] = os.environ.get("TMPDIR")
    req["profile"] = profile
    req["pid"] = os.getpid()
    conf = os.environ.get("FONTCONFIG_FILE")
    req["fontconfig"] = open(conf).read() if conf else None
    if MODE == "hang":
        time.sleep(3600)
    if MODE == "slow":
        time.sleep(0.3)
    flood_mark = os.path.join(os.path.dirname(os.path.abspath(__file__)), "flooded")
    if MODE == "flood" and not os.path.exists(flood_mark):
        open(flood_mark, "w").write(os.path.dirname(req["output"]))
        with open(req["output"] + ".tmp", "wb") as f:
            for _ in range(2000):
                f.write(b"x" * 1024 * 1024)
                f.flush()
                time.sleep(0.005)
    if MODE == "fail":
        print(json.dumps({{"id": req["id"], "ok": False, "error": "no filter for that"}}), flush=True)
        continue
    if MODE == "html":
        # As LibreOffice's HTML export does: images beside the page. A link
        # beside it must not be followed out of the job's directory.
        out_dir = os.path.dirname(req["output"])
        with open(os.path.join(out_dir, "output_html_1a2b.png"), "wb") as f:
            f.write(b"\x89PNG\r\n\x1a\nimage")
        secret = os.path.join(os.path.dirname(os.path.abspath(__file__)), "secret.png")
        with open(secret, "wb") as f:
            f.write(b"SECRET")
        os.symlink(secret, os.path.join(out_dir, "link.png"))
        with open(req["output"], "w") as f:
            f.write('<html><head><title>Filter %s</title></head><body><p>Hello</p>'
                    '<img src="output_html_1a2b.png"><img src="link.png">'
                    '<img src="input.docx"></body></html>' % req["filter"])
        print(json.dumps({{"id": req["id"], "ok": True, "pages": 1, "ms": 1}}), flush=True)
        continue
    with open(req["output"], "w") as f:
        json.dump(req, f)
    print(json.dumps({{"id": req["id"], "ok": True, "pages": 1, "ms": 1}}), flush=True)
    served += 1
    if MODE.startswith("die-after:") and served >= int(MODE.split(":")[1]):
        sys.exit(3)
"#
    );
    let path = dir.path().join(format!("bridge-{mode}.py"));
    std::fs::write(&path, script).unwrap();
    path
}

/// A pool of fake bridges. They write beside their script, outside the worker's
/// directory, so they run without the sandbox; the sandbox has tests of its own.
fn pool(dir: &tempfile::TempDir, mode: &str, workers: usize) -> LibreOffice {
    LibreOffice::new(PathBuf::from("/nonexistent/soffice"), workers)
        .with_bridge(fake_bridge(dir, mode))
        .with_start_timeout(Duration::from_secs(20))
        .with_sandbox(false)
}

fn docx() -> Document {
    Document::new("report.docx", b"PK\x03\x04 not really".to_vec())
}

/// The request the fake bridge saw, read back from the "converted" file.
fn request(out: &Document) -> serde_json::Value {
    serde_json::from_slice(&out.bytes).unwrap()
}

async fn settle(lo: &LibreOffice, idle: u64) {
    let deadline = Instant::now() + Duration::from_secs(10);
    while lo.health().await["idle"] != idle {
        assert!(
            Instant::now() < deadline,
            "pool never settled: {}",
            lo.health().await
        );
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
}

#[tokio::test]
async fn converts_through_the_bridge() {
    let dir = tempfile::tempdir().unwrap();
    let lo = pool(&dir, "ok", 2);
    let out = lo
        .convert(&docx(), Format::Pdf, None, Duration::from_secs(10))
        .await
        .unwrap();
    assert_eq!(out.name, "report.pdf");
    let req = request(&out);
    assert_eq!(req["filter"], "pdf");
    assert_eq!(req["landscape"], false);
    assert!(req["password"].is_null());
    assert!(req["input"].as_str().unwrap().ends_with("input.docx"));
    // LibreOffice's temporary files go under the worker's private directory.
    let worker_dir = PathBuf::from(req["profile"].as_str().unwrap());
    let tmpdir = PathBuf::from(req["tmpdir"].as_str().unwrap());
    assert!(tmpdir.starts_with(worker_dir.parent().unwrap()), "{req}");
    assert!(tmpdir.is_dir());
    assert_eq!(req["filter_options"]["ExportFormFields"], true);
    assert!(req["filter_options"].get("SelectPdfVersion").is_none());

    let health = lo.health().await;
    assert_eq!(health["workers"], 2);
    assert_eq!(health["idle"], 1);
    assert_eq!(health["busy"], 0);
    assert_eq!(health["started"], 1);
    assert_eq!(health["restarts"], 0);
}

#[tokio::test]
async fn html_and_email_carry_the_images_written_beside_the_page() {
    let dir = tempfile::tempdir().unwrap();
    let lo = pool(&dir, "html", 1);
    let out = lo
        .convert(&docx(), Format::Html, None, Duration::from_secs(10))
        .await
        .unwrap();
    assert_eq!(out.name, "report.html");
    let html = String::from_utf8(out.bytes.to_vec()).unwrap();
    assert!(html.contains("<title>Filter html</title>"), "{html}");
    assert!(
        html.contains(r#"<img src="data:image/png;base64,iVBORw0KGgppbWFnZQ==">"#),
        "{html}"
    );
    // Neither a link nor the input is read.
    assert!(
        html.contains(r#"<img src="link.png"><img src="input.docx">"#),
        "{html}"
    );

    let out = lo
        .convert(&docx(), Format::Eml, None, Duration::from_secs(10))
        .await
        .unwrap();
    assert_eq!(out.name, "report.eml");
    assert_eq!(out.content_type(), "message/rfc822");
    let eml = String::from_utf8(out.bytes.to_vec()).unwrap();
    // LibreOffice was asked for HTML.
    assert!(
        eml.starts_with("MIME-Version: 1.0\r\nSubject: Filter html\r\n"),
        "{eml}"
    );
    assert_eq!(eml.matches("Content-ID: <").count(), 1, "{eml}");
    assert!(
        eml.contains("Content-ID: <1.output_html_1a2b.png@rusticdoc>"),
        "{eml}"
    );
    assert!(!eml.contains("U0VDUkVU"), "the linked file was read: {eml}");
}

#[tokio::test]
async fn options_become_filter_properties() {
    let dir = tempfile::tempdir().unwrap();
    let lo = pool(&dir, "ok", 1);
    let options = ConvertOptions {
        pdfa: Some(rusticdoc_core::job::PdfaLevel::A2b),
        pdfua: true,
        landscape: true,
        native_page_ranges: Some("1-2".into()),
        single_page_sheets: true,
        quality: 50,
        max_image_resolution: 150,
        password: Some("secret".into()),
        ..Default::default()
    };
    let out = lo
        .convert_with(&docx(), Format::Pdf, &options, Duration::from_secs(10))
        .await
        .unwrap();
    let req = request(&out);
    let data = &req["filter_options"];
    assert_eq!(data["SelectPdfVersion"], 2);
    assert_eq!(data["PDFUACompliance"], true);
    assert_eq!(data["PageRange"], "1-2");
    assert_eq!(data["SinglePageSheets"], true);
    assert_eq!(data["Quality"], 50);
    assert_eq!(data["MaxImageResolution"], 150);
    assert_eq!(req["landscape"], true);
    assert_eq!(req["password"], "secret");
    // No page geometry unless asked for.
    assert_eq!(req["paper"], serde_json::Value::Null);
    assert_eq!(req["margins"], serde_json::Value::Null);
    assert_eq!(req["fit_to_width"], false);

    // Paper goes in turned for landscape, in hundredths of a millimetre.
    let page = ConvertOptions {
        landscape: true,
        paper_size: Some(rusticdoc_core::page::PaperSize::parse("A4").unwrap()),
        margins: Some(rusticdoc_core::page::Margins::parse("1cm 2cm 3cm 4cm").unwrap()),
        fit_to_width: true,
        ..Default::default()
    };
    let out = lo
        .convert_with(&docx(), Format::Pdf, &page, Duration::from_secs(10))
        .await
        .unwrap();
    let req = request(&out);
    assert_eq!(req["paper"], serde_json::json!([29700, 21000]));
    assert_eq!(req["margins"], serde_json::json!([1000, 2000, 3000, 4000]));
    assert_eq!(req["fit_to_width"], true);

    // Non-PDF targets carry no PDF filter data.
    let out = lo
        .convert_with(&docx(), Format::Odt, &options, Duration::from_secs(10))
        .await
        .unwrap();
    assert_eq!(out.name, "report.odt");
    let req = request(&out);
    assert_eq!(req["filter"], "odt");
    assert_eq!(req["filter_options"], serde_json::json!({}));

    let bad = ConvertOptions {
        max_image_resolution: 299,
        ..Default::default()
    };
    let err = lo
        .convert_with(&docx(), Format::Pdf, &bad, Duration::from_secs(10))
        .await
        .unwrap_err();
    assert!(matches!(err, Error::InvalidRequest(_)), "{err}");
}

#[tokio::test]
async fn rejected_documents_keep_the_worker() {
    let dir = tempfile::tempdir().unwrap();
    let lo = pool(&dir, "fail", 1);
    for _ in 0..2 {
        let err = lo
            .convert(&docx(), Format::Pdf, None, Duration::from_secs(10))
            .await
            .unwrap_err();
        match err {
            Error::Engine { engine, message } => {
                assert_eq!(engine, "libreoffice");
                assert_eq!(message, "no filter for that");
            }
            other => panic!("unexpected {other}"),
        }
    }
    let health = lo.health().await;
    assert_eq!(health["started"], 1);
    assert_eq!(health["restarts"], 0);
    assert_eq!(health["idle"], 1);
}

#[tokio::test]
async fn timeout_kills_and_replaces_the_worker() {
    let dir = tempfile::tempdir().unwrap();
    let lo = pool(&dir, "hang", 1);
    let started = Instant::now();
    let err = lo
        .convert(&docx(), Format::Pdf, None, Duration::from_millis(300))
        .await
        .unwrap_err();
    assert!(matches!(err, Error::Timeout(_)), "{err}");
    assert!(started.elapsed() < Duration::from_secs(5));
    // The replacement is started in the background while the slot stays
    // taken, so the pool never grows past its size.
    settle(&lo, 1).await;
    let health = lo.health().await;
    assert_eq!(health["restarts"], 1);
    assert_eq!(health["started"], 2);
    assert_eq!(health["busy"], 0);
}

/// True while a process with `pid` exists (zombies included).
fn process_exists(pid: i32) -> bool {
    // SAFETY: kill(2) with signal 0 only checks for the process.
    unsafe { libc::kill(pid, 0) == 0 }
}

async fn wait_gone(pid: i32) -> bool {
    let deadline = Instant::now() + Duration::from_secs(5);
    while process_exists(pid) && Instant::now() < deadline {
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    !process_exists(pid)
}

#[tokio::test]
async fn a_timed_out_worker_leaves_no_process_behind() {
    let dir = tempfile::tempdir().unwrap();
    let lo = pool(&dir, "hang", 1);
    let err = lo
        .convert(&docx(), Format::Pdf, None, Duration::from_millis(300))
        .await
        .unwrap_err();
    assert!(matches!(err, Error::Timeout(_)), "{err}");
    settle(&lo, 1).await;
    let pids = std::fs::read_to_string(dir.path().join("pids-hang")).unwrap();
    let rows: Vec<Vec<i32>> = pids
        .lines()
        .map(|l| l.split(' ').map(|n| n.parse().unwrap()).collect())
        .collect();
    assert_eq!(rows.len(), 2, "the worker and its replacement: {pids}");
    // The timed-out bridge and its "soffice" (a sleep in its own session,
    // which a group kill would miss) are both gone.
    assert!(
        wait_gone(rows[0][0]).await,
        "bridge {} survived",
        rows[0][0]
    );
    assert!(
        wait_gone(rows[0][1]).await,
        "soffice {} survived",
        rows[0][1]
    );
    // The replacement is alive until the pool is dropped, then its
    // "soffice" is killed too.
    assert!(process_exists(rows[1][1]));
    drop(lo);
    assert!(
        wait_gone(rows[1][1]).await,
        "soffice {} outlived the pool",
        rows[1][1]
    );
}

#[tokio::test]
async fn workers_are_recycled_after_max_jobs() {
    let dir = tempfile::tempdir().unwrap();
    let lo = pool(&dir, "ok", 1).with_max_jobs(2);
    for _ in 0..5 {
        lo.convert(&docx(), Format::Pdf, None, Duration::from_secs(10))
            .await
            .unwrap();
    }
    settle(&lo, 1).await;
    let health = lo.health().await;
    assert_eq!(health["max_jobs"], 2);
    assert_eq!(health["restarts"], 2);
    assert_eq!(health["started"], 3);
}

#[tokio::test]
async fn a_crashed_worker_is_replaced_on_the_next_job() {
    let dir = tempfile::tempdir().unwrap();
    let lo = pool(&dir, "die-after:1", 1).with_max_jobs(100);
    lo.convert(&docx(), Format::Pdf, None, Duration::from_secs(10))
        .await
        .unwrap();
    // Let the bridge exit before it is picked again.
    tokio::time::sleep(Duration::from_millis(300)).await;
    lo.convert(&docx(), Format::Pdf, None, Duration::from_secs(10))
        .await
        .unwrap();
    settle(&lo, 1).await;
    let health = lo.health().await;
    assert!(health["restarts"].as_u64().unwrap() >= 1, "{health}");
    assert!(health["started"].as_u64().unwrap() >= 2, "{health}");
}

#[tokio::test]
async fn warm_up_starts_every_worker() {
    let dir = tempfile::tempdir().unwrap();
    let lo = pool(&dir, "ok", 3);
    lo.warm_up().await.unwrap();
    let health = lo.health().await;
    assert_eq!(health["idle"], 3);
    assert_eq!(health["started"], 3);
    // A second warm-up starts nothing.
    lo.warm_up().await.unwrap();
    assert_eq!(lo.health().await["started"], 3);
}

#[tokio::test]
async fn warm_up_one_at_a_time_still_starts_every_worker() {
    let dir = tempfile::tempdir().unwrap();
    let lo = pool(&dir, "ok", 3).with_starts_at_once(1);
    lo.warm_up().await.unwrap();
    let health = lo.health().await;
    assert_eq!(health["idle"], 3);
    assert_eq!(health["started"], 3);
    assert_eq!(health["busy"], 0);
}

/// On one processor the workers start one after another, and the first job
/// is served by the first of them while the others are still starting. It
/// used to wait for them all.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn a_job_is_served_by_the_first_worker_up_while_the_others_start() {
    let dir = tempfile::tempdir().unwrap();
    let lo = pool(&dir, "slow-start", 3).with_starts_at_once(1);
    let warming = {
        let lo = lo.clone();
        tokio::spawn(async move { lo.warm_up().await })
    };
    // Let the warm-up take every place, as it does when the service starts.
    while lo.health().await["busy"] != 3 {
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
    lo.convert(&docx(), Format::Pdf, None, Duration::from_secs(20))
        .await
        .unwrap();
    // Each start takes half a second, so two are still to come up.
    let health = lo.health().await;
    assert!(health["started"].as_u64().unwrap() < 3, "{health}");
    // No worker beyond the pool's three was started for the job.
    warming.await.unwrap().unwrap();
    settle(&lo, 3).await;
    assert_eq!(lo.health().await["started"], 3);
}

/// With a processor for each, they start together, as they always did.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn warm_up_starts_as_many_at_once_as_it_is_given_processors() {
    let dir = tempfile::tempdir().unwrap();
    let lo = pool(&dir, "slow-start", 3).with_starts_at_once(3);
    let warming = {
        let lo = lo.clone();
        tokio::spawn(async move { lo.warm_up().await })
    };
    // All three are under way before any is up. One at a time, the third
    // would not begin until two were.
    let begun = || {
        std::fs::read_to_string(dir.path().join("pids-slow-start"))
            .map_or(0, |pids| pids.lines().count())
    };
    let deadline = Instant::now() + Duration::from_secs(10);
    while begun() < 3 {
        assert!(Instant::now() < deadline, "only {} began", begun());
        tokio::time::sleep(Duration::from_millis(5)).await;
    }
    let health = lo.health().await;
    assert!(health["started"].as_u64().unwrap() < 2, "{health}");
    warming.await.unwrap().unwrap();
    assert_eq!(lo.health().await["idle"], 3);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn jobs_run_in_parallel_up_to_the_pool_size() {
    let dir = tempfile::tempdir().unwrap();
    let lo = pool(&dir, "slow", 2);
    lo.warm_up().await.unwrap();
    let started = Instant::now();
    let jobs: Vec<_> = (0..4)
        .map(|_| {
            let lo = lo.clone();
            tokio::spawn(async move {
                lo.convert(&docx(), Format::Pdf, None, Duration::from_secs(10))
                    .await
                    .unwrap()
            })
        })
        .collect();
    for job in jobs {
        job.await.unwrap();
    }
    let elapsed = started.elapsed();
    // Four 300 ms jobs on two workers: two rounds, not four.
    assert!(elapsed >= Duration::from_millis(600), "{elapsed:?}");
    assert!(elapsed < Duration::from_millis(1100), "{elapsed:?}");
    assert_eq!(lo.health().await["started"], 2);
}

#[tokio::test]
async fn missing_bridge_is_an_engine_error() {
    let lo = LibreOffice::new(PathBuf::from("/nonexistent/soffice"), 1)
        .with_bridge(PathBuf::from("/nonexistent/bridge.py"));
    let err = lo
        .convert(&docx(), Format::Pdf, None, Duration::from_secs(10))
        .await
        .unwrap_err();
    assert!(matches!(err, Error::Engine { .. }), "{err}");
    assert_eq!(lo.health().await["busy"], 0);
}

#[tokio::test]
async fn a_conversion_that_floods_the_disk_is_stopped_and_cleaned_up() {
    let dir = tempfile::tempdir().unwrap();
    let lo = pool(&dir, "flood", 1).with_max_disk(8 * 1024 * 1024);
    let started = Instant::now();
    let err = lo
        .convert(&docx(), Format::Pdf, None, Duration::from_secs(30))
        .await
        .unwrap_err();
    assert!(matches!(err, Error::InvalidRequest(_)), "{err}");
    assert!(err.to_string().contains("report.docx"), "{err}");
    assert!(err.is_client_error());
    assert!(
        started.elapsed() < Duration::from_secs(10),
        "stopped at the limit, not the time limit: {:?}",
        started.elapsed()
    );
    settle(&lo, 1).await;
    let job_dir = std::fs::read_to_string(dir.path().join("flooded")).unwrap();
    assert!(
        !std::path::Path::new(&job_dir).exists(),
        "the worker's files outlived it"
    );
    // The replacement takes the next job as if nothing had happened.
    let out = lo
        .convert(&docx(), Format::Pdf, None, Duration::from_secs(10))
        .await
        .unwrap();
    assert_eq!(request(&out)["filter"], "pdf");
}

#[tokio::test]
async fn a_large_input_does_not_count_against_the_disk_limit() {
    let dir = tempfile::tempdir().unwrap();
    let lo = pool(&dir, "slow", 1).with_max_disk(1024);
    let big = Document::new("big.docx", vec![0u8; 4 * 1024 * 1024]);
    lo.convert(&big, Format::Pdf, None, Duration::from_secs(10))
        .await
        .unwrap();
}

/// A bridge that, for each request, tries what a compromised LibreOffice might,
/// and reports what worked as the "converted" file.
fn probe_bridge(dir: &tempfile::TempDir, secret: &std::path::Path) -> PathBuf {
    let script = format!(
        r#"
import json, os, sys
SECRET = {secret:?}
def attempt(f):
    try:
        f()
        return True
    except OSError:
        return False
print(json.dumps({{"ready": True, "soffice_pid": None}}), flush=True)
for line in sys.stdin:
    req = json.loads(line)
    job = os.path.dirname(req["output"])
    seen = {{
        "own_input": attempt(lambda: open(req["input"], "rb").read()),
        "own_scratch": attempt(lambda: open(os.path.join(os.environ["TMPDIR"], "x"), "w").write("x")),
        "other_file": attempt(lambda: open(SECRET, "rb").read()),
        "other_dir": attempt(lambda: os.listdir(os.path.dirname(SECRET))),
        "list_tmp": attempt(lambda: os.listdir("/tmp")),
        "write_tmp": attempt(lambda: open("/tmp/rusticdoc-probe-%d" % os.getpid(), "w").write("x")),
        "proc": attempt(lambda: open("/proc/1/cmdline", "rb").read()),
        "system": attempt(lambda: open("/etc/passwd", "rb").read()),
    }}
    with open(req["output"], "w") as f:
        json.dump(seen, f)
    print(json.dumps({{"id": req["id"], "ok": True, "pages": 1, "ms": 1}}), flush=True)
"#
    );
    let path = dir.path().join("bridge-probe.py");
    std::fs::write(&path, script).unwrap();
    path
}

async fn probe(sandbox: bool) -> serde_json::Value {
    let dir = tempfile::tempdir().unwrap();
    // Another request's files, under the same temporary directory.
    let other = tempfile::Builder::new()
        .prefix("rusticdoc-")
        .tempdir()
        .unwrap();
    let secret = other.path().join("input.docx");
    std::fs::write(&secret, b"another request").unwrap();
    let lo = LibreOffice::new(PathBuf::from("/nonexistent/soffice"), 1)
        .with_bridge(probe_bridge(&dir, &secret))
        .with_start_timeout(Duration::from_secs(20))
        .with_sandbox(sandbox);
    let out = lo
        .convert(&docx(), Format::Pdf, None, Duration::from_secs(20))
        .await
        .unwrap();
    serde_json::from_slice(&out.bytes).unwrap()
}

#[tokio::test]
async fn a_confined_worker_reaches_only_its_own_directory() {
    let lo = LibreOffice::new(PathBuf::from("/nonexistent/soffice"), 1);
    let rusticdoc_core::convert::SandboxStatus::On(abi) = lo.sandbox_status() else {
        eprintln!("skipped: Landlock is unavailable here");
        return;
    };
    let seen = probe(true).await;
    assert_eq!(seen["own_input"], true, "{seen}");
    assert_eq!(seen["own_scratch"], true, "{seen}");
    assert_eq!(seen["system"], true, "{seen}");
    assert_eq!(seen["other_file"], false, "ABI {abi}: {seen}");
    assert_eq!(seen["other_dir"], false, "ABI {abi}: {seen}");
    assert_eq!(seen["list_tmp"], false, "ABI {abi}: {seen}");
    assert_eq!(seen["write_tmp"], false, "ABI {abi}: {seen}");
    assert_eq!(seen["proc"], false, "ABI {abi}: {seen}");
}

#[tokio::test]
async fn without_the_sandbox_a_worker_reaches_other_files() {
    if !cfg!(target_os = "linux") {
        return;
    }
    let seen = probe(false).await;
    assert_eq!(seen["other_file"], true, "{seen}");
    assert_eq!(seen["list_tmp"], true, "{seen}");
}

/// The smallest font the parsers accept, with `family` in its name table.
fn minimal_font(family: &str) -> Vec<u8> {
    let be16 = |v: u16| v.to_be_bytes().to_vec();
    let be32 = |v: u32| v.to_be_bytes().to_vec();
    let head = [
        be32(0x0001_0000),
        be32(0x0001_0000),
        be32(0),
        be32(0x5F0F_3CF5),
        be16(0),
        be16(1000),
        vec![0; 24],
        be16(0),
        be16(8),
        be16(2),
        be16(0),
        be16(0),
    ]
    .concat();
    let hhea = [
        be32(0x0001_0000),
        be16(800),
        be16(0xFF38),
        vec![0; 26],
        be16(1),
    ]
    .concat();
    let maxp = [be32(0x0000_5000), be16(1)].concat();
    let hmtx = [be16(500), be16(0)].concat();
    let encoded: Vec<u8> = family.encode_utf16().flat_map(u16::to_be_bytes).collect();
    let mut name = [be16(0), be16(2), be16(6 + 2 * 12)].concat();
    for id in [1, 6] {
        for v in [3, 1, 0x0409, id, encoded.len() as u16, 0] {
            name.extend(be16(v));
        }
    }
    name.extend(encoded);
    let tables: [(&[u8; 4], Vec<u8>); 5] = [
        (b"head", head),
        (b"hhea", hhea),
        (b"hmtx", hmtx),
        (b"maxp", maxp),
        (b"name", name),
    ];
    let mut font = [be32(0x0001_0000), be16(tables.len() as u16), vec![0; 6]].concat();
    let mut offset = 12 + 16 * tables.len() as u32;
    for (tag, data) in &tables {
        font.extend_from_slice(*tag);
        font.extend(be32(0));
        font.extend(be32(offset));
        font.extend(be32(data.len() as u32));
        offset += (data.len() as u32).div_ceil(4) * 4;
    }
    for (_, data) in &tables {
        font.extend_from_slice(data);
        font.resize(font.len().div_ceil(4) * 4, 0);
    }
    font
}

/// A font library of one font in `family`, as a request would bring it.
fn font_library(
    libraries: &rusticdoc_core::libraries::FontLibraries,
    family: &str,
) -> rusticdoc_core::libraries::SentFonts {
    let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    zip.start_file("brand.ttf", zip::write::SimpleFileOptions::default())
        .unwrap();
    std::io::Write::write_all(&mut zip, &minimal_font(family)).unwrap();
    let zip = Document::new("fonts.zip", zip.finish().unwrap().into_inner());
    let deadline = rusticdoc_core::pdfops::Deadline::new(Duration::from_secs(10));
    libraries.add("key", &zip, &deadline).unwrap()
}

async fn convert_with(
    lo: &LibreOffice,
    library: Option<&rusticdoc_core::libraries::SentFonts>,
) -> serde_json::Value {
    let options = ConvertOptions {
        font_library: library.cloned(),
        ..ConvertOptions::default()
    };
    let out = lo
        .convert_with(&docx(), Format::Pdf, &options, Duration::from_secs(10))
        .await
        .unwrap();
    request(&out)
}

/// The font directory a worker's fontconfig names, if it names one.
fn has_dir(req: &serde_json::Value, dir: &std::path::Path) -> bool {
    req["fontconfig"]
        .as_str()
        .is_some_and(|conf| conf.contains(&format!("<dir>{}</dir>", dir.display())))
}

#[tokio::test]
async fn a_font_library_gets_a_warm_worker_that_serves_no_other_job() {
    let dir = tempfile::tempdir().unwrap();
    let lo = pool(&dir, "ok", 2);
    let libraries = rusticdoc_core::libraries::FontLibraries::new(1024 * 1024);
    let (a, b) = (
        font_library(&libraries, "Brand A"),
        font_library(&libraries, "Brand B"),
    );
    let first = convert_with(&lo, Some(&a)).await;
    assert!(has_dir(&first, a.dir()), "{first}");
    // The next job with the same library takes the same worker, warm.
    let again = convert_with(&lo, Some(&a)).await;
    assert_eq!(again["pid"], first["pid"]);
    assert_eq!(lo.health().await["started"], 1);
    // A job without it never gets that worker, nor its fonts.
    let plain = convert_with(&lo, None).await;
    assert_ne!(plain["pid"], first["pid"]);
    assert!(plain["fontconfig"].is_null(), "{plain}");
    // Nor does a job with another library.
    let other = convert_with(&lo, Some(&b)).await;
    assert!(
        has_dir(&other, b.dir()) && !has_dir(&other, a.dir()),
        "{other}"
    );
    assert_ne!(other["pid"], first["pid"]);
    // The pool still runs no more workers than it has places: the one used
    // longest ago made way.
    let health = lo.health().await;
    assert_eq!(health["idle"], 2, "{health}");
    assert_eq!(health["started"], 3, "{health}");
    assert_eq!(health["restarts"], 1, "{health}");
}

#[tokio::test]
async fn workers_with_font_libraries_are_capped_and_reaped_when_idle() {
    let dir = tempfile::tempdir().unwrap();
    let lo = pool(&dir, "ok", 3)
        .with_font_library_workers(1)
        .with_font_library_idle(Duration::from_millis(300));
    let libraries = rusticdoc_core::libraries::FontLibraries::new(1024 * 1024);
    let (a, b) = (
        font_library(&libraries, "Brand A"),
        font_library(&libraries, "Brand B"),
    );
    let on_a = convert_with(&lo, Some(&a)).await["pid"].as_i64().unwrap() as i32;
    let on_b = convert_with(&lo, Some(&b)).await["pid"].as_i64().unwrap() as i32;
    // One is kept, so A's worker, used longest ago, made way for a plain one.
    assert!(wait_gone(on_a).await, "A's worker outlived the cap");
    assert!(process_exists(on_b));
    // B's worker waits its time, then a plain worker takes its place.
    assert!(wait_gone(on_b).await, "B's idle worker was never ended");
    settle(&lo, 3).await;
    let plain = convert_with(&lo, None).await;
    assert!(plain["fontconfig"].is_null());
    // Nothing holds the libraries any more, so their room can be taken back.
    drop((a, b));
    let reused = font_library(&libraries, "Brand C");
    assert!(reused.dir().is_dir());
}

#[tokio::test]
async fn fonts_and_a_font_library_cannot_come_together() {
    let dir = tempfile::tempdir().unwrap();
    let lo = pool(&dir, "ok", 1);
    let libraries = rusticdoc_core::libraries::FontLibraries::new(1024 * 1024);
    let options = ConvertOptions {
        font_library: Some(font_library(&libraries, "Brand A")),
        fonts: vec![("a.ttf".into(), minimal_font("Brand B"))],
        ..ConvertOptions::default()
    };
    let err = lo
        .convert_with(&docx(), Format::Pdf, &options, Duration::from_secs(10))
        .await
        .unwrap_err();
    assert!(err.is_client_error(), "{err}");
    assert!(err.to_string().contains("not both"), "{err}");
}
