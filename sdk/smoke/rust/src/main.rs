//! Five calls with the generated Rust client against a running service with a
//! store: version, template upload, render, metadata write and read. Run by
//! sdk/check.sh.
use std::{env, fs, path::PathBuf};

use rusticdoc_client::apis::configuration::Configuration;
use rusticdoc_client::apis::{pdf_api, render_api, service_api, templates_api};
use rusticdoc_client::models::RenderJson;

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = env::args().collect();
    let (base, template_path, data_path) = (&args[1], &args[2], &args[3]);
    let mut cfg = Configuration::new();
    cfg.base_path = base.clone();

    let version = service_api::version(&cfg).await?;
    let mut parts = version.version.split('.');
    assert!(
        parts.next() == Some("0") && parts.all(|p| p.parse::<u32>().is_ok()),
        "version {}",
        version.version
    );

    let template = templates_api::upload_template(&cfg, PathBuf::from(template_path), None).await?;
    assert_eq!(template.format, "docx");

    let mut body = RenderJson::new(template.id);
    body.data = Some(Some(serde_json::from_str(&fs::read_to_string(data_path)?)?));
    body.steps = Some(Some(vec!["convert".to_string()]));
    let pdf = render_api::render(&cfg, body, None, None, None)
        .await?
        .bytes()
        .await?;
    assert!(pdf.starts_with(b"%PDF-"), "not a PDF");

    // A file is sent from a path, and the service tells a PDF by its name.
    let dir = env::temp_dir().join(format!("rusticdoc-smoke-{}", std::process::id()));
    fs::create_dir_all(&dir)?;
    let invoice = dir.join("invoice.pdf");
    fs::write(&invoice, &pdf)?;
    let titled = pdf_api::metadata_write(&cfg, invoice, r#"{"Title":"Rust client"}"#, None)
        .await?
        .bytes()
        .await?;
    let titled_path = dir.join("titled.pdf");
    fs::write(&titled_path, &titled)?;
    let read = pdf_api::metadata_read(&cfg, vec![titled_path], None).await?;
    fs::remove_dir_all(&dir)?;
    assert_eq!(read["titled.pdf"]["Title"], "Rust client", "{read}");

    println!(
        "rust: ok against {}, {} byte PDF",
        version.version,
        pdf.len()
    );
    Ok(())
}
