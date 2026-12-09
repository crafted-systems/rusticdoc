//! Where answers go: JSON pretty to stdout, files to a file that did not
//! exist before (unless `--force`), or to stdout with `-o -`.
//!
//! A file name the service suggests in Content-Disposition is cut down to a
//! plain base name first, so an answer cannot write outside the current
//! directory or hide a file.

use std::io::Write;
use std::path::{Path, PathBuf};

use anyhow::{Context, bail};
use reqwest::Response;
use reqwest::header::{CONTENT_DISPOSITION, CONTENT_TYPE};

/// The name used when the service suggests none, or none that is safe.
const FALLBACK_NAME: &str = "document";

/// The longest file name written, in bytes.
const MAX_NAME_BYTES: usize = 200;

/// Where to put a file answer, as the command line said.
pub struct Output {
    /// `-o`: a path, or `-` for stdout. Unset: the name the service suggests.
    pub path: Option<PathBuf>,
    /// Replace a file that is already there.
    pub force: bool,
    /// No "wrote …" line.
    pub quiet: bool,
}

/// A file name the service suggested, made safe to create in the current
/// directory: the last path part only, no control characters or characters
/// file systems refuse, no leading dots, at most 200 bytes.
pub fn safe_file_name(suggested: &str) -> String {
    let last = suggested.rsplit(['/', '\\']).next().unwrap_or("");
    let kept: String = last
        .chars()
        .filter(|c| !c.is_control() && !matches!(c, ':' | '*' | '?' | '"' | '<' | '>' | '|'))
        .collect();
    let trimmed = kept.trim().trim_start_matches('.').trim();
    let mut name = String::new();
    for c in trimmed.chars() {
        if name.len() + c.len_utf8() > MAX_NAME_BYTES {
            break;
        }
        name.push(c);
    }
    let name = name.trim_end_matches([' ', '.']);
    if name.is_empty() || name.contains("..") {
        FALLBACK_NAME.to_string()
    } else {
        name.to_string()
    }
}

/// The file name in a Content-Disposition header: `filename*=UTF-8''…` when
/// there is one, else `filename="…"`. Not yet made safe.
pub fn disposition_name(header: &str) -> Option<String> {
    let mut plain = None;
    for param in header.split(';').skip(1) {
        let Some((key, value)) = param.split_once('=') else {
            continue;
        };
        let key = key.trim().to_ascii_lowercase();
        let value = value.trim();
        if key == "filename*" {
            let (charset, rest) = value.split_once('\'')?;
            let (_, encoded) = rest.split_once('\'')?;
            let bytes = percent_decode(encoded);
            if charset.eq_ignore_ascii_case("utf-8") {
                if let Ok(text) = String::from_utf8(bytes) {
                    return Some(text);
                }
            } else {
                return Some(bytes.iter().map(|&b| b as char).collect());
            }
        } else if key == "filename" {
            let unquoted = value
                .strip_prefix('"')
                .and_then(|v| v.strip_suffix('"'))
                .unwrap_or(value);
            plain = Some(unquoted.replace("\\\"", "\"").replace("\\\\", "\\"));
        }
    }
    plain
}

fn percent_decode(text: &str) -> Vec<u8> {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    let hex = |b: u8| (b as char).to_digit(16).map(|d| d as u8);
    while i < bytes.len() {
        if bytes[i] == b'%'
            && i + 2 < bytes.len()
            && let (Some(high), Some(low)) = (hex(bytes[i + 1]), hex(bytes[i + 2]))
        {
            out.push(high << 4 | low);
            i += 3;
            continue;
        }
        out.push(bytes[i]);
        i += 1;
    }
    out
}

/// Whether the answer is JSON, by its Content-Type.
pub fn is_json(response: &Response) -> bool {
    response
        .headers()
        .get(CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .map(|v| {
            let essence = v
                .split(';')
                .next()
                .unwrap_or("")
                .trim()
                .to_ascii_lowercase();
            essence == "application/json" || essence.ends_with("+json")
        })
        .unwrap_or(false)
}

/// Prints a JSON answer, pretty.
pub async fn print_json(response: Response) -> anyhow::Result<()> {
    let bytes = response.bytes().await.context("read the answer")?;
    match serde_json::from_slice::<serde_json::Value>(&bytes) {
        Ok(value) => println!("{}", serde_json::to_string_pretty(&value)?),
        Err(_) => {
            std::io::stdout().write_all(&bytes)?;
            println!();
        }
    }
    Ok(())
}

/// A JSON answer is printed; anything else is a file and is saved.
pub async fn deliver(response: Response, output: &Output) -> anyhow::Result<()> {
    if response.status() == reqwest::StatusCode::NO_CONTENT {
        return Ok(());
    }
    if is_json(&response) {
        return print_json(response).await;
    }
    save(response, output).await
}

/// Writes the answer's body to the file `-o` names, or the one the service
/// suggests, or stdout for `-o -`.
pub async fn save(mut response: Response, output: &Output) -> anyhow::Result<()> {
    let counted = response
        .headers()
        .get("x-rusticdoc-documents")
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.trim().parse::<u64>().ok());
    if output.path.as_deref() == Some(Path::new("-")) {
        let mut stdout = std::io::stdout().lock();
        while let Some(chunk) = response.chunk().await.context("read the answer")? {
            stdout.write_all(&chunk)?;
        }
        stdout.flush()?;
        return Ok(());
    }
    let path = match &output.path {
        Some(p) => p.clone(),
        None => PathBuf::from(safe_file_name(
            &response
                .headers()
                .get(CONTENT_DISPOSITION)
                .and_then(|v| v.to_str().ok())
                .and_then(disposition_name)
                .unwrap_or_default(),
        )),
    };
    let mut file = create(&path, output.force)?;
    let mut written = 0u64;
    let copied: anyhow::Result<()> = async {
        while let Some(chunk) = response.chunk().await.context("read the answer")? {
            file.write_all(&chunk)
                .with_context(|| format!("write {}", path.display()))?;
            written += chunk.len() as u64;
        }
        file.sync_all()
            .with_context(|| format!("write {}", path.display()))?;
        Ok(())
    }
    .await;
    if let Err(error) = copied {
        drop(file);
        let _ = std::fs::remove_file(&path);
        return Err(error);
    }
    if !output.quiet {
        let counted = match counted {
            Some(1) => ", 1 document counted".to_string(),
            Some(n) => format!(", {n} documents counted"),
            None => String::new(),
        };
        eprintln!("wrote {} ({written} bytes{counted})", path.display());
    }
    Ok(())
}

/// Opens a file to write. Without `force`, one that exists (a link included)
/// is never touched.
fn create(path: &Path, force: bool) -> anyhow::Result<std::fs::File> {
    let mut options = std::fs::OpenOptions::new();
    options.write(true);
    if force {
        options.create(true).truncate(true);
    } else {
        options.create_new(true);
    }
    match options.open(path) {
        Ok(file) => Ok(file),
        Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => bail!(
            "{} already exists; pass --force to replace it, or -o to write somewhere else",
            path.display()
        ),
        Err(e) => Err(e).with_context(|| format!("create {}", path.display())),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn suggested_names_are_made_safe() {
        assert_eq!(safe_file_name("invoice.pdf"), "invoice.pdf");
        assert_eq!(safe_file_name("../../evil.pdf"), "evil.pdf");
        assert_eq!(safe_file_name("..\\..\\evil.pdf"), "evil.pdf");
        assert_eq!(safe_file_name("/etc/passwd"), "passwd");
        assert_eq!(safe_file_name(".bashrc"), "bashrc");
        assert_eq!(safe_file_name("...hidden"), "hidden");
        assert_eq!(safe_file_name(".."), "document");
        assert_eq!(safe_file_name("."), "document");
        assert_eq!(safe_file_name(""), "document");
        assert_eq!(safe_file_name("dir/"), "document");
        assert_eq!(safe_file_name("a..b.pdf"), "document");
        assert_eq!(
            safe_file_name("in\u{0}vo\nice\u{1b}[31m.pdf"),
            "invoice[31m.pdf"
        );
        assert_eq!(safe_file_name("C:report?.pdf"), "Creport.pdf");
        assert_eq!(
            safe_file_name("Rechnung für März.pdf"),
            "Rechnung für März.pdf"
        );
        let long = safe_file_name(&format!("{}.pdf", "é".repeat(300)));
        assert!(long.len() <= MAX_NAME_BYTES);
        assert!(long.chars().all(|c| c == 'é'));
    }

    #[test]
    fn disposition_names_are_read() {
        assert_eq!(
            disposition_name(r#"attachment; filename="../../evil.pdf""#).as_deref(),
            Some("../../evil.pdf")
        );
        assert_eq!(
            disposition_name("attachment; filename=plain.pdf").as_deref(),
            Some("plain.pdf")
        );
        assert_eq!(
            disposition_name(r#"attachment; filename="M_rz.pdf"; filename*=UTF-8''M%C3%A4rz.pdf"#)
                .as_deref(),
            Some("März.pdf")
        );
        assert_eq!(disposition_name("attachment").as_deref(), None);
        assert_eq!(
            disposition_name("attachment; filename*=UTF-8''..%2F..%2Fx.pdf").as_deref(),
            Some("../../x.pdf")
        );
        assert_eq!(
            safe_file_name(
                &disposition_name("attachment; filename*=UTF-8''..%2F..%2Fx.pdf").unwrap()
            ),
            "x.pdf"
        );
    }

    #[test]
    fn existing_files_are_not_replaced_without_force() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("out.pdf");
        std::fs::write(&path, b"old").unwrap();
        let error = create(&path, false).unwrap_err().to_string();
        assert!(error.contains("already exists"), "{error}");
        assert_eq!(std::fs::read(&path).unwrap(), b"old");
        create(&path, true).unwrap();
        assert_eq!(std::fs::read(&path).unwrap(), b"");
    }

    #[cfg(unix)]
    #[test]
    fn a_link_is_not_followed_without_force() {
        let dir = tempfile::tempdir().unwrap();
        let target = dir.path().join("target");
        std::fs::write(&target, b"keep").unwrap();
        let link = dir.path().join("link.pdf");
        std::os::unix::fs::symlink(&target, &link).unwrap();
        assert!(create(&link, false).is_err());
        assert_eq!(std::fs::read(&target).unwrap(), b"keep");
    }
}
