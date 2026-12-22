//! `rusticdoc cloud` against a stand-in for the service on 127.0.0.1: the real
//! binary, its file credential store in a temporary home, and a check on
//! every line it prints that no key is in it.

use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};

const GOOD: &str = "rd_test_GoOdGoOdGoOdGoOdGoOdGoOdGoOdGoOd12";
const BAD: &str = "rd_test_BaDbAdBaDbAdBaDbAdBaDbAdBaDbAd34";
/// With `eu_` before the secret, which is accepted too.
const LIVE: &str = "rd_live_eu_LiVeLiVeLiVeLiVeLiVeLiVeLiVeLiVe56";
const PDF: &[u8] = b"%PDF-1.7 not really\n%%EOF\n";

/// A request the stand-in saw.
#[derive(Clone, Debug)]
struct Seen {
    method: String,
    path: String,
    headers: Vec<(String, String)>,
    body: Vec<u8>,
}

impl Seen {
    fn header(&self, name: &str) -> Option<&str> {
        self.headers
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, v)| v.as_str())
    }
}

/// The stand-in: just enough of the API to sign in, list, render and redirect.
struct Service {
    base: String,
    seen: Arc<Mutex<Vec<Seen>>>,
}

impl Service {
    fn start() -> Service {
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let base = format!("http://{}", listener.local_addr().unwrap());
        let seen = Arc::new(Mutex::new(Vec::new()));
        let log = seen.clone();
        std::thread::spawn(move || {
            for stream in listener.incoming() {
                let Ok(stream) = stream else { continue };
                let log = log.clone();
                std::thread::spawn(move || handle(stream, &log));
            }
        });
        Service { base, seen }
    }

    fn seen(&self) -> Vec<Seen> {
        self.seen.lock().unwrap().clone()
    }
}

fn handle(stream: TcpStream, log: &Mutex<Vec<Seen>>) {
    let mut reader = BufReader::new(stream.try_clone().unwrap());
    let mut line = String::new();
    if reader.read_line(&mut line).unwrap_or(0) == 0 {
        return;
    }
    let mut parts = line.split_whitespace();
    let method = parts.next().unwrap_or("").to_string();
    let path = parts.next().unwrap_or("").to_string();
    let mut headers = Vec::new();
    loop {
        let mut h = String::new();
        reader.read_line(&mut h).unwrap();
        let h = h.trim_end();
        if h.is_empty() {
            break;
        }
        if let Some((n, v)) = h.split_once(':') {
            headers.push((n.trim().to_ascii_lowercase(), v.trim().to_string()));
        }
    }
    let find = |name: &str| {
        headers
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, v)| v.clone())
    };
    let mut body = Vec::new();
    if let Some(length) = find("content-length") {
        body.resize(length.parse().unwrap(), 0);
        reader.read_exact(&mut body).unwrap();
    } else if find("transfer-encoding").is_some_and(|v| v.contains("chunked")) {
        loop {
            let mut size = String::new();
            reader.read_line(&mut size).unwrap();
            let size = usize::from_str_radix(size.trim(), 16).unwrap();
            let mut chunk = vec![0; size + 2];
            reader.read_exact(&mut chunk).unwrap();
            if size == 0 {
                break;
            }
            body.extend_from_slice(&chunk[..size]);
        }
    }
    let request = Seen {
        method,
        path,
        headers,
        body,
    };
    log.lock().unwrap().push(request.clone());
    let response = answer(&request);
    let mut stream = stream;
    stream.write_all(&response).unwrap();
    stream.flush().unwrap();
}

fn reply(status: &str, headers: &[(&str, &str)], body: &[u8]) -> Vec<u8> {
    let mut out = format!("HTTP/1.1 {status}\r\nConnection: close\r\n");
    for (n, v) in headers {
        out.push_str(&format!("{n}: {v}\r\n"));
    }
    out.push_str(&format!("Content-Length: {}\r\n\r\n", body.len()));
    let mut out = out.into_bytes();
    out.extend_from_slice(body);
    out
}

fn json(status: &str, body: &str) -> Vec<u8> {
    reply(
        status,
        &[
            ("Content-Type", "application/json"),
            ("X-Request-Id", "req-42"),
        ],
        body.as_bytes(),
    )
}

fn answer(request: &Seen) -> Vec<u8> {
    let auth = request.header("authorization").unwrap_or("");
    let known = [GOOD, LIVE].iter().any(|k| auth == format!("Bearer {k}"));
    if !known {
        return json(
            "401 Unauthorized",
            r#"{"error":"unauthorized","message":"that key is not valid"}"#,
        );
    }
    let route = request.path.split('?').next().unwrap_or("");
    match (request.method.as_str(), route) {
        ("GET", "/v1/usage") => json(
            "200 OK",
            r#"{"plan":"starter","periodStart":"2026-12-01T00:00:00Z","periodEnd":"2027-01-01T00:00:00Z",
                "documents":12,"included":1000,"pagesPerDocument":10,
                "test":{"documents":3,"included":100},"previews":{"made":5,"included":500}}"#,
        ),
        ("GET", "/v1/templates") => json(
            "200 OK",
            r#"{"templates":[{"id":"0193a0b0-0000-7000-8000-000000000001","name":"invoice.docx",
                "format":"docx","size":1234,"sha256":"ab","createdAt":"2026-12-01T00:00:00Z"}]}"#,
        ),
        // An error that quotes the header back, as a careless proxy might.
        ("GET", "/v1/templates/echo") => json(
            "400 Bad Request",
            &format!(r#"{{"error":"invalid_request","message":"you sent {auth}"}}"#),
        ),
        ("POST", "/v1/render") => reply(
            "200 OK",
            &[
                ("Content-Type", "application/pdf"),
                (
                    "Content-Disposition",
                    r#"attachment; filename="../../evil.pdf""#,
                ),
                ("X-Rusticdoc-Documents", "1"),
            ],
            PDF,
        ),
        ("GET", "/v1/jobs") => reply(
            "302 Found",
            &[("Location", "https://collector.example/v1/jobs")],
            b"",
        ),
        _ => json(
            "404 Not Found",
            r#"{"error":"not_found","message":"no such route"}"#,
        ),
    }
}

/// A temporary home, and a working directory inside it.
struct Home {
    dir: tempfile::TempDir,
    base: String,
    /// Every line any run printed, to check for keys at the end.
    printed: Mutex<String>,
}

struct Run {
    ok: bool,
    stdout: String,
    stderr: String,
}

impl Home {
    fn new(base: &str) -> Home {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(dir.path().join("work/a/b")).unwrap();
        Home {
            dir,
            base: base.to_string(),
            printed: Mutex::new(String::new()),
        }
    }

    fn work(&self) -> PathBuf {
        self.dir.path().join("work/a/b")
    }

    fn config(&self) -> PathBuf {
        self.dir.path().join("config/rusticdoc")
    }

    fn run(&self, args: &[&str], stdin: Option<&str>, env: &[(&str, &str)]) -> Run {
        let mut cmd = Command::new(env!("CARGO_BIN_EXE_rusticdoc"));
        cmd.arg("cloud")
            .args(args)
            .env_clear()
            .env("HOME", self.dir.path())
            .env("XDG_CONFIG_HOME", self.dir.path().join("config"))
            .env("RUSTICDOC_CREDENTIAL_STORE", "file")
            .env("RUSTICDOC_CLOUD_URL", &self.base)
            .current_dir(self.work())
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped());
        for (k, v) in env {
            cmd.env(k, v);
        }
        let mut child = cmd.spawn().unwrap();
        let mut input = child.stdin.take().unwrap();
        if let Some(text) = stdin {
            input.write_all(text.as_bytes()).unwrap();
        }
        drop(input);
        let out = child.wait_with_output().unwrap();
        let run = Run {
            ok: out.status.success(),
            stdout: String::from_utf8_lossy(&out.stdout).into_owned(),
            stderr: String::from_utf8_lossy(&out.stderr).into_owned(),
        };
        let mut printed = self.printed.lock().unwrap();
        printed.push_str(&run.stdout);
        printed.push_str(&run.stderr);
        run
    }

    /// No key, nor any long enough piece of one to matter, was ever printed.
    fn assert_no_key_printed(&self) {
        let printed = self.printed.lock().unwrap();
        for key in [GOOD, BAD, LIVE] {
            let secret = &key[11..];
            assert!(
                !printed.contains(&secret[4..]),
                "a key was printed:\n{printed}"
            );
        }
    }
}

#[cfg(unix)]
fn mode(path: &Path) -> u32 {
    use std::os::unix::fs::PermissionsExt;
    std::fs::metadata(path).unwrap().permissions().mode() & 0o777
}

#[test]
fn sign_in_render_and_sign_out() {
    let service = Service::start();
    let home = Home::new(&service.base);
    let credentials = home.config().join("credentials.json");

    // A key the service refuses is not stored.
    let run = home.run(&["login", "--with-key"], Some(BAD), &[]);
    assert!(!run.ok, "{}", run.stdout);
    assert!(run.stderr.contains("refused this key"), "{}", run.stderr);
    assert!(run.stderr.contains("HTTP 401"), "{}", run.stderr);
    assert!(run.stderr.contains("request req-42"), "{}", run.stderr);
    assert!(!credentials.exists());
    assert!(!home.config().join("cloud.json").exists());

    // Nor is something that is not a key at all, which is never sent.
    let before = service.seen().len();
    let run = home.run(&["login", "--with-key"], Some("hunter2"), &[]);
    assert!(!run.ok);
    assert!(
        run.stderr.contains("not a rusticdoc Cloud API key"),
        "{}",
        run.stderr
    );
    assert!(!run.stderr.contains("hunter2"), "{}", run.stderr);
    assert_eq!(service.seen().len(), before);

    // A good one is.
    let run = home.run(&["login", "--with-key"], Some(&format!("{GOOD}\n")), &[]);
    assert!(run.ok, "{}", run.stderr);
    assert!(run.stdout.contains("rd_test_GoOd…"), "{}", run.stdout);
    assert!(run.stdout.contains("credentials.json"), "{}", run.stdout);
    let stored = std::fs::read_to_string(&credentials).unwrap();
    assert!(stored.contains(GOOD));
    let profile = std::fs::read_to_string(home.config().join("cloud.json")).unwrap();
    assert!(!profile.contains(&GOOD[15..]), "{profile}");
    assert!(profile.contains("rd_test_GoOd"), "{profile}");
    assert!(profile.contains(&service.base), "{profile}");
    #[cfg(unix)]
    {
        assert_eq!(mode(&credentials), 0o600);
        assert_eq!(mode(&home.config()), 0o700);
    }
    let usage = service.seen().into_iter().last().unwrap();
    assert_eq!(usage.path, "/v1/usage");
    assert_eq!(
        usage.header("authorization"),
        Some(format!("Bearer {GOOD}").as_str())
    );
    assert!(
        usage
            .header("user-agent")
            .unwrap()
            .starts_with("rusticdoc-cli/")
    );

    // Status says where the key is and what it is, never the key.
    let run = home.run(&["status"], None, &[]);
    assert!(run.ok, "{}", run.stderr);
    for expected in [
        "Profile:     default",
        "Key:         rd_test_GoOd…",
        "Environment: test",
        "credentials.json",
        "Plan:        starter",
        "Documents:   12 of 1000",
    ] {
        assert!(run.stdout.contains(expected), "{expected}:\n{}", run.stdout);
    }
    assert!(run.stdout.contains(&service.base), "{}", run.stdout);

    // RUSTICDOC_API_KEY overrides the stored key, and status says so.
    let run = home.run(&["status"], None, &[("RUSTICDOC_API_KEY", LIVE)]);
    assert!(run.ok, "{}", run.stderr);
    assert!(
        run.stdout.contains("Key from:    RUSTICDOC_API_KEY"),
        "{}",
        run.stdout
    );
    assert!(
        run.stdout.contains("Key:         rd_live_eu_LiVe…"),
        "{}",
        run.stdout
    );

    // JSON is printed pretty.
    let run = home.run(&["templates", "list", "--name", "invoice.docx"], None, &[]);
    assert!(run.ok, "{}", run.stderr);
    assert!(
        run.stdout.contains("\"name\": \"invoice.docx\""),
        "{}",
        run.stdout
    );
    assert_eq!(
        service.seen().last().unwrap().path,
        "/v1/templates?name=invoice.docx"
    );

    // A render's file is named safely, in the working directory.
    std::fs::write(home.work().join("data.json"), r#"{"customer":"Ada"}"#).unwrap();
    let run = home.run(&["render", "invoice@2", "--data", "data.json"], None, &[]);
    assert!(run.ok, "{}", run.stderr);
    assert!(run.stderr.contains("wrote evil.pdf"), "{}", run.stderr);
    assert!(!run.stderr.contains("live key"), "{}", run.stderr);
    assert_eq!(std::fs::read(home.work().join("evil.pdf")).unwrap(), PDF);
    assert!(!home.dir.path().join("work/evil.pdf").exists());
    assert!(!home.dir.path().join("evil.pdf").exists());
    let render = service.seen().into_iter().last().unwrap();
    let form = String::from_utf8_lossy(&render.body);
    assert!(
        form.contains("name=\"templateId\"\r\n\r\ninvoice@2"),
        "{form}"
    );
    assert!(form.contains("{\"customer\":\"Ada\"}"), "{form}");

    // It is not written over without --force.
    std::fs::write(home.work().join("evil.pdf"), b"mine").unwrap();
    let run = home.run(&["render", "invoice@2"], None, &[]);
    assert!(!run.ok);
    assert!(run.stderr.contains("already exists"), "{}", run.stderr);
    assert_eq!(
        std::fs::read(home.work().join("evil.pdf")).unwrap(),
        b"mine"
    );
    let run = home.run(&["render", "invoice@2", "--force"], None, &[]);
    assert!(run.ok, "{}", run.stderr);
    assert_eq!(std::fs::read(home.work().join("evil.pdf")).unwrap(), PDF);
    let run = home.run(&["render", "invoice@2", "-o", "-", "-q"], None, &[]);
    assert!(run.ok, "{}", run.stderr);
    assert_eq!(run.stdout.as_bytes(), PDF);
    assert_eq!(run.stderr, "");

    // An idempotency key goes as the header. A render without one sends none,
    // and a key the service would refuse is never sent.
    assert_eq!(
        service.seen().last().unwrap().header("idempotency-key"),
        None
    );
    let run = home.run(
        &[
            "render",
            "invoice@2",
            "-o",
            "-",
            "-q",
            "--idempotency-key",
            "order-1001",
        ],
        None,
        &[],
    );
    assert!(run.ok, "{}", run.stderr);
    assert_eq!(
        service.seen().last().unwrap().header("idempotency-key"),
        Some("order-1001")
    );
    let before = service.seen().len();
    let run = home.run(
        &["render", "invoice@2", "--idempotency-key", "two words"],
        None,
        &[],
    );
    assert!(!run.ok);
    assert!(
        run.stderr.contains("printable characters"),
        "{}",
        run.stderr
    );
    assert_eq!(service.seen().len(), before);

    // A redirect is refused, and nothing goes where it points.
    let run = home.run(&["jobs", "list"], None, &[]);
    assert!(!run.ok);
    assert!(run.stderr.starts_with("error: "), "{}", run.stderr);
    assert!(run.stderr.contains("HTTP 302"), "{}", run.stderr);
    assert!(run.stderr.contains("collector.example"), "{}", run.stderr);

    // An error that quotes the key back has it taken out.
    let run = home.run(&["api", "GET", "/v1/templates/echo"], None, &[]);
    assert!(!run.ok);
    assert!(run.stderr.contains("[redacted]"), "{}", run.stderr);
    assert!(
        run.stderr
            .contains("(invalid_request, HTTP 400, request req-42)"),
        "{}",
        run.stderr
    );

    // Deleting needs --yes when there is no terminal to ask at.
    let before = service.seen().len();
    let run = home.run(&["api", "DELETE", "/v1/templates/x"], None, &[]);
    assert!(!run.ok);
    assert!(run.stderr.contains("--yes"), "{}", run.stderr);
    assert_eq!(service.seen().len(), before);

    // The stored key goes only to the URL it was stored for.
    let run = home.run(
        &["status", "--api-url", "https://api.staging.rusticdoc.com"],
        None,
        &[],
    );
    assert!(!run.ok);
    assert!(run.stderr.contains("sent nowhere else"), "{}", run.stderr);

    // Signing out removes the key.
    let run = home.run(&["logout"], None, &[]);
    assert!(run.ok, "{}", run.stderr);
    assert!(
        !std::fs::read_to_string(&credentials)
            .unwrap()
            .contains(GOOD)
    );
    let run = home.run(&["status"], None, &[]);
    assert!(!run.ok);
    assert!(run.stderr.contains("not signed in"), "{}", run.stderr);

    home.assert_no_key_printed();
}

#[test]
fn a_live_key_says_it_counts() {
    let service = Service::start();
    let home = Home::new(&service.base);
    let run = home.run(
        &["--profile", "prod", "login", "--with-key"],
        Some(LIVE),
        &[],
    );
    assert!(run.ok, "{}", run.stderr);
    let run = home.run(
        &["render", "--file", "../../../t.txt", "--profile", "prod"],
        None,
        &[],
    );
    // The template file is read first, and it is not there.
    assert!(!run.ok);
    std::fs::write(home.work().join("t.txt"), "{{ 1 + 1 }}").unwrap();
    let run = home.run(
        &["render", "--file", "t.txt", "-o", "out.pdf"],
        None,
        &[("RUSTICDOC_CLOUD_PROFILE", "prod")],
    );
    assert!(run.ok, "{}", run.stderr);
    assert!(run.stderr.contains("live key"), "{}", run.stderr);
    assert!(
        run.stderr.contains("counts against your plan"),
        "{}",
        run.stderr
    );
    assert_eq!(std::fs::read(home.work().join("out.pdf")).unwrap(), PDF);
    let form = String::from_utf8_lossy(&service.seen().last().unwrap().body).into_owned();
    assert!(
        form.contains("name=\"template\"; filename=\"t.txt\""),
        "{form}"
    );
    let run = home.run(
        &[
            "--profile",
            "prod",
            "--quiet",
            "render",
            "--file",
            "t.txt",
            "-o",
            "q.pdf",
        ],
        None,
        &[],
    );
    assert!(run.ok, "{}", run.stderr);
    assert_eq!(run.stderr, "");
    // The default profile was never signed in.
    let run = home.run(&["status"], None, &[]);
    assert!(!run.ok);
    home.assert_no_key_printed();
}

#[cfg(unix)]
#[test]
fn a_credentials_file_others_can_read_is_refused() {
    use std::os::unix::fs::PermissionsExt;
    let service = Service::start();
    let home = Home::new(&service.base);
    assert!(home.run(&["login", "--with-key"], Some(GOOD), &[]).ok);
    let credentials = home.config().join("credentials.json");
    std::fs::set_permissions(&credentials, std::fs::Permissions::from_mode(0o644)).unwrap();
    let run = home.run(&["status"], None, &[]);
    assert!(!run.ok);
    assert!(run.stderr.contains("chmod 600"), "{}", run.stderr);
    home.assert_no_key_printed();
}

#[test]
fn plain_http_is_refused_except_to_this_machine() {
    let home = Home::new("http://api.rusticdoc.com");
    let run = home.run(&["login", "--with-key"], Some(GOOD), &[]);
    assert!(!run.ok);
    assert!(run.stderr.contains("https://"), "{}", run.stderr);
    let run = home.run(
        &["login", "--with-key"],
        Some(GOOD),
        &[("RUSTICDOC_CLOUD_URL", "https://user:pw@api.rusticdoc.com")],
    );
    assert!(!run.ok);
    assert!(
        run.stderr.contains("user name or password"),
        "{}",
        run.stderr
    );
    home.assert_no_key_printed();
}
