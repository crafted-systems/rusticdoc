# rusticdoc-client

Rust client for [rusticdoc](https://rusticdoc.com), the document engine that fills Word, Excel, PowerPoint, HTML and PDF form templates from JSON, converts them and finishes the PDFs. It is generated from the service's OpenAPI description, so version {{version}} matches the API of rusticdoc {{version}}. It is asynchronous, on `reqwest` and `tokio`.

## Install

```sh
cargo add rusticdoc-client@{{version}}
cargo add serde_json
cargo add tokio --features macros,rt-multi-thread
```

TLS is the platform's by default. For rustls, turn the default features off and `rustls` on.

## Render a document

Start a service with a template store:

```sh
docker run --rm -p 9027:9027 -e RUSTICDOC_STORE=file:///data --tmpfs /data:uid=1001,gid=1001 ghcr.io/crafted-systems/rusticdoc:{{version}}
```

Store a template once, then render it with data as often as you like:

```rust
use std::path::PathBuf;

use rusticdoc_client::apis::configuration::{ApiKey, Configuration};
use rusticdoc_client::apis::{render_api, templates_api};
use rusticdoc_client::models::RenderJson;
use serde_json::json;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut cfg = Configuration::new();
    cfg.base_path = "http://localhost:9027".to_string();
    if let Ok(key) = std::env::var("RUSTICDOC_API_KEY") {
        cfg.api_key = Some(ApiKey { prefix: None, key });
    }

    let template =
        templates_api::upload_template(&cfg, PathBuf::from("invoice.docx"), None).await?;

    let mut body = RenderJson::new(template.id);
    body.data = Some(Some(json!({ "customer": { "name": "Ada" } })));
    body.steps = Some(Some(vec!["convert".to_string()]));
    let pdf = render_api::render(&cfg, body, None, None, None)
        .await?
        .bytes()
        .await?;

    std::fs::write("invoice.pdf", &pdf)?;
    Ok(())
}
```

A file the service returns arrives as a `reqwest::Response`, so read it with `bytes()` or stream it. A file you send is a path, and the service tells a file's type by its name, so write a result to a file named like `invoice.pdf` before you pass it to a PDF operation. `render` sends JSON, so it takes a stored template's id. An optional field of a request body is an `Option` of an `Option`: `Some(Some(value))` sends the value, `Some(None)` sends `null`, and `None` leaves the field out.

## The rest of the API

Each group of endpoints is a module of `rusticdoc_client::apis`: `templates_api`, `render_api`, `convert_api`, `pdf_api`, `pdf_forms_api`, `jobs_api`, `fonts_api`, `assets_api` and `service_api`. Every function is named after the operation in the [API reference](https://rusticdoc.com/docs/reference/api/). A response the service refuses returns `Error::ResponseError`, and its `content` holds the JSON that says why.

## Links

- [Documentation](https://rusticdoc.com/docs/)
- [Source and issues](https://github.com/crafted-systems/rusticdoc)
- [Changelog](https://rusticdoc.com/docs/project/changelog/)

Apache-2.0.
