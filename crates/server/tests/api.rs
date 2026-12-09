//! End-to-end tests over the router, with no LibreOffice or qpdf present:
//! text templates render, errors are JSON, auth gates the API, and a webhook
//! delivery arrives signed at a local receiver.

use std::sync::Arc;
use std::time::Duration;

use axum::Router;
use axum::body::Body;
use axum::http::{Request, StatusCode, header};
use axum::routing::post;
use http_body_util::BodyExt;
use rusticdoc_core::Config;
use rusticdoc_server::{AppState, app, webhook};
use tower::ServiceExt;

const BOUNDARY: &str = "rusticdoc-test-boundary";

fn config() -> Config {
    Config {
        libreoffice_bin: None,
        qpdf_bin: None,
        log_format: "pretty".into(),
        ..Config::default()
    }
}

/// Builds a multipart body from (name, filename, content) parts.
fn multipart(parts: &[(&str, Option<&str>, &str)]) -> Body {
    let mut body = String::new();
    for (name, filename, content) in parts {
        body.push_str(&format!("--{BOUNDARY}\r\n"));
        match filename {
            Some(f) => body.push_str(&format!(
                "Content-Disposition: form-data; name=\"{name}\"; filename=\"{f}\"\r\nContent-Type: application/octet-stream\r\n\r\n"
            )),
            None => body.push_str(&format!("Content-Disposition: form-data; name=\"{name}\"\r\n\r\n")),
        }
        body.push_str(content);
        body.push_str("\r\n");
    }
    body.push_str(&format!("--{BOUNDARY}--\r\n"));
    Body::from(body)
}

fn post_form(path: &str, parts: &[(&str, Option<&str>, &str)]) -> Request<Body> {
    Request::post(path)
        .header(
            header::CONTENT_TYPE,
            format!("multipart/form-data; boundary={BOUNDARY}"),
        )
        .body(multipart(parts))
        .unwrap()
}

async fn text(res: axum::response::Response) -> String {
    String::from_utf8(res.into_body().collect().await.unwrap().to_bytes().to_vec()).unwrap()
}

#[tokio::test]
async fn health_version_metrics_and_openapi_are_open() {
    let router = app(AppState::new(config()));

    let res = router
        .clone()
        .oneshot(Request::get("/health").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    assert!(
        res.headers().get("x-request-id").is_some(),
        "request id missing"
    );
    assert_eq!(
        res.headers().get("x-rusticdoc-version").unwrap(),
        rusticdoc_core::VERSION
    );
    let body: serde_json::Value = serde_json::from_str(&text(res).await).unwrap();
    assert_eq!(body["status"], "up");
    assert_eq!(body["engines"]["libreoffice"], false);

    let res = router
        .clone()
        .oneshot(Request::get("/v1/version").body(Body::empty()).unwrap())
        .await
        .unwrap();
    let body: serde_json::Value = serde_json::from_str(&text(res).await).unwrap();
    assert_eq!(body["version"], rusticdoc_core::VERSION);

    let res = router
        .clone()
        .oneshot(Request::get("/openapi.json").body(Body::empty()).unwrap())
        .await
        .unwrap();
    let spec: serde_json::Value = serde_json::from_str(&text(res).await).unwrap();
    assert!(spec["paths"]["/v1/render"]["post"].is_object());
    assert!(spec["paths"]["/v1/convert"]["post"].is_object());
    assert!(spec["components"]["securitySchemes"]["api_key"].is_object());

    let res = router
        .clone()
        .oneshot(Request::get("/docs").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::NOT_FOUND, "docs are opt-in");

    let res = router
        .oneshot(Request::get("/metrics").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let body = text(res).await;
    assert!(body.contains("rusticdoc_requests"));
    assert!(
        body.contains("rusticdoc_template_cache_hits_total"),
        "{body}"
    );
    assert!(
        body.contains("rusticdoc_template_cache_misses_total"),
        "{body}"
    );
}

#[tokio::test]
async fn data_sent_as_a_file_fills_the_template_in_any_order() {
    let template = (
        "template",
        Some("letter.txt"),
        "Dear {{ customer.name }} of {{ ctx.company }}",
    );
    let data = (
        "data",
        Some("invoice.json"),
        r#"{"customer":{"name":"Ada"}}"#,
    );
    let ctx = ("ctx", Some("company.json"), r#"{"company":"Crafted"}"#);
    for parts in [
        [template, data, ctx],
        [data, ctx, template],
        [ctx, template, data],
    ] {
        let res = app(AppState::new(config()))
            .oneshot(post_form("/v1/render", &parts))
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        assert_eq!(text(res).await, "Dear Ada of Crafted");
    }
}

#[tokio::test]
async fn data_sent_as_a_file_reaches_batch_and_validate() {
    let res = app(AppState::new(config()))
        .oneshot(post_form(
            "/v1/render/batch",
            &[
                (
                    "data",
                    Some("people.json"),
                    r#"{"people":[{"name":"Ada"},{"name":"Bob"}]}"#,
                ),
                ("template", Some("letter.txt"), "Dear {{ item.name }}"),
                ("splitBy", None, "people"),
            ],
        ))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    assert_eq!(
        res.headers().get(header::CONTENT_TYPE).unwrap(),
        "application/zip"
    );

    let res = app(AppState::new(config()))
        .oneshot(post_form(
            "/v1/templates/validate",
            &[
                ("data", Some("sample.json"), r#"{"name":"Ada"}"#),
                ("template", Some("letter.txt"), "Dear {{ name }}"),
            ],
        ))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let body = text(res).await;
    assert!(body.contains("\"ok\":true"), "{body}");
    assert!(
        body.contains("\"format\":\"txt\""),
        "the template, not the data: {body}"
    );
}

#[tokio::test]
async fn data_that_cannot_be_read_is_refused_and_not_ignored() {
    let template = ("template", Some("letter.txt"), "Hello");
    for (parts, expected) in [
        (
            [("data", Some("notes.txt"), "not json"), template],
            "notes.txt",
        ),
        (
            [("data", Some("a.json"), "{}"), ("data", None, "{}")],
            "more than once",
        ),
    ] {
        let res = app(AppState::new(config()))
            .oneshot(post_form("/v1/render", &parts))
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::BAD_REQUEST);
        let body = text(res).await;
        assert!(body.contains(expected), "{body}");
    }
}

#[tokio::test]
async fn html_templates_escape_values_over_the_api() {
    let res = app(AppState::new(config()))
        .oneshot(post_form(
            "/v1/render",
            &[
                ("template", Some("page.html"), "<p>{{ name }}</p>"),
                ("data", None, r#"{"name":"<script>alert(1)</script>"}"#),
            ],
        ))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let body = text(res).await;
    assert!(!body.contains("<script>"), "{body}");
    assert!(body.contains("&lt;script&gt;"), "{body}");
}

#[tokio::test]
async fn renders_a_text_template_with_data_and_ctx() {
    let router = app(AppState::new(config()));
    let res = router
        .oneshot(post_form(
            "/v1/render",
            &[
                ("template", Some("letter.txt"), "Dear {{ customer.name }}, from {{ ctx.company }}: {{ total | currency('KES') }}"),
                ("data", None, r#"{"customer":{"name":"Ada"},"total":1500}"#),
                ("ctx", None, r#"{"company":"Crafted"}"#),
                ("outputFilename", None, "greeting"),
            ],
        ))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    assert_eq!(
        res.headers().get(header::CONTENT_TYPE).unwrap(),
        "text/plain; charset=utf-8"
    );
    assert_eq!(
        res.headers().get(header::CONTENT_DISPOSITION).unwrap(),
        "attachment; filename=\"greeting.txt\""
    );
    assert!(
        res.headers()
            .get("server-timing")
            .unwrap()
            .to_str()
            .unwrap()
            .starts_with("template;dur=")
    );
    assert_eq!(text(res).await, "Dear Ada, from Crafted: KES 1,500.00");
}

#[tokio::test]
async fn errors_are_json_with_a_kind() {
    let router = app(AppState::new(config()));

    let res = router
        .clone()
        .oneshot(post_form(
            "/v1/render",
            &[
                ("template", Some("a.txt"), "x"),
                ("steps", None, "teleport"),
            ],
        ))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::BAD_REQUEST);
    let body: serde_json::Value = serde_json::from_str(&text(res).await).unwrap();
    assert_eq!(body["error"], "invalid_request");
    assert!(body["message"].as_str().unwrap().contains("teleport"));

    let res = router
        .clone()
        .oneshot(post_form(
            "/v1/render",
            &[("template", Some("a.txt"), "{{ missing }}")],
        ))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::UNPROCESSABLE_ENTITY);

    let res = router
        .clone()
        .oneshot(post_form(
            "/v1/render",
            &[
                ("template", Some("a.docx"), "PK"),
                ("data", None, r#"{"a":1}"#),
            ],
        ))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::UNPROCESSABLE_ENTITY); // not a real DOCX: a template error

    // A convert with no LibreOffice configured is a 503, not a crash.
    let res = router
        .oneshot(post_form("/v1/convert", &[("files", Some("a.docx"), "PK")]))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::SERVICE_UNAVAILABLE);
    let body: serde_json::Value = serde_json::from_str(&text(res).await).unwrap();
    assert_eq!(body["error"], "engine_unavailable");
}

#[tokio::test]
async fn an_office_template_with_no_data_is_rendered_not_returned() {
    let router = app(AppState::new(config()));
    let tagged = docx_in("Arial");

    // Tags and no data, or `{}`: the missing value is named.
    for extra in [vec![], vec![("data", None, b"{}".to_vec())]] {
        let mut parts: Parts<'_> = vec![("template", Some("letter.docx"), tagged.clone())];
        parts.extend(extra);
        let res = router
            .clone()
            .oneshot(post_binary("/v1/render", &parts))
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::UNPROCESSABLE_ENTITY);
        let body: serde_json::Value = serde_json::from_slice(&bytes_of(res).await).unwrap();
        assert_eq!(body["error"], "template_error", "{body}");
        assert!(body["message"].as_str().unwrap().contains("name"), "{body}");
    }

    // With `undefinedAsEmpty` the value prints as nothing.
    let res = router
        .clone()
        .oneshot(post_binary(
            "/v1/render",
            &[
                ("template", Some("letter.docx"), tagged.clone()),
                ("undefinedAsEmpty", None, b"true".to_vec()),
            ],
        ))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let out = bytes_of(res).await;
    assert_ne!(out, tagged, "rendered, not returned");

    // A DOCX with no tags is a plain document: it comes back as it was.
    let plain = zip_of(&[
        ("[Content_Types].xml", br#"<?xml version="1.0" encoding="UTF-8"?><Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/><Override PartName="/word/document.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"/></Types>"#),
        ("_rels/.rels", br#"<?xml version="1.0" encoding="UTF-8"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="word/document.xml"/></Relationships>"#),
        ("word/document.xml", br#"<?xml version="1.0" encoding="UTF-8"?><w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"><w:body><w:p><w:r><w:t>Hello</w:t></w:r></w:p></w:body></w:document>"#),
    ]);
    let res = router
        .clone()
        .oneshot(post_binary(
            "/v1/render",
            &[("template", Some("plain.docx"), plain.clone())],
        ))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    assert_eq!(bytes_of(res).await, plain);
}

#[tokio::test]
async fn validate_reports_without_rendering_a_file() {
    let router = app(AppState::new(config()));
    let res = router
        .oneshot(post_form(
            "/v1/templates/validate",
            &[
                ("template", Some("a.md"), "# {{ title }} {{ nope }}"),
                ("data", None, r#"{"title":"T"}"#),
            ],
        ))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let body: serde_json::Value = serde_json::from_str(&text(res).await).unwrap();
    assert_eq!(body["ok"], false);
    assert_eq!(body["format"], "md");
    assert_eq!(body["template_hash"].as_str().unwrap().len(), 64);
    assert!(body["error"].as_str().unwrap().contains("nope"));
}

#[tokio::test]
async fn a_files_variables_need_no_store() {
    let router = app(AppState::new(config()));
    let template = "Dear {{ customer.name }},\n{% for line in lines %}{{ line.sku }}\n{% endfor %}";
    let res = router
        .clone()
        .oneshot(post_form(
            "/v1/templates/variables",
            &[("template", Some("order.txt"), template)],
        ))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let body: serde_json::Value = serde_json::from_str(&text(res).await).unwrap();
    assert_eq!(body["format"], "txt");
    assert!(body.get("templateId").is_none());
    assert_eq!(
        body["example"],
        serde_json::json!({"customer": {"name": ""}, "lines": [{"sku": ""}]})
    );
    assert_eq!(body["partials"], serde_json::json!([]));
    assert_eq!(body["partialsByVariable"], false);

    // The partials its tags name, for a caller that finds them itself.
    let res = router
        .clone()
        .oneshot(post_form(
            "/v1/templates/variables",
            &[(
                "template",
                Some("page.txt"),
                "{% import 'money' as m %}{# {% include 'old' %} #}{% include 'notes.txt' ignore missing %}{% include page %}",
            )],
        ))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let body: serde_json::Value = serde_json::from_str(&text(res).await).unwrap();
    assert_eq!(
        body["partials"],
        serde_json::json!([
            {"name": "money", "optional": false},
            {"name": "notes.txt", "optional": true}
        ])
    );
    assert_eq!(body["partialsByVariable"], true);

    let res = router
        .clone()
        .oneshot(post_form(
            "/v1/templates/variables",
            &[("data", None, "{}")],
        ))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::BAD_REQUEST);
    assert!(text(res).await.contains("'template' file"));

    let res = router
        .oneshot(post_form(
            "/v1/templates/variables",
            &[("template", Some("bad.txt"), "{% for x in %}")],
        ))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::UNPROCESSABLE_ENTITY);
}

#[tokio::test]
async fn a_file_previews_with_no_store() {
    let c = config();
    if c.pdftoppm_bin.is_none() {
        eprintln!("skipped: no pdftoppm here");
        return;
    }
    let router = app(AppState::new(c));
    let res = router
        .clone()
        .oneshot(post_form(
            "/v1/templates/preview",
            &[
                ("template", Some("page.html"), "<h1>Hello {{ name }}</h1>"),
                ("data", None, r#"{"name":"Ada"}"#),
                ("width", None, "200"),
            ],
        ))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    assert_eq!(res.headers()[header::CONTENT_TYPE], "image/png");
    assert_eq!(res.headers()["x-page-count"], "1");
    let png = res.into_body().collect().await.unwrap().to_bytes();
    assert_eq!(&png[..8], b"\x89PNG\r\n\x1a\n");
    assert_eq!(u32::from_be_bytes(png[16..20].try_into().unwrap()), 200);

    // Missing data is the template's error, as on a render.
    let res = router
        .clone()
        .oneshot(post_form(
            "/v1/templates/preview",
            &[("template", Some("page.html"), "<h1>Hello {{ name }}</h1>")],
        ))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::UNPROCESSABLE_ENTITY);

    let res = router
        .oneshot(post_form(
            "/v1/templates/preview",
            &[("data", None, r#"{"name":"Ada"}"#)],
        ))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn the_api_key_gates_the_api_but_not_health() {
    let mut c = config();
    c.api_key = Some("k1".into());
    let router = app(AppState::new(c));

    let res = router
        .clone()
        .oneshot(Request::get("/health").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);

    let res = router
        .clone()
        .oneshot(post_form("/v1/render", &[("template", Some("a.txt"), "x")]))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::UNAUTHORIZED);

    let mut req = post_form("/v1/render", &[("template", Some("a.txt"), "x")]);
    req.headers_mut().insert("x-api-key", "k2".parse().unwrap());
    let res = router.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::UNAUTHORIZED);

    let mut req = post_form("/v1/render", &[("template", Some("a.txt"), "x")]);
    req.headers_mut().insert("x-api-key", "k1".parse().unwrap());
    let res = router.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);

    let mut req = post_form("/v1/render", &[("template", Some("a.txt"), "x")]);
    req.headers_mut()
        .insert(header::AUTHORIZATION, "Bearer k1".parse().unwrap());
    let res = router.oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);
}

#[tokio::test]
async fn webhook_delivers_the_result_signed() {
    // A receiver that forwards what it gets.
    let (tx, mut rx) = tokio::sync::mpsc::channel::<(axum::http::HeaderMap, bytes::Bytes)>(4);
    let receiver = Router::new().route(
        "/done",
        post(move |headers: axum::http::HeaderMap, body: bytes::Bytes| {
            let tx = tx.clone();
            async move {
                tx.send((headers, body)).await.unwrap();
                StatusCode::OK
            }
        }),
    );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, receiver).await.unwrap() });

    let mut c = config();
    c.webhook_allow_private = true;
    c.webhook_secret = Some("s3cret".into());
    let state = AppState::new(c);
    let router = app(state);

    let mut req = post_form(
        "/v1/render",
        &[
            ("template", Some("a.txt"), "Hi {{ name }}"),
            ("data", None, r#"{"name":"Ada"}"#),
        ],
    );
    req.headers_mut().insert(
        "x-rusticdoc-webhook-url",
        format!("http://{addr}/done").parse().unwrap(),
    );
    req.headers_mut().insert(
        "x-rusticdoc-webhook-extra-headers",
        r#"{"X-Tenant":"t1"}"#.parse().unwrap(),
    );
    let res = router.oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::NO_CONTENT);
    let request_id = res
        .headers()
        .get("x-request-id")
        .unwrap()
        .to_str()
        .unwrap()
        .to_string();

    let (headers, body) = tokio::time::timeout(Duration::from_secs(5), rx.recv())
        .await
        .expect("delivery in time")
        .unwrap();
    assert_eq!(&body[..], b"Hi Ada");
    assert_eq!(
        headers.get("x-rusticdoc-event").unwrap(),
        "render.completed"
    );
    assert_eq!(
        headers.get("x-request-id").unwrap().to_str().unwrap(),
        request_id
    );
    assert_eq!(headers.get("x-tenant").unwrap(), "t1");
    assert_eq!(
        headers.get("content-disposition").unwrap(),
        "attachment; filename=\"a.txt\""
    );
    assert_eq!(
        headers.get(webhook::SIGNATURE).unwrap().to_str().unwrap(),
        webhook::sign(
            b"s3cret",
            headers
                .get(webhook::TIMESTAMP)
                .unwrap()
                .to_str()
                .unwrap()
                .parse()
                .unwrap(),
            "render.completed",
            headers.get("x-request-id").unwrap().to_str().unwrap(),
            &body
        )
    );
}

#[tokio::test]
async fn webhook_failures_go_to_the_error_url_as_json() {
    let (tx, mut rx) = tokio::sync::mpsc::channel::<(String, bytes::Bytes)>(4);
    let receiver = Router::new()
        .route(
            "/ok",
            post({
                let tx = tx.clone();
                move |b: bytes::Bytes| {
                    let tx = tx.clone();
                    async move {
                        tx.send(("ok".into(), b)).await.unwrap();
                        StatusCode::OK
                    }
                }
            }),
        )
        .route(
            "/err",
            post(move |b: bytes::Bytes| {
                let tx = tx.clone();
                async move {
                    tx.send(("err".into(), b)).await.unwrap();
                    StatusCode::OK
                }
            }),
        );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, receiver).await.unwrap() });

    let mut c = config();
    c.webhook_allow_private = true;
    let router = app(AppState::new(c));
    let mut req = post_form("/v1/render", &[("template", Some("a.txt"), "{{ nope }}")]);
    req.headers_mut().insert(
        "x-rusticdoc-webhook-url",
        format!("http://{addr}/ok").parse().unwrap(),
    );
    req.headers_mut().insert(
        "x-rusticdoc-webhook-error-url",
        format!("http://{addr}/err").parse().unwrap(),
    );
    assert_eq!(
        router.oneshot(req).await.unwrap().status(),
        StatusCode::NO_CONTENT
    );

    let (route, body) = tokio::time::timeout(Duration::from_secs(5), rx.recv())
        .await
        .unwrap()
        .unwrap();
    assert_eq!(route, "err");
    let json: serde_json::Value = serde_json::from_slice(&body).unwrap();
    assert_eq!(json["error"], "template_error");
    assert_eq!(json["status"], 422);
}

#[tokio::test]
async fn webhooks_to_private_addresses_are_refused_by_default() {
    let router = app(AppState::new(config()));
    let mut req = post_form("/v1/render", &[("template", Some("a.txt"), "x")]);
    req.headers_mut().insert(
        "x-rusticdoc-webhook-url",
        "http://127.0.0.1:1/x".parse().unwrap(),
    );
    let res = router.oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::BAD_REQUEST);
    assert!(text(res).await.contains("private address"));
}

#[tokio::test]
async fn convert_and_pdf_routes_do_not_template_their_input() {
    let router = app(AppState::new(config()));
    // A text file with braces is a document to convert, not a template:
    // the failure is the missing engine, not a template error.
    let res = router
        .clone()
        .oneshot(post_form(
            "/v1/convert",
            &[("files", Some("notes.txt"), "literal {{ braces }}")],
        ))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::SERVICE_UNAVAILABLE);
    // A text file sent to merge is refused as not a PDF, before any engine.
    let res = router
        .oneshot(post_form(
            "/v1/pdf/merge",
            &[
                ("files", Some("a.txt"), "{{ x }}"),
                ("files", Some("b.pdf"), "%PDF-1.4"),
            ],
        ))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn batch_renders_one_file_per_element_into_a_zip() {
    let router = app(AppState::new(config()));
    let res = router
        .clone()
        .oneshot(post_form(
            "/v1/render/batch",
            &[
                ("template", Some("slip.txt"), "{{ item.name }} owes {{ item.due }} ({{ batch.index }}/{{ batch.count }}); first in list: {{ order.lines[0].name }}"),
                ("data", None, r#"{"order":{"lines":[{"name":"Ada","due":5},{"name":"Bob","due":7},{"name":"Cy","due":9}]}}"#),
                ("splitBy", None, "order.lines"),
                ("batchName", None, "slip-{{ item.name | lower }}"),
                ("outputFilename", None, "slips"),
            ],
        ))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    assert_eq!(
        res.headers().get(header::CONTENT_DISPOSITION).unwrap(),
        "attachment; filename=\"slips.zip\""
    );
    let bytes = res.into_body().collect().await.unwrap().to_bytes();
    let mut archive = zip::ZipArchive::new(std::io::Cursor::new(bytes.to_vec())).unwrap();
    assert_eq!(archive.len(), 3);
    let names: Vec<String> = (0..3)
        .map(|i| archive.by_index(i).unwrap().name().unwrap().to_string())
        .collect();
    assert_eq!(names, ["slip-ada.txt", "slip-bob.txt", "slip-cy.txt"]);
    let mut second = String::new();
    std::io::Read::read_to_string(&mut archive.by_name("slip-bob.txt").unwrap(), &mut second)
        .unwrap();
    assert_eq!(second, "Bob owes 7 (2/3); first in list: Bob");

    let res = router
        .oneshot(post_form(
            "/v1/render/batch",
            &[
                ("template", Some("a.txt"), "x"),
                ("data", None, r#"{"n": 1}"#),
                ("splitBy", None, "n"),
            ],
        ))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn root_path_prefixes_every_route() {
    let mut c = config();
    c.root_path = "/docs/".into();
    let router = app(AppState::new(c));
    let res = router
        .clone()
        .oneshot(Request::get("/docs/health").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let res = router
        .oneshot(Request::get("/health").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn a_request_id_is_kept_cleaned_and_echoed() {
    let router = app(AppState::new(config()));
    let mut req = post_form("/v1/render", &[("template", Some("letter.txt"), "Hi")]);
    req.headers_mut()
        .insert("x-request-id", "order-2041".parse().unwrap());
    let res = router.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    assert_eq!(res.headers().get("x-request-id").unwrap(), "order-2041");

    // Nothing printable left: the service makes its own.
    let mut req = post_form("/v1/render", &[("template", Some("letter.txt"), "Hi")]);
    req.headers_mut()
        .insert("x-request-id", "   ".parse().unwrap());
    let res = router.clone().oneshot(req).await.unwrap();
    let id = res.headers().get("x-request-id").unwrap().to_str().unwrap();
    assert!(!id.trim().is_empty());

    for gone in [
        "/",
        "/version",
        "/debug",
        "/prometheus/metrics",
        "/favicon.ico",
    ] {
        let res = router
            .clone()
            .oneshot(Request::get(gone).body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::NOT_FOUND, "{gone}");
    }
    let res = router
        .oneshot(post_form(
            "/forms/libreoffice/convert",
            &[("files", Some("a.docx"), "PK")],
        ))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn disabled_route_groups_answer_404() {
    let mut c = config();
    c.convert_disabled = true;
    c.pdf_disabled = true;
    let router = app(AppState::new(c));
    for path in [
        "/v1/convert",
        "/v1/pdf/convert",
        "/v1/pdf/merge",
        "/v1/pdf/rotate",
    ] {
        let res = router
            .clone()
            .oneshot(post_form(path, &[("files", Some("a.pdf"), "x")]))
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::NOT_FOUND, "{path}");
    }
}

#[tokio::test]
async fn download_from_fetches_files_with_extra_headers() {
    let (tx, mut rx) = tokio::sync::mpsc::channel::<axum::http::HeaderMap>(4);
    let server = Router::new().route(
        "/letter.txt",
        axum::routing::get(move |headers: axum::http::HeaderMap| {
            let tx = tx.clone();
            async move {
                tx.send(headers).await.unwrap();
                "Dear {{ name }}"
            }
        }),
    );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, server).await.unwrap() });

    let mut c = config();
    c.download_from_allow_private = true;
    let router = app(AppState::new(c));
    let res = router
        .clone()
        .oneshot(post_form(
            "/v1/render",
            &[
                ("downloadFrom", None, &format!(r#"[{{"url":"http://{addr}/letter.txt","extraHttpHeaders":{{"X-Foo":"bar"}}}}]"#)),
                ("data", None, r#"{"name":"Ada"}"#),
            ],
        ))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    assert_eq!(
        res.headers().get(header::CONTENT_DISPOSITION).unwrap(),
        "attachment; filename=\"letter.txt\""
    );
    assert_eq!(text(res).await, "Dear Ada");
    let headers = tokio::time::timeout(Duration::from_secs(5), rx.recv())
        .await
        .unwrap()
        .unwrap();
    assert_eq!(headers.get("x-foo").unwrap(), "bar");

    // Without allow-private, a loopback download is refused like a webhook.
    let router = app(AppState::new(config()));
    let res = router
        .oneshot(post_form(
            "/v1/render",
            &[(
                "downloadFrom",
                None,
                &format!(r#"[{{"url":"http://{addr}/letter.txt"}}]"#),
            )],
        ))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn state_is_shareable() {
    let state = Arc::new(AppState::new(config()));
    assert!(state.engines.libreoffice.is_none());
}

#[tokio::test]
async fn pdf_templates_are_filled_forms() {
    use lopdf::{Document as Pdf, Object, Stream, dictionary};
    // A one-page PDF with one text field named `customer.name`.
    let mut pdf = Pdf::with_version("1.7");
    let pages_id = pdf.new_object_id();
    let font_id = pdf.add_object(
        dictionary! {"Type" => "Font", "Subtype" => "Type1", "BaseFont" => "Helvetica"},
    );
    let content_id = pdf.add_object(Stream::new(
        dictionary! {},
        b"BT /F1 12 Tf 72 700 Td (Hello) Tj ET".to_vec(),
    ));
    let page_id = pdf.new_object_id();
    let field_id = pdf.add_object(dictionary! {
        "Type" => "Annot", "Subtype" => "Widget", "FT" => "Tx", "T" => Object::string_literal("customer.name"),
        "Rect" => vec![72.into(), 600.into(), 300.into(), 620.into()], "P" => page_id,
        "DA" => Object::string_literal("/Helv 10 Tf 0 g"), "F" => 4
    });
    pdf.objects.insert(page_id, Object::Dictionary(dictionary! {
        "Type" => "Page", "Parent" => pages_id, "Contents" => content_id,
        "Resources" => dictionary! {"Font" => dictionary! {"F1" => font_id}},
        "MediaBox" => vec![0.into(), 0.into(), 612.into(), 792.into()], "Annots" => vec![field_id.into()]
    }));
    pdf.objects.insert(
        pages_id,
        Object::Dictionary(
            dictionary! {"Type" => "Pages", "Kids" => vec![page_id.into()], "Count" => 1},
        ),
    );
    let catalog_id = pdf.add_object(dictionary! {
        "Type" => "Catalog", "Pages" => pages_id,
        "AcroForm" => dictionary! {"Fields" => vec![field_id.into()], "DR" => dictionary! {"Font" => dictionary! {"Helv" => font_id}}}
    });
    pdf.trailer.set("Root", catalog_id);
    let mut bytes = Vec::new();
    pdf.save_to(&mut bytes).unwrap();
    let body = String::from_utf8_lossy(&bytes).to_string();

    let router = app(AppState::new(config()));
    let res = router
        .oneshot(post_form(
            "/v1/render",
            &[
                ("template", Some("form.pdf"), &body),
                ("data", None, r#"{"customer":{"name":"Ada Lovelace"}}"#),
            ],
        ))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK, "{}", text(res).await);
    let out = res.into_body().collect().await.unwrap().to_bytes();
    let filled = Pdf::load_mem(&out).unwrap();
    let field = filled.get_object(field_id).unwrap().as_dict().unwrap();
    let value = field.get(b"V").unwrap().as_str().unwrap();
    assert!(String::from_utf8_lossy(value).contains("Ada Lovelace"));
}

/// Multipart with binary parts, for PDF fixtures.
fn post_binary(path: &str, parts: &[(&str, Option<&str>, Vec<u8>)]) -> Request<Body> {
    let mut body: Vec<u8> = Vec::new();
    for (name, filename, content) in parts {
        body.extend_from_slice(format!("--{BOUNDARY}\r\n").as_bytes());
        match filename {
            Some(f) => body.extend_from_slice(
                format!("Content-Disposition: form-data; name=\"{name}\"; filename=\"{f}\"\r\nContent-Type: application/octet-stream\r\n\r\n").as_bytes(),
            ),
            None => body.extend_from_slice(format!("Content-Disposition: form-data; name=\"{name}\"\r\n\r\n").as_bytes()),
        }
        body.extend_from_slice(content);
        body.extend_from_slice(b"\r\n");
    }
    body.extend_from_slice(format!("--{BOUNDARY}--\r\n").as_bytes());
    Request::post(path)
        .header(
            header::CONTENT_TYPE,
            format!("multipart/form-data; boundary={BOUNDARY}"),
        )
        .body(Body::from(body))
        .unwrap()
}

async fn bytes_of(res: axum::response::Response) -> Vec<u8> {
    res.into_body().collect().await.unwrap().to_bytes().to_vec()
}

#[tokio::test]
async fn pdf_operations_run_on_the_pure_rust_engine() {
    use rusticdoc_core::pdfops::fixtures;
    let router = app(AppState::new(config()));
    let three = fixtures::pages(3);

    // split by pages into a ZIP of two parts
    let res = router
        .clone()
        .oneshot(post_binary(
            "/v1/pdf/split",
            &[
                ("files", Some("in.pdf"), three.clone()),
                ("splitMode", None, b"pages".to_vec()),
                ("splitSpan", None, b"1-2,3".to_vec()),
            ],
        ))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    assert_eq!(
        res.headers().get(header::CONTENT_TYPE).unwrap(),
        "application/zip"
    );
    let mut archive = zip::ZipArchive::new(std::io::Cursor::new(bytes_of(res).await)).unwrap();
    assert_eq!(archive.len(), 2);
    assert_eq!(archive.by_index(0).unwrap().name().unwrap(), "in_1.pdf");

    // rotate, then read the rotation back
    let res = router
        .clone()
        .oneshot(post_binary(
            "/v1/pdf/rotate",
            &[
                ("files", Some("in.pdf"), three.clone()),
                ("rotation", None, b"90".to_vec()),
            ],
        ))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let rotated = lopdf::Document::load_mem(&bytes_of(res).await).unwrap();
    let first = rotated.get_pages()[&1];
    assert_eq!(
        rotated
            .get_object(first)
            .unwrap()
            .as_dict()
            .unwrap()
            .get(b"Rotate")
            .unwrap()
            .as_i64()
            .unwrap(),
        90
    );

    // metadata write then read
    let res = router
        .clone()
        .oneshot(post_binary(
            "/v1/pdf/metadata/write",
            &[
                ("files", Some("in.pdf"), three.clone()),
                (
                    "metadata",
                    None,
                    br#"{"Title":"Invoice 7","Author":"Ada"}"#.to_vec(),
                ),
            ],
        ))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let with_meta = bytes_of(res).await;
    let res = router
        .clone()
        .oneshot(post_binary(
            "/v1/pdf/metadata/read",
            &[("files", Some("in.pdf"), with_meta)],
        ))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let meta: serde_json::Value = serde_json::from_slice(&bytes_of(res).await).unwrap();
    assert_eq!(meta["in.pdf"]["Title"], "Invoice 7");
    assert_eq!(meta["in.pdf"]["Author"], "Ada");

    // bookmarks write then read
    let res = router
        .clone()
        .oneshot(post_binary(
            "/v1/pdf/bookmarks/write",
            &[
                ("files", Some("in.pdf"), three.clone()),
                (
                    "bookmarks",
                    None,
                    br#"[{"title":"Start","page":1,"children":[{"title":"End","page":3}]}]"#
                        .to_vec(),
                ),
            ],
        ))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let marked = bytes_of(res).await;
    let res = router
        .clone()
        .oneshot(post_binary(
            "/v1/pdf/bookmarks/read",
            &[("files", Some("in.pdf"), marked)],
        ))
        .await
        .unwrap();
    let marks: serde_json::Value = serde_json::from_slice(&bytes_of(res).await).unwrap();
    assert_eq!(marks["in.pdf"][0]["title"], "Start");
    assert_eq!(marks["in.pdf"][0]["children"][0]["page"], 3);

    // text stamp
    let res = router
        .clone()
        .oneshot(post_binary(
            "/v1/pdf/stamp",
            &[
                ("files", Some("in.pdf"), three.clone()),
                ("text", None, b"DRAFT".to_vec()),
                ("opacity", None, b"0.5".to_vec()),
                ("rotation", None, b"45".to_vec()),
            ],
        ))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    assert!(bytes_of(res).await.len() > three.len());

    // embed, then the attachment is in the name tree
    let res = router
        .clone()
        .oneshot(post_binary(
            "/v1/pdf/embed",
            &[
                ("files", Some("in.pdf"), three.clone()),
                ("files", Some("note.txt"), b"hello".to_vec()),
            ],
        ))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK, "{}", text(res).await);
    let embedded = bytes_of(res).await;
    assert!(String::from_utf8_lossy(&embedded).contains("EmbeddedFile"));

    let res = router
        .clone()
        .oneshot(post_binary(
            "/v1/pdf/merge",
            &[
                ("files", Some("a.pdf"), three.clone()),
                ("files", Some("b.pdf"), fixtures::pages(2)),
            ],
        ))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK, "{}", text(res).await);
    let merged = lopdf::Document::load_mem(&bytes_of(res).await).unwrap();
    assert_eq!(merged.get_pages().len(), 5);

    // bad requests are 400
    let res = router
        .clone()
        .oneshot(post_binary(
            "/v1/pdf/rotate",
            &[
                ("files", Some("in.pdf"), three.clone()),
                ("rotation", None, b"45".to_vec()),
            ],
        ))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::BAD_REQUEST);
    let res = router
        .oneshot(post_binary(
            "/v1/pdf/split",
            &[
                ("files", Some("in.pdf"), three),
                ("splitMode", None, b"sideways".to_vec()),
                ("splitSpan", None, b"1".to_vec()),
            ],
        ))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn boolean_fields_are_strict() {
    let router = app(AppState::new(config()));
    let res = router
        .oneshot(post_form(
            "/v1/convert",
            &[
                ("files", Some("a.docx"), "PK"),
                ("landscape", None, "maybe"),
            ],
        ))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn paper_size_and_margins_shape_the_page() {
    let router = app(AppState::new(config()));
    let size_of = |pdf: &[u8]| {
        let doc = lopdf::Document::load_mem(pdf).unwrap();
        let (_, page) = doc.get_pages().into_iter().next().unwrap();
        let media = doc.get_dictionary(page).unwrap().get(b"MediaBox").unwrap();
        let n = |v: &lopdf::Object| v.as_float().unwrap_or_else(|_| v.as_i64().unwrap() as f32);
        let media = media.as_array().unwrap();
        (n(&media[2]).round(), n(&media[3]).round())
    };
    let html = "<style>@page { size: A4 }</style><p>x</p>";
    let res = router
        .clone()
        .oneshot(post_form(
            "/v1/convert",
            &[
                ("files", Some("a.html"), html),
                ("paperSize", None, "letter"),
                ("landscape", None, "true"),
                ("margin", None, "0.5in 1in"),
            ],
        ))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    assert_eq!(size_of(&bytes_of(res).await), (792.0, 612.0));

    // The render step takes them too.
    let res = router
        .clone()
        .oneshot(post_form(
            "/v1/render",
            &[
                ("template", Some("a.html"), "<p>{{ x }}</p>"),
                ("data", None, r#"{"x":1}"#),
                ("steps", None, "convert"),
                ("paperSize", None, "100mm 150mm"),
            ],
        ))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    assert_eq!(size_of(&bytes_of(res).await), (283.0, 425.0));

    for (field, value, needle) in [
        ("paperSize", "A9", "not a paper size"),
        ("paperSize", "1mm 1mm", "outside 10mm"),
        ("margin", "2", "not one to four lengths"),
        ("margin", "80mm", "no room"),
        ("fitToWidth", "sometimes", "boolean"),
    ] {
        let mut parts = vec![
            ("files", Some("a.html"), "<p>x</p>"),
            ("paperSize", None, "A5"),
        ];
        parts.retain(|(name, _, _)| *name != field);
        parts.push((field, None, value));
        let res = router
            .clone()
            .oneshot(post_form("/v1/convert", &parts))
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::BAD_REQUEST, "{field}={value}");
        let body = text(res).await;
        assert!(body.contains(needle), "{field}={value}: {body}");
    }
    let res = router
        .clone()
        .oneshot(post_form(
            "/v1/convert",
            &[
                ("files", Some("a.xlsx"), "PK"),
                ("fitToWidth", None, "true"),
                ("singlePageSheets", None, "true"),
            ],
        ))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn templates_can_be_reused_by_hash_and_a_miss_is_a_404() {
    let router = app(AppState::new(config()));
    let body = "Reuse {{ who }} ".to_string() + &format!("{:?}", std::thread::current().id());
    let res = router
        .clone()
        .oneshot(post_form(
            "/v1/render",
            &[
                ("template", Some("reuse.txt"), &body),
                ("data", None, r#"{"who":"me"}"#),
            ],
        ))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);

    let hash = rusticdoc_core::template::template_hash(body.as_bytes());
    let res = router
        .clone()
        .oneshot(post_form(
            "/v1/render",
            &[
                ("templateHash", None, &hash),
                ("data", None, r#"{"who":"again"}"#),
            ],
        ))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    assert!(text(res).await.starts_with("Reuse again"));

    let res = router
        .oneshot(post_form(
            "/v1/render",
            &[("templateHash", None, "00ff"), ("data", None, "{}")],
        ))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::NOT_FOUND);
    let body: serde_json::Value = serde_json::from_str(&text(res).await).unwrap();
    assert_eq!(body["error"], "template_not_cached");
}

#[tokio::test]
async fn named_steps_take_their_fields_and_refuse_empty_ones() {
    use rusticdoc_core::pdfops::fixtures;
    let router = app(AppState::new(config()));
    // A PDF through the render route with a stamp in the step list.
    let res = router
        .clone()
        .oneshot(post_binary(
            "/v1/render",
            &[
                ("template", Some("in.pdf"), fixtures::pages(1)),
                ("steps", None, b"stamp,rotate".to_vec()),
                ("stampSource", None, b"text".to_vec()),
                ("stampExpression", None, b"PAID".to_vec()),
                ("rotateAngle", None, b"90".to_vec()),
            ],
        ))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK, "{}", text(res).await);
    let res = router
        .oneshot(post_binary(
            "/v1/render",
            &[
                ("template", Some("in.pdf"), fixtures::pages(1)),
                ("steps", None, b"watermark".to_vec()),
            ],
        ))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn underlay_lays_the_template_over_a_base_pdf() {
    use rusticdoc_core::pdfops::fixtures;
    let router = app(AppState::new(config()));
    // The base comes first in the form and is still not taken as the
    // template.
    let res = router
        .clone()
        .oneshot(post_binary(
            "/v1/render",
            &[
                ("underlay", Some("letterhead.pdf"), fixtures::pages(3)),
                ("template", Some("letter.pdf"), fixtures::pages(1)),
                ("steps", None, b"underlay".to_vec()),
            ],
        ))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let out = bytes_of(res).await;
    let doc = lopdf::Document::load_mem(&out).unwrap();
    assert_eq!(doc.get_pages().len(), 3);
    let first = doc.get_page_content(doc.get_pages()[&1]);
    assert!(String::from_utf8_lossy(&first).contains("/RdOv1 Do"));

    let res = router
        .oneshot(post_binary(
            "/v1/render",
            &[
                ("template", Some("letter.pdf"), fixtures::pages(1)),
                ("steps", None, b"underlay".to_vec()),
            ],
        ))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::BAD_REQUEST);
    assert!(text(res).await.contains("under 'underlay'"));
}

#[tokio::test]
async fn a_pdf_response_says_how_many_pages_it_has() {
    use rusticdoc_core::pdfops::fixtures;
    let router = app(AppState::new(config()));
    // Through the render route.
    let res = router
        .clone()
        .oneshot(post_binary(
            "/v1/render",
            &[
                ("template", Some("in.pdf"), fixtures::pages(3)),
                ("steps", None, b"rotate".to_vec()),
                ("rotateAngle", None, b"90".to_vec()),
            ],
        ))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK, "{}", text(res).await);
    assert_eq!(res.headers()["x-page-count"], "3");

    // And from a PDF operation, where the count is the result's, not the input's.
    let res = router
        .clone()
        .oneshot(post_binary(
            "/v1/pdf/merge",
            &[
                ("files", Some("a.pdf"), fixtures::pages(3)),
                ("files", Some("b.pdf"), fixtures::pages(2)),
            ],
        ))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK, "{}", text(res).await);
    assert_eq!(res.headers()["x-page-count"], "5");

    // A file that is not a PDF has no pages to count.
    let res = router
        .oneshot(post_form(
            "/v1/render",
            &[
                ("template", Some("hello.txt"), "Hello {{ name }}"),
                ("data", None, r#"{"name":"Ada"}"#),
            ],
        ))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    assert!(res.headers().get("x-page-count").is_none());
}

#[tokio::test]
async fn signatures_land_at_exact_coordinates() {
    use rusticdoc_core::pdfops::fixtures;
    let router = app(AppState::new(config()));
    let png = fixtures::PNG_DOT.to_vec();
    let res = router
        .clone()
        .oneshot(post_binary(
            "/v1/pdf/sign",
            &[
                ("files", Some("in.pdf"), fixtures::pages(2)),
                ("files", Some("sig.png"), png.clone()),
                ("page", None, b"2".to_vec()),
                ("x", None, b"100".to_vec()),
                ("y", None, b"72".to_vec()),
                ("width", None, b"150".to_vec()),
            ],
        ))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK, "{}", text(res).await);
    let pdf = lopdf::Document::load_mem(&bytes_of(res).await).unwrap();
    let page2 = pdf.get_pages()[&2];
    let content = String::from_utf8_lossy(&pdf.get_page_content(page2)).to_string();
    assert!(
        content.contains("175"),
        "the centre is x + width / 2: {content}"
    );
    assert!(content.contains("/FxI"), "{content}");

    let res = router
        .oneshot(post_binary(
            "/v1/pdf/sign",
            &[
                ("files", Some("in.pdf"), fixtures::pages(1)),
                ("files", Some("sig.png"), png),
                ("page", None, b"1".to_vec()),
            ],
        ))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::BAD_REQUEST);
}

/// A service with a throwaway ECDSA key and self-signed certificate in
/// `dir`, as `RUSTICDOC_SIGNING_KEY` and `RUSTICDOC_SIGNING_CERT` would give it.
fn signing_config(dir: &std::path::Path) -> Config {
    let key = rcgen::KeyPair::generate_for(&rcgen::PKCS_ECDSA_P256_SHA256).unwrap();
    let cert = rcgen::CertificateParams::new(vec!["signer.test".to_string()])
        .unwrap()
        .self_signed(&key)
        .unwrap();
    std::fs::write(dir.join("key.pem"), key.serialize_pem()).unwrap();
    std::fs::write(dir.join("cert.pem"), cert.pem()).unwrap();
    let config = Config {
        signing_key: Some(dir.join("key.pem")),
        signing_cert: Some(dir.join("cert.pem")),
        ..config()
    };
    config.check().expect("the test key loads");
    config
}

fn signed_by_certificate(original: &[u8], signed: &[u8]) {
    assert!(signed.starts_with(original), "an incremental update");
    let tail = &signed[original.len()..];
    assert!(tail.windows(19).any(|w| w == b"ETSI.CAdES.detached"));
    assert!(tail.windows(10).any(|w| w == b"/ByteRange"));
    lopdf::Document::load_mem(signed).expect("the signed file parses");
}

#[tokio::test]
async fn certificate_signatures_answer_503_without_a_key() {
    use rusticdoc_core::pdfops::fixtures;
    let router = app(AppState::new(config()));
    let res = router
        .clone()
        .oneshot(post_binary(
            "/v1/pdf/sign",
            &[
                ("files", Some("in.pdf"), fixtures::pages(1)),
                ("signature", None, b"certificate".to_vec()),
            ],
        ))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::SERVICE_UNAVAILABLE);
    let body: serde_json::Value = serde_json::from_str(&text(res).await).unwrap();
    assert!(
        body["message"]
            .as_str()
            .unwrap()
            .contains("RUSTICDOC_SIGNING_KEY"),
        "{body}"
    );

    let res = router
        .clone()
        .oneshot(post_binary(
            "/v1/render",
            &[
                ("template", Some("in.pdf"), fixtures::pages(1)),
                ("steps", None, b"sign".to_vec()),
            ],
        ))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::SERVICE_UNAVAILABLE);

    // The image signature is still there, and stays the default.
    let res = router
        .oneshot(post_binary(
            "/v1/pdf/sign",
            &[
                ("files", Some("in.pdf"), fixtures::pages(1)),
                ("files", Some("sig.png"), fixtures::PNG_DOT.to_vec()),
                ("page", None, b"1".to_vec()),
                ("x", None, b"10".to_vec()),
                ("y", None, b"10".to_vec()),
            ],
        ))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK, "{}", text(res).await);
}

#[tokio::test]
async fn certificate_signatures_sign_with_the_configured_key() {
    use rusticdoc_core::pdfops::fixtures;
    let dir = tempfile::tempdir().unwrap();
    let router = app(AppState::new(signing_config(dir.path())));
    let original = fixtures::pages(2);

    // Invisible, with the descriptive fields.
    let res = router
        .clone()
        .oneshot(post_binary(
            "/v1/pdf/sign",
            &[
                ("files", Some("in.pdf"), original.clone()),
                ("signature", None, b"certificate".to_vec()),
                ("reason", None, b"Approved".to_vec()),
                ("location", None, b"Nairobi".to_vec()),
                ("contactInfo", None, b"ops@example.com".to_vec()),
                ("signerName", None, b"Ada".to_vec()),
            ],
        ))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK, "{}", text(res).await);
    let signed = bytes_of(res).await;
    signed_by_certificate(&original, &signed);
    assert!(signed.windows(10).any(|w| w == b"(Approved)"));

    // Visible, with the image as the widget's appearance on page 2.
    let res = router
        .clone()
        .oneshot(post_binary(
            "/v1/pdf/sign",
            &[
                ("files", Some("in.pdf"), original.clone()),
                ("files", Some("sig.png"), fixtures::PNG_DOT.to_vec()),
                ("signature", None, b"certificate".to_vec()),
                ("page", None, b"2".to_vec()),
                ("x", None, b"100".to_vec()),
                ("y", None, b"72".to_vec()),
                ("width", None, b"150".to_vec()),
            ],
        ))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK, "{}", text(res).await);
    signed_by_certificate(&original, &bytes_of(res).await);

    // As the last step of a render.
    let res = router
        .clone()
        .oneshot(post_binary(
            "/v1/render",
            &[
                ("template", Some("in.pdf"), original.clone()),
                ("steps", None, b"rotate,sign".to_vec()),
                ("reason", None, b"Rendered".to_vec()),
            ],
        ))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK, "{}", text(res).await);
    let rendered = bytes_of(res).await;
    assert!(rendered.windows(19).any(|w| w == b"ETSI.CAdES.detached"));
    assert!(rendered.windows(10).any(|w| w == b"(Rendered)"));
    let pdf = lopdf::Document::load_mem(&rendered).unwrap();
    let page = pdf.get_dictionary(pdf.get_pages()[&1]).unwrap();
    assert_eq!(
        page.get(b"Rotate").unwrap().as_i64().unwrap(),
        90,
        "rotated, then signed"
    );

    // What the request gets wrong is a 400.
    for (parts, says) in [
        (
            vec![
                ("files", Some("in.pdf"), original.clone()),
                ("files", Some("a.png"), fixtures::PNG_DOT.to_vec()),
                ("files", Some("b.png"), fixtures::PNG_DOT.to_vec()),
                ("signature", None, b"certificate".to_vec()),
            ],
            "at most one",
        ),
        (
            vec![
                ("files", Some("in.pdf"), original.clone()),
                ("signature", None, b"certificate".to_vec()),
                ("x", None, b"10".to_vec()),
            ],
            "one 'x' and one 'y'",
        ),
        (
            vec![
                ("files", Some("in.pdf"), original.clone()),
                ("files", Some("sig.png"), fixtures::PNG_DOT.to_vec()),
                ("page", None, b"1".to_vec()),
                ("x", None, b"10".to_vec()),
                ("y", None, b"10".to_vec()),
                ("reason", None, b"Approved".to_vec()),
            ],
            "signature=certificate",
        ),
        (
            vec![
                ("files", Some("in.pdf"), original.clone()),
                ("signature", None, b"wet-ink".to_vec()),
            ],
            "image, certificate or renew",
        ),
    ] {
        let res = router
            .clone()
            .oneshot(post_binary("/v1/pdf/sign", &parts))
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::BAD_REQUEST);
        let message = text(res).await;
        assert!(message.contains(says), "{says}: {message}");
    }
}

#[tokio::test]
async fn sign_steps_come_last_and_never_with_encrypt() {
    use rusticdoc_core::pdfops::fixtures;
    let dir = tempfile::tempdir().unwrap();
    // With a key, so the refusals are about the order, not the key; and
    // without one, where the order is still a 400 rather than a 503.
    for config in [signing_config(dir.path()), config()] {
        let router = app(AppState::new(config));
        for (steps, says) in [
            ("sign,encrypt", "cannot be combined"),
            ("encrypt,sign", "cannot be combined"),
            ("sign,flatten", "last step"),
            ("sign,sign", "last step"),
        ] {
            let res = router
                .clone()
                .oneshot(post_binary(
                    "/v1/render",
                    &[
                        ("template", Some("in.pdf"), fixtures::pages(1)),
                        ("steps", None, steps.as_bytes().to_vec()),
                        ("userPassword", None, b"secret".to_vec()),
                    ],
                ))
                .await
                .unwrap();
            assert_eq!(res.status(), StatusCode::BAD_REQUEST, "{steps}");
            let message = text(res).await;
            assert!(message.contains(says), "{steps}: {message}");
        }
    }
}

/// The `/Rect` of the widget of the last signature field in `signed`.
fn last_signature_rect(signed: &[u8]) -> Vec<f32> {
    let pdf = lopdf::Document::load_mem(signed).unwrap();
    let acroform = match pdf.catalog().unwrap().get(b"AcroForm").unwrap() {
        lopdf::Object::Reference(id) => pdf.get_dictionary(*id).unwrap().clone(),
        lopdf::Object::Dictionary(d) => d.clone(),
        other => panic!("unexpected AcroForm {other:?}"),
    };
    let fields = acroform.get(b"Fields").unwrap().as_array().unwrap();
    let field = pdf
        .get_dictionary(fields.last().unwrap().as_reference().unwrap())
        .unwrap();
    field
        .get(b"Rect")
        .unwrap()
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_float().unwrap())
        .collect()
}

#[tokio::test]
async fn visible_signatures_show_an_image_or_text_on_both_routes() {
    use rusticdoc_core::pdfops::fixtures;
    let dir = tempfile::tempdir().unwrap();
    let router = app(AppState::new(signing_config(dir.path())));
    let original = fixtures::pages(1);

    // /v1/pdf/sign with a place and no image: text, 200 points wide.
    let res = router
        .clone()
        .oneshot(post_binary(
            "/v1/pdf/sign",
            &[
                ("files", Some("in.pdf"), original.clone()),
                ("signature", None, b"certificate".to_vec()),
                ("x", None, b"72".to_vec()),
                ("y", None, b"72".to_vec()),
                ("reason", None, b"Approved".to_vec()),
            ],
        ))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK, "{}", text(res).await);
    let signed = bytes_of(res).await;
    signed_by_certificate(&original, &signed);
    let rect = last_signature_rect(&signed);
    assert_eq!(rect[..3], [72.0, 72.0, 272.0]);

    // The sign step of /v1/render, with an image under signatureImage.
    let res = router
        .clone()
        .oneshot(post_binary(
            "/v1/render",
            &[
                ("template", Some("in.pdf"), original.clone()),
                (
                    "signatureImage",
                    Some("sig.png"),
                    fixtures::PNG_DOT.to_vec(),
                ),
                ("steps", None, b"sign".to_vec()),
                ("page", None, b"1".to_vec()),
                ("x", None, b"100".to_vec()),
                ("y", None, b"50".to_vec()),
                ("width", None, b"80".to_vec()),
            ],
        ))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK, "{}", text(res).await);
    let rendered = bytes_of(res).await;
    signed_by_certificate(&original, &rendered);
    assert_eq!(last_signature_rect(&rendered), [100.0, 50.0, 180.0, 130.0]);
    assert!(rendered.windows(7).any(|w| w == b"/Img Do"));

    // And as text, with the signer's name.
    let res = router
        .clone()
        .oneshot(post_binary(
            "/v1/render",
            &[
                ("template", Some("in.pdf"), original.clone()),
                ("steps", None, b"sign".to_vec()),
                ("x", None, b"10".to_vec()),
                ("y", None, b"10".to_vec()),
                ("signerName", None, b"Ada".to_vec()),
            ],
        ))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK, "{}", text(res).await);
    let rendered = bytes_of(res).await;
    assert_eq!(last_signature_rect(&rendered)[..3], [10.0, 10.0, 210.0]);

    // A signature image with no sign step is a mistake.
    let res = router
        .oneshot(post_binary(
            "/v1/render",
            &[
                ("template", Some("in.pdf"), original.clone()),
                (
                    "signatureImage",
                    Some("sig.png"),
                    fixtures::PNG_DOT.to_vec(),
                ),
                ("steps", None, b"rotate".to_vec()),
            ],
        ))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn a_request_signs_with_the_named_key_it_asks_for() {
    use rusticdoc_core::pdfops::fixtures;
    use rusticdoc_core::pdfops::sign::NamedKey;
    let dir = tempfile::tempdir().unwrap();
    let mut config = signing_config(dir.path());
    config.signing.named = vec![NamedKey {
        name: "acme".into(),
        key: dir.path().join("key.pem").to_string_lossy().into_owned(),
        cert: dir.path().join("cert.pem"),
    }];
    config.check().expect("the named key loads");
    let router = app(AppState::new(config));
    let request = |key: &str| {
        post_binary(
            "/v1/pdf/sign",
            &[
                ("files", Some("in.pdf"), fixtures::pages(1)),
                ("signature", None, b"certificate".to_vec()),
                ("signingKey", None, key.as_bytes().to_vec()),
            ],
        )
    };
    let res = router.clone().oneshot(request("acme")).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK, "{}", text(res).await);
    let res = router.clone().oneshot(request("globex")).await.unwrap();
    assert_eq!(res.status(), StatusCode::BAD_REQUEST);
    assert!(text(res).await.contains("globex"));

    // The same on the sign step of a render.
    let render = |key: &str| {
        post_binary(
            "/v1/render",
            &[
                ("template", Some("in.pdf"), fixtures::pages(1)),
                ("steps", None, b"sign".to_vec()),
                ("signingKey", None, key.as_bytes().to_vec()),
            ],
        )
    };
    let res = router.clone().oneshot(render("acme")).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK, "{}", text(res).await);
    let res = router.oneshot(render("globex")).await.unwrap();
    assert_eq!(res.status(), StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn timestamped_levels_need_a_timestamp_authority_reached_under_the_outbound_rules() {
    use rusticdoc_core::pdfops::fixtures;
    let dir = tempfile::tempdir().unwrap();
    let parts = |level: &str| {
        vec![
            ("files", Some("in.pdf"), fixtures::pages(1)),
            ("signature", None, b"certificate".to_vec()),
            ("level", None, level.as_bytes().to_vec()),
        ]
    };

    // No timestamp authority: a 503 that names the setting.
    let router = app(AppState::new(signing_config(dir.path())));
    let res = router
        .clone()
        .oneshot(post_binary("/v1/pdf/sign", &parts("b-t")))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::SERVICE_UNAVAILABLE);
    assert!(text(res).await.contains("RUSTICDOC_SIGNING_TSA_URL"));
    let res = router
        .oneshot(post_binary("/v1/pdf/sign", &parts("b-q")))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::BAD_REQUEST);

    // One on loopback, which the outbound rules refuse by default: a 502,
    // and no file.
    let mut config = signing_config(dir.path());
    config.signing.tsa = Some(
        rusticdoc_core::pdfops::sign::Tsa::new("http://127.0.0.1:9/tsa", Duration::from_secs(2))
            .with_anchors_pem(&std::fs::read(dir.path().join("cert.pem")).unwrap())
            .unwrap(),
    );
    let router = app(AppState::new(config.clone()));
    let res = router
        .oneshot(post_binary("/v1/pdf/sign", &parts("b-lta")))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::BAD_GATEWAY);
    let message = text(res).await;
    assert!(message.contains("timestamp authority"), "{message}");
    assert!(message.contains("private"), "{message}");

    // A deny list refuses it before any connection.
    config.signing.outbound_allow_private = true;
    config.signing.outbound_deny_list = vec!["^http://127\\.0\\.0\\.1:9/".into()];
    let router = app(AppState::new(config));
    let res = router
        .oneshot(post_binary("/v1/pdf/sign", &parts("b-t")))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::BAD_GATEWAY);
    assert!(text(res).await.contains("not allowed"));
}

#[tokio::test]
async fn renewals_take_a_file_signed_at_b_lta_and_no_signature_fields() {
    use rusticdoc_core::pdfops::fixtures;
    let dir = tempfile::tempdir().unwrap();
    let renew = |extra: Option<(&'static str, &[u8])>| {
        let mut parts = vec![
            ("files", Some("in.pdf"), fixtures::pages(1)),
            ("signature", None, b"renew".to_vec()),
        ];
        parts.extend(extra.map(|(name, value)| (name, None, value.to_vec())));
        post_binary("/v1/pdf/sign", &parts)
    };

    // No timestamp authority: a 503 that names the setting, key or no key.
    for config in [config(), signing_config(dir.path())] {
        let res = app(AppState::new(config))
            .oneshot(renew(None))
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::SERVICE_UNAVAILABLE);
        assert!(text(res).await.contains("RUSTICDOC_SIGNING_TSA_URL"));
    }

    // With one, a file that does not end with a document timestamp is the
    // client's mistake, found before the authority is asked for anything.
    let mut with_tsa = signing_config(dir.path());
    with_tsa.signing.tsa = Some(
        rusticdoc_core::pdfops::sign::Tsa::new("http://127.0.0.1:9/tsa", Duration::from_secs(2))
            .with_anchors_pem(&std::fs::read(dir.path().join("cert.pem")).unwrap())
            .unwrap(),
    );
    let router = app(AppState::new(with_tsa.clone()));
    let res = router.clone().oneshot(renew(None)).await.unwrap();
    assert_eq!(res.status(), StatusCode::BAD_REQUEST);
    let message = text(res).await;
    assert!(message.contains("cannot be renewed"), "{message}");
    assert!(message.contains("b-lta"), "{message}");

    // A renewal signs nothing, so it takes nothing a signature takes.
    for (name, value) in [
        ("reason", &b"Approved"[..]),
        ("level", b"b-lta"),
        ("x", b"72"),
    ] {
        let res = router
            .clone()
            .oneshot(renew(Some((name, value))))
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::BAD_REQUEST);
        assert!(text(res).await.contains(name));
    }
    let res = router
        .clone()
        .oneshot(post_binary(
            "/v1/pdf/sign",
            &[
                ("files", Some("in.pdf"), fixtures::pages(1)),
                ("files", Some("mark.png"), b"\x89PNG\r\n\x1a\n".to_vec()),
                ("signature", None, b"renew".to_vec()),
            ],
        ))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::BAD_REQUEST);
    let res = router
        .oneshot(post_binary(
            "/v1/pdf/sign",
            &[
                ("files", Some("in.pdf"), fixtures::pages(1)),
                ("signature", None, b"renewal".to_vec()),
            ],
        ))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::BAD_REQUEST);
    assert!(text(res).await.contains("image, certificate or renew"));
}

#[tokio::test]
async fn fonts_are_listed_behind_auth_and_reload_without_engines() {
    let mut c = config();
    c.fonts_dir = std::env::temp_dir();
    let router = app(AppState::new(c));
    let res = router
        .clone()
        .oneshot(Request::get("/fonts").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let list: serde_json::Value = serde_json::from_str(&text(res).await).unwrap();
    assert!(list.is_array());
    let res = router
        .oneshot(Request::post("/fonts/reload").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);

    let mut c = config();
    c.api_key = Some("k".into());
    let router = app(AppState::new(c));
    let res = router
        .oneshot(Request::get("/fonts").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::UNAUTHORIZED);
}

#[tokio::test]
async fn a_template_sent_with_the_key_is_reused_by_hash_with_the_key_only() {
    // The templates kept for reuse are the process's. What a request with the
    // key sent is kept apart from what a service with no credentials is sent.
    let mut c = config();
    c.api_key = Some("tenant-a".into());
    let (router, open) = (app(AppState::new(c)), app(AppState::new(config())));
    let body = format!("Scoped {{{{ who }}}} {:?}", std::thread::current().id());
    let hash = rusticdoc_core::template::template_hash(body.as_bytes());

    let mut req = post_form(
        "/v1/render",
        &[
            ("template", Some("t.txt"), &body),
            ("data", None, r#"{"who":"a"}"#),
        ],
    );
    req.headers_mut()
        .insert("x-api-key", "tenant-a".parse().unwrap());
    assert_eq!(
        router.clone().oneshot(req).await.unwrap().status(),
        StatusCode::OK
    );

    let mut req = post_form(
        "/v1/render",
        &[
            ("templateHash", None, &hash),
            ("data", None, r#"{"who":"a"}"#),
        ],
    );
    req.headers_mut()
        .insert("x-api-key", "tenant-a".parse().unwrap());
    assert_eq!(
        router.clone().oneshot(req).await.unwrap().status(),
        StatusCode::OK
    );

    let req = post_form(
        "/v1/render",
        &[
            ("templateHash", None, &hash),
            ("data", None, r#"{"who":"b"}"#),
        ],
    );
    assert_eq!(
        open.oneshot(req).await.unwrap().status(),
        StatusCode::NOT_FOUND
    );
}

#[tokio::test]
async fn font_reload_is_rate_limited_and_skips_an_unchanged_directory() {
    let dir = tempfile::tempdir().unwrap();
    let mut c = config();
    c.fonts_dir = dir.path().to_path_buf();
    let state = AppState::new(c);
    let router = app(state.clone());
    let res = router
        .clone()
        .oneshot(Request::post("/fonts/reload").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let body: serde_json::Value = serde_json::from_str(&text(res).await).unwrap();
    assert_eq!(body["changed"], true);
    let res = router
        .clone()
        .oneshot(Request::post("/fonts/reload").body(Body::empty()).unwrap())
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::TOO_MANY_REQUESTS);

    // Past the interval, an unchanged directory restarts nothing.
    if let Some((_, at)) = state.fonts_reload.lock().await.as_mut() {
        *at -= Duration::from_secs(60);
    }
    let res = router
        .oneshot(Request::post("/fonts/reload").body(Body::empty()).unwrap())
        .await
        .unwrap();
    let body: serde_json::Value = serde_json::from_str(&text(res).await).unwrap();
    assert_eq!(body["changed"], false);
}

#[tokio::test]
async fn a_changed_rules_directory_counts_as_a_change_and_skipped_files_are_named() {
    let (fonts, rules) = (tempfile::tempdir().unwrap(), tempfile::tempdir().unwrap());
    let mut c = config();
    c.fonts_dir = fonts.path().to_path_buf();
    c.font_rules_dir = Some(rules.path().to_path_buf());
    let state = AppState::new(c);
    let router = app(state.clone());
    let reload = |router: axum::Router| async move {
        let res = router
            .oneshot(Request::post("/fonts/reload").body(Body::empty()).unwrap())
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::OK);
        serde_json::from_str::<serde_json::Value>(&text(res).await).unwrap()
    };
    let body = reload(router.clone()).await;
    assert_eq!(body["ignored_rules"], serde_json::json!([]));
    let rule = r#"<fontconfig><alias><family>Aptos</family><accept><family>Carlito</family></accept></alias></fontconfig>"#;
    std::fs::write(rules.path().join("stand-ins.conf"), rule).unwrap();
    std::fs::write(rules.path().join("10-aptos.conf"), rule).unwrap();
    if let Some((_, at)) = state.fonts_reload.lock().await.as_mut() {
        *at -= Duration::from_secs(60);
    }
    let body = reload(router).await;
    assert_eq!(body["changed"], true, "{body}");
    assert_eq!(body["ignored_rules"], serde_json::json!(["stand-ins.conf"]));
    let catalog = state.fonts.get().await.unwrap();
    assert!(
        catalog
            .rules
            .aliases
            .iter()
            .any(|a| a.family == "Aptos" && a.stand_ins == ["Carlito"]),
        "the reload read the new rule"
    );
}

#[tokio::test]
async fn html_converts_with_fagus_and_its_assets() {
    let router = app(AppState::new(config()));
    // A 1x1 PNG.
    let logo: Vec<u8> = vec![
        0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a, 0x00, 0x00, 0x00, 0x0d, 0x49, 0x48, 0x44,
        0x52, 0x00, 0x00, 0x00, 0x01, 0x00, 0x00, 0x00, 0x01, 0x08, 0x02, 0x00, 0x00, 0x00, 0x90,
        0x77, 0x53, 0xde, 0x00, 0x00, 0x00, 0x0c, 0x49, 0x44, 0x41, 0x54, 0x08, 0xd7, 0x63, 0xf8,
        0xcf, 0xc0, 0x00, 0x00, 0x03, 0x01, 0x01, 0x00, 0x18, 0xdd, 0x8d, 0xb0, 0x00, 0x00, 0x00,
        0x00, 0x49, 0x45, 0x4e, 0x44, 0xae, 0x42, 0x60, 0x82,
    ];
    let html = br#"<!doctype html><html><body><h1>Invoice</h1><img src="logo.png" width="40" height="40"></body></html>"#;
    let res = router
        .clone()
        .oneshot(post_binary(
            "/v1/convert",
            &[
                ("files", Some("invoice.html"), html.to_vec()),
                ("assets", Some("logo.png"), logo),
            ],
        ))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    assert_eq!(
        res.headers().get(header::CONTENT_DISPOSITION).unwrap(),
        "attachment; filename=\"invoice.pdf\""
    );
    // Fagus keeps fonts in compressed object streams, which the header reads.
    let fonts = res
        .headers()
        .get("x-fonts-used")
        .map(|v| v.to_str().unwrap().to_string());
    assert!(fonts.is_some_and(|f| !f.is_empty()));
    let pdf = bytes_of(res).await;
    assert!(pdf.starts_with(b"%PDF-"));
    assert!(String::from_utf8_lossy(&pdf).contains("/Image"));

    // An HTML template is filled, then laid out.
    let res = router
        .clone()
        .oneshot(post_form(
            "/v1/render",
            &[
                ("template", Some("letter.html"), "<p>Dear {{ name }}</p>"),
                ("data", None, r#"{"name":"Ada"}"#),
                ("steps", None, "convert"),
            ],
        ))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK, "{}", text(res).await);

    // Asking for LibreOffice reaches LibreOffice, which this service lacks.
    let res = router
        .clone()
        .oneshot(post_form(
            "/v1/convert",
            &[
                ("files", Some("a.html"), "<p>x</p>"),
                ("htmlEngine", None, "libreoffice"),
            ],
        ))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::SERVICE_UNAVAILABLE);

    for (field, value, file) in [
        ("htmlEngine", Some("chromium"), None),
        ("assets", None, Some("script.js")),
    ] {
        let mut parts = vec![("files", Some("a.html"), "<p>x</p>".to_string())];
        if let Some(v) = value {
            parts.push((field, None, v.to_string()));
        }
        if let Some(f) = file {
            parts.push((field, Some(f), "alert(1)".to_string()));
        }
        let parts: Vec<(&str, Option<&str>, &str)> =
            parts.iter().map(|(a, b, c)| (*a, *b, c.as_str())).collect();
        let res = router
            .clone()
            .oneshot(post_form("/v1/convert", &parts))
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::BAD_REQUEST, "{field}");
    }
}

#[tokio::test]
async fn html_packs_into_one_page_or_an_email_with_its_assets() {
    let router = app(AppState::new(config()));
    let logo = b"\x89PNG\r\n\x1a\nnot really".to_vec();
    let page = br#"<html><head><link rel="stylesheet" href="site.css"></head><body><img src="logo.png"><img src="https://cdn.example.com/x.png"></body></html>"#;
    let res = router
        .clone()
        .oneshot(post_binary(
            "/v1/convert",
            &[
                ("files", Some("invoice.html"), page.to_vec()),
                ("to", None, b"html".to_vec()),
                ("assets", Some("logo.png"), logo.clone()),
                (
                    "assets",
                    Some("site.css"),
                    b"body{background:url(logo.png)}".to_vec(),
                ),
            ],
        ))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    assert_eq!(
        res.headers().get(header::CONTENT_DISPOSITION).unwrap(),
        "attachment; filename=\"invoice.html\""
    );
    let out = text(res).await;
    assert_eq!(out.matches("data:image/png;base64,").count(), 2, "{out}");
    assert!(
        out.contains("<style>\nbody{background:url(data:image/png"),
        "{out}"
    );
    assert!(
        out.contains(r#"<img src="https://cdn.example.com/x.png">"#),
        "{out}"
    );
    assert!(
        !out.contains("site.css") && !out.contains("\"logo.png\""),
        "{out}"
    );

    // A filled template as an email, its logo attached by Content-ID.
    let res = router
        .clone()
        .oneshot(post_binary(
            "/v1/render",
            &[
                (
                    "template",
                    Some("letter.html"),
                    b"<title>Invoice {{ number }}</title><p>Dear {{ name }}</p><img src=\"logo.png\">"
                        .to_vec(),
                ),
                ("data", None, br#"{"name":"Ada","number":42}"#.to_vec()),
                ("steps", None, b"convert".to_vec()),
                ("to", None, b"eml".to_vec()),
                ("assets", Some("logo.png"), logo),
            ],
        ))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    assert_eq!(
        res.headers().get(header::CONTENT_TYPE).unwrap(),
        "message/rfc822"
    );
    assert_eq!(
        res.headers().get(header::CONTENT_DISPOSITION).unwrap(),
        "attachment; filename=\"letter.eml\""
    );
    let eml = text(res).await;
    assert!(
        eml.starts_with("MIME-Version: 1.0\r\nSubject: Invoice 42\r\n"),
        "{eml}"
    );
    assert!(eml.contains("Content-ID: <1.logo.png@rusticdoc>"), "{eml}");
    assert!(
        eml.contains("Content-Type: text/plain; charset=utf-8"),
        "{eml}"
    );

    // Only convert accepts the new formats, and nothing else changes.
    let res = router
        .clone()
        .oneshot(post_form(
            "/v1/convert",
            &[("files", Some("a.html"), "<p>x</p>"), ("to", None, "msg")],
        ))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::BAD_REQUEST);

    let mut c = config();
    c.convert_disabled = true;
    let res = app(AppState::new(c))
        .oneshot(post_form(
            "/v1/render",
            &[
                ("template", Some("a.html"), "<p>x</p>"),
                ("steps", None, "convert"),
                ("to", None, "eml"),
            ],
        ))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::SERVICE_UNAVAILABLE);
}

#[tokio::test]
async fn html_files_convert_to_email() {
    let router = app(AppState::new(config()));
    let logo = b"\x89PNG\r\n\x1a\nnot really".to_vec();
    let page = b"<html><head><title>Spring news</title></head><body><img src=\"logo.png\"><p>Hello</p></body></html>";
    let res = router
        .clone()
        .oneshot(post_binary(
            "/v1/convert",
            &[
                ("files", Some("news.html"), page.to_vec()),
                ("to", None, b"eml".to_vec()),
                ("assets", Some("logo.png"), logo.clone()),
            ],
        ))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    assert_eq!(
        res.headers().get(header::CONTENT_TYPE).unwrap(),
        "message/rfc822"
    );
    assert_eq!(
        res.headers().get(header::CONTENT_DISPOSITION).unwrap(),
        "attachment; filename=\"news.eml\""
    );
    let eml = text(res).await;
    assert!(
        eml.starts_with("MIME-Version: 1.0\r\nSubject: Spring news\r\n"),
        "{eml}"
    );
    assert!(eml.contains("Content-ID: <1.logo.png@rusticdoc>"), "{eml}");

    // Several pages come back as a ZIP of emails.
    let res = router
        .clone()
        .oneshot(post_binary(
            "/v1/convert",
            &[
                ("files", Some("a.html"), b"<p>A</p>".to_vec()),
                ("files", Some("b.htm"), b"<p>B</p>".to_vec()),
                ("to", None, b"eml".to_vec()),
            ],
        ))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let zip = bytes_of(res).await;
    let mut archive = zip::ZipArchive::new(std::io::Cursor::new(zip)).unwrap();
    let mut names: Vec<String> = archive
        .file_names()
        .map(|n| n.unwrap().into_owned())
        .collect();
    names.sort();
    assert_eq!(names, ["a.eml", "b.eml"]);
    let mut first = String::new();
    std::io::Read::read_to_string(&mut archive.by_name("a.eml").unwrap(), &mut first).unwrap();
    assert!(first.starts_with("MIME-Version: 1.0\r\n"), "{first}");

    // An email is not a PDF: merging and PDF steps are refused. (Encryption
    // needs qpdf, which this service lacks, so it would answer 503 first.)
    for extra in [("merge", "true"), ("watermarkSource", "text")] {
        let mut parts = vec![
            ("files", Some("a.html"), "<p>A</p>"),
            ("to", None, "eml"),
            (extra.0, None, extra.1),
        ];
        if extra.0 == "watermarkSource" {
            parts.push(("watermarkExpression", None, "DRAFT"));
        }
        let res = router
            .clone()
            .oneshot(post_form("/v1/convert", &parts))
            .await
            .unwrap();
        let status = res.status();
        assert_eq!(
            status,
            StatusCode::BAD_REQUEST,
            "{extra:?}: {}",
            text(res).await
        );
    }
    let res = router
        .clone()
        .oneshot(post_form(
            "/v1/render",
            &[
                ("template", Some("a.html"), "<p>A</p>"),
                ("steps", None, "convert,watermark"),
                ("to", None, "eml"),
                ("watermarkSource", None, "text"),
                ("watermarkExpression", None, "DRAFT"),
            ],
        ))
        .await
        .unwrap();
    let status = res.status();
    assert_eq!(status, StatusCode::BAD_REQUEST, "{}", text(res).await);
}

#[tokio::test]
async fn disabling_conversion_stops_fagus_too() {
    let mut c = config();
    c.convert_disabled = true;
    let router = app(AppState::new(c));
    let res = router
        .oneshot(post_form(
            "/v1/render",
            &[
                ("template", Some("a.html"), "<p>x</p>"),
                ("steps", None, "convert"),
            ],
        ))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::SERVICE_UNAVAILABLE);
}

/// A DOCX whose document names `font`, the smallest Word will open.
fn docx_in(font: &str) -> Vec<u8> {
    use std::io::Write;
    let mut out = std::io::Cursor::new(Vec::new());
    let mut zip = zip::ZipWriter::new(&mut out);
    let options: zip::write::SimpleFileOptions = Default::default();
    for (name, body) in [
        (
            "[Content_Types].xml",
            r#"<?xml version="1.0" encoding="UTF-8"?><Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/><Override PartName="/word/document.xml" ContentType="application/vnd.openxmlformats-officedocument.wordprocessingml.document.main+xml"/></Types>"#.to_string(),
        ),
        (
            "_rels/.rels",
            r#"<?xml version="1.0" encoding="UTF-8"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="word/document.xml"/></Relationships>"#.to_string(),
        ),
        (
            "word/document.xml",
            format!(r#"<?xml version="1.0" encoding="UTF-8"?><w:document xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"><w:body><w:p><w:r><w:rPr><w:rFonts w:ascii="{font}" w:hAnsi="{font}"/></w:rPr><w:t>Hello {{{{ name }}}}</w:t></w:r></w:p></w:body></w:document>"#),
        ),
    ] {
        zip.start_file(name, options).unwrap();
        zip.write_all(body.as_bytes()).unwrap();
    }
    zip.finish().unwrap();
    out.into_inner()
}

#[tokio::test]
async fn validation_reports_fonts_the_service_lacks() {
    let template = docx_in("Nonexistent Grotesque 9");
    let mut body = format!(
        "--{BOUNDARY}\r\nContent-Disposition: form-data; name=\"template\"; filename=\"letter.docx\"\r\n\r\n"
    )
    .into_bytes();
    body.extend_from_slice(&template);
    body.extend_from_slice(
        format!("\r\n--{BOUNDARY}\r\nContent-Disposition: form-data; name=\"data\"\r\n\r\n{{\"name\":\"Ada\"}}\r\n--{BOUNDARY}--\r\n").as_bytes(),
    );
    let req = Request::post("/v1/templates/validate")
        .header(
            header::CONTENT_TYPE,
            format!("multipart/form-data; boundary={BOUNDARY}"),
        )
        .body(Body::from(body))
        .unwrap();
    let res = app(AppState::new(config())).oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let report: serde_json::Value = serde_json::from_str(&text(res).await).unwrap();
    assert_eq!(
        report["ok"], true,
        "a missing font warns, it does not fail: {report}"
    );
    assert_eq!(
        report["missing_fonts"],
        serde_json::json!(["Nonexistent Grotesque 9"]),
        "{report}"
    );
    let warning = report["diagnostics"]
        .as_array()
        .unwrap()
        .iter()
        .find(|d| d["severity"] == "warning")
        .expect("a warning");
    assert!(
        warning["message"]
            .as_str()
            .unwrap()
            .contains("Nonexistent Grotesque 9"),
        "{warning}"
    );
    let substitute = &report["font_substitutes"][0];
    assert_eq!(substitute["family"], "Nonexistent Grotesque 9", "{report}");
    assert_eq!(substitute["source"], "fallback");
    assert_eq!(substitute["metric_compatible"], false);
}

/// The warning validation gives for a DOCX set in a font no service has.
async fn missing_font_warning(config: Config) -> String {
    let template = docx_in("Nonexistent Grotesque 9");
    let mut body = format!(
        "--{BOUNDARY}\r\nContent-Disposition: form-data; name=\"template\"; filename=\"letter.docx\"\r\n\r\n"
    )
    .into_bytes();
    body.extend_from_slice(&template);
    body.extend_from_slice(
        format!("\r\n--{BOUNDARY}\r\nContent-Disposition: form-data; name=\"data\"\r\n\r\n{{\"name\":\"Ada\"}}\r\n--{BOUNDARY}--\r\n").as_bytes(),
    );
    let req = Request::post("/v1/templates/validate")
        .header(
            header::CONTENT_TYPE,
            format!("multipart/form-data; boundary={BOUNDARY}"),
        )
        .body(Body::from(body))
        .unwrap();
    let res = app(AppState::new(config)).oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let report: serde_json::Value = serde_json::from_str(&text(res).await).unwrap();
    report["diagnostics"]
        .as_array()
        .unwrap()
        .iter()
        .find(|d| d["severity"] == "warning")
        .and_then(|d| d["message"].as_str())
        .unwrap_or_else(|| panic!("a warning: {report}"))
        .to_string()
}

#[tokio::test]
async fn the_missing_font_warning_gives_the_advice_the_operator_chose() {
    let unset = missing_font_warning(config()).await;
    assert!(
        unset.ends_with("line and page breaks. Mount it in the fonts directory"),
        "without a store /v1/fonts answers 501, so it isn't named: {unset}"
    );
    let none = missing_font_warning(Config {
        font_advice: Some("none".into()),
        ..config()
    })
    .await;
    assert!(
        none.ends_with("which can move line and page breaks"),
        "{none}"
    );
    assert!(
        !none.contains("/v1/fonts") && !none.contains("directory"),
        "{none}"
    );
    let own = missing_font_warning(Config {
        font_advice: Some("Add it on the Fonts screen".into()),
        ..config()
    })
    .await;
    assert!(
        own.ends_with("line and page breaks. Add it on the Fonts screen"),
        "{own}"
    );
}

#[tokio::test]
async fn the_api_description_covers_json_bodies_aliases_variables_previews_and_jobs() {
    let res = app(AppState::new(config()))
        .oneshot(Request::get("/openapi.json").body(Body::empty()).unwrap())
        .await
        .unwrap();
    let spec: serde_json::Value = serde_json::from_str(&text(res).await).unwrap();
    for path in ["/v1/render", "/v1/render/batch", "/v1/templates/validate"] {
        let content = &spec["paths"][path]["post"]["requestBody"]["content"];
        assert!(content["multipart/form-data"].is_object(), "{path}");
        assert!(content["application/json"].is_object(), "{path}");
    }
    assert!(spec["paths"]["/v1/render"]["post"]["responses"]["202"].is_object());
    for (path, method) in [
        ("/v1/aliases", "get"),
        ("/v1/aliases/{name}", "put"),
        ("/v1/aliases/{name}", "get"),
        ("/v1/aliases/{name}", "delete"),
        ("/v1/templates/{id}/variables", "get"),
        ("/v1/templates/{id}/preview", "post"),
        ("/v1/jobs/{id}", "get"),
        ("/v1/jobs/{id}/result", "get"),
    ] {
        assert!(spec["paths"][path][method].is_object(), "{method} {path}");
    }
    for schema in [
        "RenderJson",
        "JobSchema",
        "AliasHistorySchema",
        "TemplateVariables",
    ] {
        assert!(
            spec["components"]["schemas"][schema].is_object(),
            "{schema}"
        );
    }
}

#[tokio::test]
async fn background_jobs_and_aliases_need_a_store_and_say_so() {
    let router = app(AppState::new(config()));
    let mut req = post_form(
        "/v1/render",
        &[("template", Some("t.txt"), "Hi"), ("data", None, "{}")],
    );
    req.headers_mut()
        .insert("prefer", "respond-async".parse().unwrap());
    let res = router.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::NOT_IMPLEMENTED);
    let body = text(res).await;
    assert!(body.contains("store_not_configured"), "{body}");

    for (method, path) in [
        ("GET", "/v1/jobs/01966f3e-7c1a-7d3c-9a44-1d2f5a6b7c8d"),
        ("GET", "/v1/aliases"),
        ("GET", "/v1/aliases/invoice"),
        ("GET", "/v1/templates/invoice/variables"),
    ] {
        let res = router
            .clone()
            .oneshot(
                Request::builder()
                    .method(method)
                    .uri(path)
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::NOT_IMPLEMENTED, "{method} {path}");
    }

    // Without the preference, the same request renders as it always did.
    let res = router
        .oneshot(post_form(
            "/v1/render",
            &[("template", Some("t.txt"), "Hi"), ("data", None, "{}")],
        ))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
}

#[tokio::test]
async fn a_json_body_without_a_store_can_still_use_a_template_hash() {
    let router = app(AppState::new(config()));
    let res = router
        .clone()
        .oneshot(post_form(
            "/v1/render",
            &[
                ("template", Some("hash.txt"), "Hi {{ name }}"),
                ("data", None, r#"{"name":"A"}"#),
            ],
        ))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let hash = rusticdoc_core::template::template_hash(b"Hi {{ name }}");
    let res = router
        .clone()
        .oneshot(
            Request::post("/v1/render")
                .header(header::CONTENT_TYPE, "application/json; charset=utf-8")
                .body(Body::from(
                    serde_json::json!({ "templateHash": hash, "data": { "name": "B" } })
                        .to_string(),
                ))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    assert_eq!(text(res).await, "Hi B");
    // A templateId needs a store.
    let res = router
        .oneshot(
            Request::post("/v1/render")
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(r#"{"templateId":"invoice"}"#))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::NOT_IMPLEMENTED);
}

#[tokio::test]
async fn undefined_values_can_print_as_nothing() {
    let template = (
        "template",
        Some("letter.txt"),
        "Dear {{ customer.name }}{{ missing.deeper }}.",
    );
    let data = ("data", None, r#"{"customer":{}}"#);
    let strict = app(AppState::new(config()))
        .oneshot(post_form("/v1/render", &[template, data]))
        .await
        .unwrap();
    assert_eq!(strict.status(), StatusCode::UNPROCESSABLE_ENTITY);
    let lenient = app(AppState::new(config()))
        .oneshot(post_form(
            "/v1/render",
            &[template, data, ("undefinedAsEmpty", None, "true")],
        ))
        .await
        .unwrap();
    assert_eq!(lenient.status(), StatusCode::OK);
    assert_eq!(text(lenient).await, "Dear .");
}

#[tokio::test]
async fn keep_names_only_what_rendering_takes_out() {
    let template = ("template", Some("letter.txt"), "Hello");
    let res = app(AppState::new(config()))
        .oneshot(post_form(
            "/v1/render",
            &[template, ("keep", None, "macros, bogus")],
        ))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::BAD_REQUEST);
    assert!(text(res).await.contains("'bogus'"));
    let res = app(AppState::new(config()))
        .oneshot(post_form(
            "/v1/render",
            &[
                template,
                ("keep", None, "macros,objects,externalLinks,privateLinks"),
            ],
        ))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
}

#[tokio::test]
async fn language_fields_format_and_translate_in_multipart() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(
        dir.path().join("fr.json"),
        r#"{"due": "Échéance", "total": "Total (serveur)"}"#,
    )
    .unwrap();
    let state = AppState::new(Config {
        translations_dir: Some(dir.path().to_path_buf()),
        ..config()
    });
    let template = r#"{% settings t.total="Total" %}{{ "total" | t }}|{{ "due" | t }}|{{ 1500 | currency }}|{{ 1234.5 | number }}|{{ when | date("%d %B %H:%M") }}"#;
    let res = app(state.clone())
        .oneshot(post_form(
            "/v1/render",
            &[
                ("template", Some("t.txt"), template),
                ("data", None, r#"{"when":"2026-07-01T10:00:00Z"}"#),
                ("lang", None, "FR_ca"),
                ("currency", None, "EUR"),
                ("timezone", None, "America/Toronto"),
                ("translations", None, r#"{"fr-CA": {"total": "Montant"}}"#),
            ],
        ))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    assert_eq!(
        text(res).await,
        "Montant|Échéance|1\u{a0}500,00\u{a0}€|1\u{a0}234,5|01 juillet 06:00"
    );

    // Without the fields, the same template prints as it always has.
    let res = app(state.clone())
        .oneshot(post_form(
            "/v1/render",
            &[
                ("template", Some("t.txt"), template),
                ("data", None, r#"{"when":"2026-07-01T10:00:00Z"}"#),
            ],
        ))
        .await
        .unwrap();
    assert_eq!(text(res).await, "Total|due|1,500.00|1,234.5|01 July 10:00");

    let long = "X".repeat(20);
    for (field, value, wanted) in [
        ("lang", "French!", "'lang'"),
        ("timezone", "Mars/Olympus", "'timezone'"),
        ("currency", long.as_str(), "'currency'"),
        ("translations", r#"{"fr": {"a": 1}}"#, "'translations.fr'"),
        ("translations", r#"["fr"]"#, "'translations'"),
        ("translations", "{", "'translations'"),
    ] {
        let res = app(state.clone())
            .oneshot(post_form(
                "/v1/render",
                &[("template", Some("t.txt"), "x"), (field, None, value)],
            ))
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::BAD_REQUEST, "{field}={value}");
        let body = text(res).await;
        assert!(body.contains(wanted), "{field}: {body}");
    }
}

#[tokio::test]
async fn validation_and_batches_take_the_language_fields() {
    let state = AppState::new(config());
    let res = app(state.clone())
        .oneshot(post_form(
            "/v1/templates/validate",
            &[
                (
                    "template",
                    Some("t.txt"),
                    r#"{{ "total" | t }} {{ "due" | t }}"#,
                ),
                ("lang", None, "de-CH"),
                ("translations", None, r#"{"de": {"total": "Summe"}}"#),
            ],
        ))
        .await
        .unwrap();
    let body: serde_json::Value = serde_json::from_str(&text(res).await).unwrap();
    assert_eq!(body["ok"], true, "{body}");
    let warnings: Vec<&str> = body["diagnostics"]
        .as_array()
        .unwrap()
        .iter()
        .map(|d| d["message"].as_str().unwrap())
        .collect();
    assert_eq!(warnings.len(), 1, "{body}");
    assert!(
        warnings[0].contains("no de-ch translation for \"due\""),
        "{body}"
    );

    let res = app(state)
        .oneshot(post_form(
            "/v1/render/batch",
            &[
                ("template", Some("t.txt"), "{{ item.n | number(2) }}"),
                ("data", None, r#"{"items":[{"n":1234.5}]}"#),
                ("splitBy", None, "items"),
                ("batchName", None, "{{ \"file\" | t }}"),
                ("lang", None, "de"),
                ("translations", None, r#"{"de": {"file": "Datei"}}"#),
            ],
        ))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let zip = res.into_body().collect().await.unwrap().to_bytes();
    let mut archive = zip::ZipArchive::new(std::io::Cursor::new(zip.to_vec())).unwrap();
    let mut entry = archive.by_index(0).unwrap();
    assert_eq!(entry.name().unwrap(), "Datei.txt");
    let mut content = String::new();
    std::io::Read::read_to_string(&mut entry, &mut content).unwrap();
    assert_eq!(content, "1.234,50");
}

#[tokio::test]
async fn pdf_form_tags_translate_and_format() {
    use lopdf::{Document as Pdf, Object, Stream, dictionary};
    // A text field whose default value is a tag.
    let mut pdf = Pdf::with_version("1.7");
    let pages_id = pdf.new_object_id();
    let font_id = pdf.add_object(
        dictionary! {"Type" => "Font", "Subtype" => "Type1", "BaseFont" => "Helvetica"},
    );
    let content_id = pdf.add_object(Stream::new(dictionary! {}, b"".to_vec()));
    let page_id = pdf.new_object_id();
    let field_id = pdf.add_object(dictionary! {
        "Type" => "Annot", "Subtype" => "Widget", "FT" => "Tx", "T" => Object::string_literal("label"),
        "DV" => Object::string_literal("{{ \"total\" | t }} {{ amount | currency }} {{ day | date(\"%d %B\") }}"),
        "Rect" => vec![72.into(), 600.into(), 400.into(), 620.into()], "P" => page_id,
        "DA" => Object::string_literal("/Helv 10 Tf 0 g"), "F" => 4
    });
    pdf.objects.insert(page_id, Object::Dictionary(dictionary! {
        "Type" => "Page", "Parent" => pages_id, "Contents" => content_id,
        "MediaBox" => vec![0.into(), 0.into(), 612.into(), 792.into()], "Annots" => vec![field_id.into()]
    }));
    pdf.objects.insert(
        pages_id,
        Object::Dictionary(
            dictionary! {"Type" => "Pages", "Kids" => vec![page_id.into()], "Count" => 1},
        ),
    );
    let catalog_id = pdf.add_object(dictionary! {
        "Type" => "Catalog", "Pages" => pages_id,
        "AcroForm" => dictionary! {"Fields" => vec![field_id.into()], "DR" => dictionary! {"Font" => dictionary! {"Helv" => font_id}}}
    });
    pdf.trailer.set("Root", catalog_id);
    let mut bytes = Vec::new();
    pdf.save_to(&mut bytes).unwrap();

    let res = app(AppState::new(config()))
        .oneshot(post_binary(
            "/v1/render",
            &[
                ("template", Some("form.pdf"), bytes),
                (
                    "data",
                    None,
                    br#"{"amount": 1500, "day": "2026-05-01"}"#.to_vec(),
                ),
                ("lang", None, b"de".to_vec()),
                ("currency", None, b"EUR".to_vec()),
                (
                    "translations",
                    None,
                    br#"{"de": {"total": "Summe"}}"#.to_vec(),
                ),
            ],
        ))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let filled = Pdf::load_mem(&bytes_of(res).await).unwrap();
    let field = filled.get_object(field_id).unwrap().as_dict().unwrap();
    let value = field.get(b"V").unwrap().as_str().unwrap();
    // The no-break spaces and the euro sign need UTF-16.
    let units: Vec<u16> = value[2..]
        .chunks(2)
        .map(|c| u16::from_be_bytes([c[0], c[1]]))
        .collect();
    let value = String::from_utf16(&units).unwrap();
    assert!(value.starts_with("Summe 1.500,00\u{a0}€"), "{value}");
    assert!(value.contains("01 Mai"), "{value}");
}

/// The smallest font the parsers accept, with `family` in its name table. It
/// draws nothing, which validation doesn't need.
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

fn zip_of(entries: &[(&str, &[u8])]) -> Vec<u8> {
    use std::io::Write;
    let mut zip = zip::ZipWriter::new(std::io::Cursor::new(Vec::new()));
    for (name, content) in entries {
        zip.start_file(*name, zip::write::SimpleFileOptions::default())
            .unwrap();
        zip.write_all(content).unwrap();
    }
    zip.finish().unwrap().into_inner()
}

fn sha256(bytes: &[u8]) -> String {
    rusticdoc_core::template::template_hash(bytes)
}

type Parts<'a> = Vec<(&'a str, Option<&'a str>, Vec<u8>)>;

/// Validates a DOCX set in `font`, with `extra` parts, and answers the status
/// and the body.
async fn validate_in(
    router: &Router,
    font: &str,
    extra: Parts<'_>,
) -> (StatusCode, serde_json::Value) {
    let mut parts: Parts<'_> = vec![
        ("template", Some("letter.docx"), docx_in(font)),
        ("data", None, br#"{"name":"Ada"}"#.to_vec()),
    ];
    parts.extend(extra);
    let res = router
        .clone()
        .oneshot(post_binary("/v1/templates/validate", &parts))
        .await
        .unwrap();
    let status = res.status();
    (
        status,
        serde_json::from_slice(&bytes_of(res).await).unwrap_or_default(),
    )
}

fn warnings(report: &serde_json::Value) -> Vec<String> {
    report["diagnostics"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|d| d["severity"] == "warning")
        .map(|d| d["message"].as_str().unwrap().to_string())
        .collect()
}

#[tokio::test]
async fn a_font_library_counts_as_loaded_and_is_recalled_by_its_hash() {
    let router = app(AppState::new(config()));
    let zip = zip_of(&[
        ("fonts/BrandSans-Regular.ttf", &minimal_font("Brand Sans")),
        ("OFL.txt", b"licence"),
    ]);
    let hash = sha256(&zip);
    let (_, without) = validate_in(&router, "Brand Sans", vec![]).await;
    assert_eq!(without["missing_fonts"], serde_json::json!(["Brand Sans"]));
    assert_eq!(warnings(&without).len(), 1, "{without}");

    // Unknown before it is sent.
    let by_hash = || vec![("fontLibraryHash", None, hash.clone().into_bytes())];
    let (status, body) = validate_in(&router, "Brand Sans", by_hash()).await;
    assert_eq!(status, StatusCode::NOT_FOUND, "{body}");
    assert_eq!(body["error"], "font_library_not_cached");

    let sent = vec![("fontLibrary", Some("fonts.zip"), zip.clone())];
    for extra in [sent, by_hash()] {
        let (status, report) = validate_in(&router, "Brand Sans", extra).await;
        assert_eq!(status, StatusCode::OK, "{report}");
        assert_eq!(report["missing_fonts"], serde_json::json!([]), "{report}");
        assert_eq!(
            report["font_substitutes"],
            serde_json::json!([]),
            "{report}"
        );
        assert!(warnings(&report).is_empty(), "{report}");
    }
    // A font the library lacks is still reported.
    let (_, other) = validate_in(&router, "Other Grotesque", by_hash()).await;
    assert_eq!(
        other["missing_fonts"],
        serde_json::json!(["Other Grotesque"])
    );
    // It belongs to the request: the service's own list doesn't gain it.
    let (_, again) = validate_in(&router, "Brand Sans", vec![]).await;
    assert_eq!(again["missing_fonts"], serde_json::json!(["Brand Sans"]));

    // In a JSON body the hash is read before the template is looked for.
    let json = |hash: &str| {
        Request::post("/v1/render")
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(
                serde_json::json!({"templateId": "letter", "fontLibraryHash": hash}).to_string(),
            ))
            .unwrap()
    };
    let res = router.clone().oneshot(json(&"0".repeat(64))).await.unwrap();
    assert_eq!(res.status(), StatusCode::NOT_FOUND);
    assert!(text(res).await.contains("font_library_not_cached"));
    let res = router.clone().oneshot(json(&hash)).await.unwrap();
    assert_eq!(
        res.status(),
        StatusCode::NOT_IMPLEMENTED,
        "no store for the template"
    );
    let file = serde_json::json!({"templateId": "letter", "fontLibrary": "fonts.zip"});
    let res = router
        .clone()
        .oneshot(
            Request::post("/v1/render")
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(file.to_string()))
                .unwrap(),
        )
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::BAD_REQUEST);

    // Previews read it as well, before anything is drawn.
    let preview = app(AppState::new(Config {
        pdftoppm_bin: Some("/nonexistent/pdftoppm".into()),
        ..config()
    }));
    let draft = |extra: Parts<'static>| {
        let mut parts: Parts<'static> = vec![("template", Some("t.html"), b"<p>x</p>".to_vec())];
        parts.extend(extra);
        post_binary("/v1/templates/preview", &parts)
    };
    let res = preview
        .clone()
        .oneshot(draft(vec![("fontLibraryHash", None, b"00".to_vec())]))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::NOT_FOUND);
    let res = preview
        .clone()
        .oneshot(draft(vec![("fontLibrary", Some("fonts.zip"), zip.clone())]))
        .await
        .unwrap();
    assert_ne!(res.status(), StatusCode::NOT_FOUND);
    assert_ne!(res.status(), StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn a_font_library_that_is_wrong_or_too_big_is_refused() {
    let router = app(AppState::new(Config {
        body_limit: 64 * 1024,
        ..config()
    }));
    let font = minimal_font("Brand Sans");
    let zip = zip_of(&[("a.ttf", &font)]);
    let many: Vec<(String, Vec<u8>)> = (0..=200)
        .map(|i| (format!("f{i}.ttf"), minimal_font(&format!("Brand {i}"))))
        .collect();
    let many: Vec<(&str, &[u8])> = many
        .iter()
        .map(|(n, b)| (n.as_str(), b.as_slice()))
        .collect();
    let many = zip_of(&many);
    assert!(many.len() < 64 * 1024, "{}", many.len());
    let file = |zip: &[u8]| ("fontLibrary", Some("fonts.zip"), zip.to_vec());
    for (extra, why) in [
        (
            vec![file(&zip_of(&[
                ("OFL.txt", b"licence"),
                ("a.woff2", b"wOF2"),
            ]))],
            "no TTF, OTF or TTC",
        ),
        (
            vec![file(&zip_of(&[("a.ttf", &font), ("b.otf", b"not a font")]))],
            "not a font that can be read",
        ),
        (
            vec![("fontLibrary", Some("a.ttf"), font.clone())],
            "is not a ZIP",
        ),
        (vec![file(&many)], "more than 200 fonts"),
        (
            vec![("fontLibrary", None, b"fonts.zip".to_vec())],
            "is a file",
        ),
        (vec![file(&zip), file(&zip)], "one 'fontLibrary'"),
        (
            vec![
                file(&zip),
                ("fontLibraryHash", None, sha256(&zip).into_bytes()),
            ],
            "one 'fontLibrary'",
        ),
        (
            vec![file(&zip), ("fonts", Some("b.ttf"), font.clone())],
            "not both",
        ),
    ] {
        let (status, body) = validate_in(&router, "Brand Sans", extra).await;
        assert_eq!(status, StatusCode::BAD_REQUEST, "{why}: {body}");
        assert_eq!(body["error"], "invalid_request", "{why}: {body}");
        assert!(
            body["message"].as_str().unwrap().contains(why),
            "{why}: {body}"
        );
    }
    // Past the body limit, the request goes no further, as with any form.
    // Bytes that don't compress, so the ZIP is as large as they are.
    let mut seed = 0x2545_f491_u32;
    let noise: Vec<u8> = (0..96 * 1024)
        .map(|_| {
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            seed as u8
        })
        .collect();
    let big = zip_of(&[("a.ttf", &[font.clone(), noise].concat())]);
    let (status, body) = validate_in(&router, "Brand Sans", vec![file(&big)]).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert!(
        body["message"]
            .as_str()
            .unwrap()
            .contains("payload is too large"),
        "{body}"
    );
}

#[tokio::test]
async fn font_libraries_stay_within_their_disk() {
    // Room for two libraries of one small font each, not three.
    let router = app(AppState::new(Config {
        max_font_library_space: 20 * 1024,
        ..config()
    }));
    let zips: Vec<Vec<u8>> = (0..3)
        .map(|i| zip_of(&[("a.ttf", &minimal_font(&format!("Brand {i}")))]))
        .collect();
    for zip in &zips {
        let extra = vec![("fontLibrary", Some("fonts.zip"), zip.clone())];
        assert_eq!(
            validate_in(&router, "Brand 0", extra).await.0,
            StatusCode::OK
        );
    }
    let held = |i: usize| {
        let router = router.clone();
        let hash = sha256(&zips[i]);
        async move {
            validate_in(
                &router,
                "Brand 0",
                vec![("fontLibraryHash", None, hash.into_bytes())],
            )
            .await
            .0
        }
    };
    // The one used longest ago made room.
    assert_eq!(held(0).await, StatusCode::NOT_FOUND);
    assert_eq!(held(1).await, StatusCode::OK);
    assert_eq!(held(2).await, StatusCode::OK);
    // One that can never fit is refused for what it is.
    let big = zip_of(&[("a.ttf", &[minimal_font("Big"), vec![0; 24 * 1024]].concat())]);
    let (status, body) = validate_in(
        &router,
        "Big",
        vec![("fontLibrary", Some("fonts.zip"), big)],
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert!(
        body["message"].as_str().unwrap().contains("bytes of disk"),
        "{body}"
    );
}

/// A monospaced face on this machine, renamed `family`, as a font a request
/// could bring; `None` where no known one is installed.
fn some_face_renamed(family: &str) -> Option<Vec<u8>> {
    const KNOWN: &[&str] = &[
        "DejaVu Sans Mono",
        "Liberation Mono",
        "Noto Sans Mono",
        "Menlo",
        "Courier New",
    ];
    fn walk(dir: &std::path::Path, depth: u32, out: &mut Vec<std::path::PathBuf>) {
        let Ok(entries) = std::fs::read_dir(dir) else {
            return;
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() && depth < 4 {
                walk(&path, depth + 1, out);
            } else if path
                .extension()
                .and_then(|e| e.to_str())
                .is_some_and(|e| ["ttf", "ttc"].contains(&e.to_ascii_lowercase().as_str()))
            {
                out.push(path);
            }
        }
    }
    let mut files = Vec::new();
    for dir in [
        "/usr/share/fonts",
        "/System/Library/Fonts",
        "/Library/Fonts",
    ] {
        walk(std::path::Path::new(dir), 0, &mut files);
    }
    files.sort();
    for wanted in KNOWN {
        for path in &files {
            let Ok(bytes) = std::fs::read(path) else {
                continue;
            };
            let Some(faces) = rusticdoc_core::fonts::faces_of(&bytes) else {
                continue;
            };
            if let Some(index) = faces
                .iter()
                .position(|f| f.family == *wanted && f.weight == 400 && f.style == "normal")
            {
                return rusticdoc_core::sfnt::renamed(&bytes, index as u32, family);
            }
        }
    }
    None
}

#[tokio::test]
async fn html_pages_are_drawn_in_their_requests_font_library() {
    let Some(font) = some_face_renamed("Brand Grotesk") else {
        eprintln!("no known monospaced font on this machine; skipped");
        return;
    };
    let router = app(AppState::new(config()));
    let zip = zip_of(&[("brand.ttf", &font)]);
    let hash = sha256(&zip);
    let page = b"<p style=\"font: 14pt 'Brand Grotesk'\">Hamburgefonstiv {{ n }}</p>".to_vec();
    let fonts_in =
        |pdf: &[u8]| rusticdoc_core::fonts::font_names_of(&lopdf::Document::load_mem(pdf).unwrap());
    let convert = |extra: Parts<'static>| {
        let router = router.clone();
        let page = page.clone();
        async move {
            let mut parts: Parts<'static> = vec![("files", Some("p.html"), page)];
            parts.extend(extra);
            let res = router
                .oneshot(post_binary("/v1/convert", &parts))
                .await
                .unwrap();
            assert_eq!(res.status(), StatusCode::OK);
            bytes_of(res).await
        }
    };
    let without = fonts_in(&convert(vec![]).await);
    let with = fonts_in(&convert(vec![("fontLibrary", Some("fonts.zip"), zip.clone())]).await);
    let brand: Vec<&String> = with.iter().filter(|f| !without.contains(f)).collect();
    assert!(!brand.is_empty(), "with {with:?}, without {without:?}");
    // Sent once, named by its hash after, on render and batch too.
    let render = vec![
        ("template", Some("t.html"), page.clone()),
        ("data", None, br#"{"n": 1, "rows": [1, 2]}"#.to_vec()),
        ("steps", None, b"convert".to_vec()),
        ("fontLibraryHash", None, hash.clone().into_bytes()),
    ];
    let res = router
        .clone()
        .oneshot(post_binary("/v1/render", &render))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    assert!(fonts_in(&bytes_of(res).await).contains(brand[0]));
    let mut batch = render.clone();
    batch.push(("splitBy", None, b"rows".to_vec()));
    let res = router
        .clone()
        .oneshot(post_binary("/v1/render/batch", &batch))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let mut zip = zip::ZipArchive::new(std::io::Cursor::new(bytes_of(res).await)).unwrap();
    assert_eq!(zip.len(), 2);
    for i in 0..2 {
        let mut pdf = Vec::new();
        std::io::Read::read_to_end(&mut zip.by_index(i).unwrap(), &mut pdf).unwrap();
        assert!(fonts_in(&pdf).contains(brand[0]), "document {i}");
    }
    // An asset library can come in the same request.
    let assets = zip_of(&[("brand/page.css", b"p { color: #1f4e79 }")]);
    let both = convert(vec![
        ("fontLibraryHash", None, hash.into_bytes()),
        ("assetLibrary", Some("assets.zip"), assets),
    ])
    .await;
    assert!(fonts_in(&both).contains(brand[0]));
}

/// Validates a text template that names a font library by hash, as `scope`.
async fn recall_fonts_as(router: &Router, hash: &str, scope: Option<&str>) -> StatusCode {
    let mut req = post_binary(
        "/v1/templates/validate",
        &[
            ("template", Some("t.txt"), b"x".to_vec()),
            ("fontLibraryHash", None, hash.as_bytes().to_vec()),
        ],
    );
    if let Some(scope) = scope {
        req.headers_mut()
            .insert("x-library-scope", scope.parse().unwrap());
    }
    router.clone().oneshot(req).await.unwrap().status()
}

#[tokio::test]
async fn libraries_are_kept_apart_by_the_scope_a_request_names() {
    let router = app(AppState::new(config()));
    let zip = zip_of(&[("BrandSans-Regular.ttf", &minimal_font("Brand Sans"))]);
    let hash = sha256(&zip);

    // Sent under one name.
    let mut req = post_binary(
        "/v1/templates/validate",
        &[
            ("template", Some("t.txt"), b"x".to_vec()),
            ("fontLibrary", Some("fonts.zip"), zip.clone()),
        ],
    );
    req.headers_mut()
        .insert("x-library-scope", "org_a".parse().unwrap());
    let res = router.clone().oneshot(req).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK, "{}", text(res).await);

    // Recalled under that name, and under no other, whoever knows the hash.
    assert_eq!(
        recall_fonts_as(&router, &hash, Some("org_a")).await,
        StatusCode::OK
    );
    assert_eq!(
        recall_fonts_as(&router, &hash, Some("org_b")).await,
        StatusCode::NOT_FOUND
    );
    assert_eq!(
        recall_fonts_as(&router, &hash, None).await,
        StatusCode::NOT_FOUND
    );

    // And one sent with no name is not recalled under a name.
    let other = zip_of(&[("Other-Regular.ttf", &minimal_font("Other"))]);
    let res = router
        .clone()
        .oneshot(post_binary(
            "/v1/templates/validate",
            &[
                ("template", Some("t.txt"), b"x".to_vec()),
                ("fontLibrary", Some("fonts.zip"), other.clone()),
            ],
        ))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let other = sha256(&other);
    assert_eq!(recall_fonts_as(&router, &other, None).await, StatusCode::OK);
    assert_eq!(
        recall_fonts_as(&router, &other, Some("org_a")).await,
        StatusCode::NOT_FOUND
    );

    // A name that is not one is refused, never read as no name.
    for wrong in ["a b", "a:b", "a/b", ""] {
        assert_eq!(
            recall_fonts_as(&router, &other, Some(wrong)).await,
            StatusCode::BAD_REQUEST,
            "{wrong:?}"
        );
    }
}

#[tokio::test]
async fn a_zip_says_how_many_pages_each_of_its_files_has() {
    use rusticdoc_core::pdfops::fixtures;
    let router = app(AppState::new(config()));
    let res = router
        .clone()
        .oneshot(post_binary(
            "/v1/pdf/split",
            &[
                ("files", Some("in.pdf"), fixtures::pages(5)),
                ("splitMode", None, b"intervals".to_vec()),
                ("splitSpan", None, b"2".to_vec()),
            ],
        ))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK, "{}", text(res).await);
    assert_eq!(res.headers()[header::CONTENT_TYPE], "application/zip");
    assert_eq!(res.headers()["x-page-counts"], "2,2,1");
    assert!(res.headers().get("x-page-count").is_none());
    // In the order the archive lists them.
    let bytes = bytes_of(res).await;
    let mut archive = zip::ZipArchive::new(std::io::Cursor::new(bytes)).unwrap();
    let pages: Vec<usize> = (0..archive.len())
        .map(|i| {
            let mut pdf = Vec::new();
            std::io::Read::read_to_end(&mut archive.by_index(i).unwrap(), &mut pdf).unwrap();
            lopdf::Document::load_mem(&pdf).unwrap().get_pages().len()
        })
        .collect();
    assert_eq!(pages, [2, 2, 1]);

    // Files with no pages to count are a 0 each, so the list still has one
    // number for every file.
    let res = router
        .clone()
        .oneshot(post_form(
            "/v1/render/batch",
            &[
                ("template", Some("slip.txt"), "{{ item }}"),
                ("data", None, r#"{"names":["a","b","c"]}"#),
                ("splitBy", None, "names"),
            ],
        ))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK, "{}", text(res).await);
    assert_eq!(res.headers()["x-page-counts"], "0,0,0");

    // One file is not a list.
    let res = router
        .oneshot(post_binary(
            "/v1/pdf/merge",
            &[
                ("files", Some("a.pdf"), fixtures::pages(3)),
                ("files", Some("b.pdf"), fixtures::pages(2)),
            ],
        ))
        .await
        .unwrap();
    assert_eq!(res.headers()["x-page-count"], "5");
    assert!(res.headers().get("x-page-counts").is_none());
}

#[tokio::test]
async fn a_preview_is_marked_when_the_request_asks() {
    let c = config();
    if c.pdftoppm_bin.is_none() {
        eprintln!("skipped: no pdftoppm here");
        return;
    }
    let router = app(AppState::new(c));
    let preview = |mark: Option<&'static str>| {
        let mut req = post_form(
            "/v1/templates/preview",
            &[
                ("template", Some("page.html"), "<h1>Hello {{ name }}</h1>"),
                ("data", None, r#"{"name":"Ada"}"#),
                ("width", None, "300"),
            ],
        );
        if let Some(mark) = mark {
            req.headers_mut()
                .insert("x-preview-mark", mark.parse().unwrap());
        }
        router.clone().oneshot(req)
    };
    let plain = preview(None).await.unwrap();
    assert_eq!(plain.status(), StatusCode::OK);
    let plain = bytes_of(plain).await;

    let marked = preview(Some("TEST PREVIEW")).await.unwrap();
    assert_eq!(marked.status(), StatusCode::OK, "{}", text(marked).await);
    assert_eq!(marked.headers()[header::CONTENT_TYPE], "image/png");
    assert_eq!(marked.headers()["x-page-count"], "1");
    let marked = bytes_of(marked).await;
    assert!(marked.starts_with(b"\x89PNG"));
    // The same page, with the text drawn over it.
    assert_ne!(marked, plain);
    assert_eq!(bytes_of(preview(None).await.unwrap()).await, plain);

    // A mark that cannot be drawn is refused: the page is not sent without it.
    let long: &'static str = Box::leak("x".repeat(65).into_boxed_str());
    for wrong in ["", long] {
        let res = preview(Some(wrong)).await.unwrap();
        assert_eq!(res.status(), StatusCode::BAD_REQUEST, "{wrong:?}");
    }
}

/// `X-Preview-Mark-Opacity` says how strongly the mark is drawn. A faint one
/// is still a mark, and a value that is no strength at all is refused.
#[tokio::test]
async fn a_preview_mark_is_as_faint_as_the_request_asks() {
    let c = config();
    if c.pdftoppm_bin.is_none() {
        eprintln!("skipped: no pdftoppm here");
        return;
    }
    let router = app(AppState::new(c));
    let preview = |mark: bool, opacity: Option<&'static str>| {
        let mut req = post_form(
            "/v1/templates/preview",
            &[
                ("template", Some("page.html"), "<h1>Hello {{ name }}</h1>"),
                ("data", None, r#"{"name":"Ada"}"#),
                ("width", None, "300"),
            ],
        );
        if mark {
            req.headers_mut()
                .insert("x-preview-mark", "TEST PREVIEW".parse().unwrap());
        }
        if let Some(opacity) = opacity {
            req.headers_mut()
                .insert("x-preview-mark-opacity", opacity.parse().unwrap());
        }
        router.clone().oneshot(req)
    };
    let picture = |mark: bool, opacity: Option<&'static str>| {
        let asked = preview(mark, opacity);
        async move {
            let res = asked.await.unwrap();
            assert_eq!(res.status(), StatusCode::OK, "{opacity:?}");
            bytes_of(res).await
        }
    };
    let plain = picture(false, None).await;
    let usual = picture(true, None).await;
    // Unsaid, it is what it was before the header.
    assert_eq!(picture(true, Some("0.4")).await, usual);
    // Fainter is another picture, and still not the unmarked page.
    let faint = picture(true, Some("0.1")).await;
    assert_ne!(faint, usual);
    assert_ne!(faint, plain);
    assert_ne!(picture(true, Some("1")).await, usual);
    // The faintest there is still draws something.
    assert_ne!(picture(true, Some("0.05")).await, plain);
    // With no mark to draw there is nothing for it to change.
    assert_eq!(picture(false, Some("0.1")).await, plain);

    // Not a strength: refused, with a mark or without, never drawn at a guess.
    for wrong in [
        "", "0", "0.01", "1.5", "-0.2", "faint", "1e-1", "nan", "inf", "0.2,0.9",
    ] {
        for mark in [true, false] {
            let res = preview(mark, Some(wrong)).await.unwrap();
            assert_eq!(res.status(), StatusCode::BAD_REQUEST, "{wrong:?}");
        }
    }
}

/// A PNG's width and height, and its pixels as rows of bytes.
fn png_rows(bytes: &[u8]) -> (u32, u32, Vec<Vec<u8>>) {
    let mut reader = png::Decoder::new(std::io::Cursor::new(bytes))
        .read_info()
        .unwrap();
    let mut pixels = vec![0; reader.output_buffer_size().unwrap()];
    let info = reader.next_frame(&mut pixels).unwrap();
    let rows = pixels[..info.buffer_size()]
        .chunks(info.line_size)
        .map(<[u8]>::to_vec)
        .collect();
    (info.width, info.height, rows)
}

/// A template can make its page any height. One line across the middle
/// would leave the top of a very tall one a whole page with no mark on it,
/// so such a page has the mark in every stretch of its height.
#[tokio::test]
async fn a_tall_page_is_marked_all_the_way_down() {
    let c = config();
    if c.pdftoppm_bin.is_none() {
        eprintln!("skipped: no pdftoppm here");
        return;
    }
    let router = app(AppState::new(c));
    let preview = |size: &'static str, mark: bool| {
        let page: &'static str = Box::leak(
            format!("<style>@page {{ size: {size}; margin: 10mm }}</style><p>Hello</p>")
                .into_boxed_str(),
        );
        let mut req = post_form(
            "/v1/templates/preview",
            &[
                ("template", Some("page.html"), page),
                ("width", None, "300"),
            ],
        );
        if mark {
            req.headers_mut()
                .insert("x-preview-mark", "TEST PREVIEW".parse().unwrap());
        }
        let router = router.clone();
        async move {
            let res = router.oneshot(req).await.unwrap();
            assert_eq!(res.status(), StatusCode::OK, "{size}");
            bytes_of(res).await
        }
    };
    // The rows of the picture the mark changed, as shares of its height.
    let marked_at = |size: &'static str| {
        let (plain, marked) = (preview(size, false), preview(size, true));
        async move {
            let (_, height, plain) = png_rows(&plain.await);
            let (_, _, marked) = png_rows(&marked.await);
            assert_eq!(plain.len(), marked.len());
            plain
                .iter()
                .zip(&marked)
                .enumerate()
                .filter(|(_, (a, b))| a != b)
                .map(|(row, _)| row as f32 / height as f32)
                .collect::<Vec<f32>>()
        }
    };

    // An ordinary page: the one line across its middle, as before.
    let a4 = marked_at("210mm 297mm").await;
    assert!(!a4.is_empty());
    assert!(a4.iter().all(|at| (0.25..0.75).contains(at)), "{a4:?}");

    // 210 mm by 800 mm. No stretch as tall as an A4 page (0.37 of this one)
    // is left bare: from the top, between any two marked rows, to the bottom.
    let tall = marked_at("210mm 800mm").await;
    let mut edges = vec![0.0];
    edges.extend(&tall);
    edges.push(1.0);
    let widest = edges.windows(2).map(|w| w[1] - w[0]).fold(0.0, f32::max);
    assert!(widest < 0.3, "a bare stretch of {widest} of the page");
    for third in [0.0..0.34, 0.34..0.67, 0.67..1.0] {
        assert!(tall.iter().any(|at| third.contains(at)), "{third:?}");
    }
}

/// `X-Preview-Max-Dpi` is a ceiling on how sharp a preview is, whatever the
/// form asks for. A request past it is drawn at the ceiling, not refused.
#[tokio::test]
async fn a_preview_is_no_sharper_than_the_request_allows() {
    let c = config();
    if c.pdftoppm_bin.is_none() {
        eprintln!("skipped: no pdftoppm here");
        return;
    }
    let router = app(AppState::new(c));
    let preview =
        |size: &'static str, asked: (&'static str, &'static str), max: Option<&'static str>| {
            let page: &'static str = Box::leak(
                format!("<style>@page {{ size: {size}; margin: 5mm }}</style><p>Hello</p>")
                    .into_boxed_str(),
            );
            let mut req = post_form(
                "/v1/templates/preview",
                &[
                    ("template", Some("page.html"), page),
                    (asked.0, None, asked.1),
                ],
            );
            if let Some(max) = max {
                req.headers_mut()
                    .insert("x-preview-max-dpi", max.parse().unwrap());
            }
            router.clone().oneshot(req)
        };
    let width =
        |size: &'static str, asked: (&'static str, &'static str), max: Option<&'static str>| {
            let sent = preview(size, asked, max);
            async move {
                let res = sent.await.unwrap();
                assert_eq!(res.status(), StatusCode::OK, "{size} {asked:?} {max:?}");
                png_rows(&bytes_of(res).await).0
            }
        };
    // A receipt 80 mm wide at 800 pixels would be 254 dpi. At 120 it is 378.
    assert_eq!(width("80mm 200mm", ("width", "800"), None).await, 800);
    assert_eq!(
        width("80mm 200mm", ("width", "800"), Some("120")).await,
        378
    );
    // A4 at 800 pixels is 97 dpi, under the ceiling: as asked.
    assert_eq!(
        width("210mm 297mm", ("width", "800"), Some("120")).await,
        800
    );
    // A resolution past the ceiling is the ceiling: A4 at 120 dpi is 992 wide.
    assert_eq!(width("210mm 297mm", ("dpi", "300"), Some("120")).await, 992);
    assert_eq!(width("210mm 297mm", ("dpi", "96"), Some("120")).await, 793);

    // Not a resolution: refused, never drawn without a ceiling.
    for wrong in ["", "0", "17", "301", "96.5", "1e2", "high", "96,300"] {
        let res = preview("210mm 297mm", ("width", "300"), Some(wrong))
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::BAD_REQUEST, "{wrong:?}");
    }
}

/// A one-page PDF with an annotation of `subtype` whose appearance paints the
/// whole page black, above the page's own content.
fn covered_pdf(subtype: &str) -> Vec<u8> {
    use lopdf::{Dictionary, Object, Stream};
    let mut pdf = lopdf::Document::load_mem(&rusticdoc_core::pdfops::fixtures::pages(1)).unwrap();
    let page = *pdf.get_pages().get(&1).unwrap();
    let mut form = Dictionary::new();
    form.set("Type", "XObject");
    form.set("Subtype", "Form");
    form.set("BBox", vec![0.into(), 0.into(), 2000.into(), 2000.into()]);
    let paint = pdf.add_object(Stream::new(form, b"0 0 0 rg 0 0 2000 2000 re f".to_vec()));
    let mut appearance = Dictionary::new();
    appearance.set("N", paint);
    let mut annot = Dictionary::new();
    annot.set("Type", "Annot");
    annot.set("Subtype", subtype);
    annot.set("Rect", vec![0.into(), 0.into(), 2000.into(), 2000.into()]);
    annot.set("F", 4);
    annot.set("AP", appearance);
    if subtype == "Widget" {
        annot.set("FT", "Tx");
        annot.set("T", Object::string_literal("cover"));
    }
    let annot = pdf.add_object(annot);
    pdf.get_object_mut(page)
        .unwrap()
        .as_dict_mut()
        .unwrap()
        .set("Annots", vec![Object::Reference(annot)]);
    let mut out = Vec::new();
    pdf.save_to(&mut out).unwrap();
    out
}

#[tokio::test]
async fn an_annotation_cannot_cover_a_previews_mark() {
    let c = config();
    if c.pdftoppm_bin.is_none() {
        eprintln!("skipped: no pdftoppm here");
        return;
    }
    let router = app(AppState::new(c));
    let preview = |pdf: Vec<u8>, mark: bool| {
        let mut req = post_binary(
            "/v1/templates/preview",
            &[
                ("template", Some("page.pdf"), pdf),
                ("width", None, b"200".to_vec()),
            ],
        );
        if mark {
            req.headers_mut()
                .insert("x-preview-mark", "TEST PREVIEW".parse().unwrap());
        }
        let router = router.clone();
        async move {
            let res = router.oneshot(req).await.unwrap();
            assert_eq!(res.status(), StatusCode::OK);
            bytes_of(res).await
        }
    };
    let bare = rusticdoc_core::pdfops::fixtures::pages(1);
    let marked = preview(bare.clone(), true).await;
    assert_ne!(marked, preview(bare.clone(), false).await);

    // A note, a stamp or a shape drawn above the page: without a mark it is
    // drawn and hides the page. With one it is left out, so the mark shows as
    // it does on the bare page.
    let square = covered_pdf("Square");
    assert_ne!(
        preview(square.clone(), false).await,
        preview(bare.clone(), false).await,
        "the cover is drawn when nothing is marked"
    );
    assert_eq!(preview(square, true).await, marked);

    // A form field is part of the document, so it is drawn: into the page,
    // with the mark over it.
    let widget = covered_pdf("Widget");
    let covered = preview(widget.clone(), false).await;
    let covered_and_marked = preview(widget, true).await;
    assert_ne!(covered_and_marked, covered, "the mark is over the field");
    assert_ne!(covered_and_marked, marked, "the field is still drawn");
}

#[tokio::test]
async fn factur_x_needs_pdfa_3_and_offers_xrechnung() {
    use rusticdoc_core::pdfops::fixtures;
    let router = app(AppState::new(config()));
    let xml = b"<rsm:CrossIndustryInvoice/>".to_vec();
    let pdfa3 = String::from_utf8_lossy(&fixtures::pdfa_like())
        .replace("<pdfaid:part>2", "<pdfaid:part>3")
        .into_bytes();

    // A PDF that isn't PDF/A-3 would come out as an invoice no validator
    // accepts, so it is refused.
    let res = router
        .clone()
        .oneshot(post_binary(
            "/v1/pdf/factur-x",
            &[
                ("files", Some("in.pdf"), fixtures::pages(1)),
                ("files", Some("invoice.xml"), xml.clone()),
            ],
        ))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::BAD_REQUEST);
    assert!(text(res).await.contains("needs a PDF/A-3 document"));

    let res = router
        .clone()
        .oneshot(post_binary(
            "/v1/pdf/factur-x",
            &[
                ("files", Some("invoice.xml"), xml.clone()),
                ("files", Some("in.pdf"), pdfa3),
                ("profile", None, b"XRECHNUNG".to_vec()),
            ],
        ))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK, "{}", text(res).await);
    let out = String::from_utf8_lossy(&bytes_of(res).await).into_owned();
    assert!(out.contains("xrechnung.xml"));
    assert!(!out.contains("factur-x.xml"));

    // Steps that can't give a valid invoice are refused before any work.
    for (steps, pdfa, expected) in [
        ("pdfa,factur-x", "PDF/A-2b", "asks for PDF/A-2b"),
        (
            "factur-x,pdfa",
            "PDF/A-3b",
            "'pdfa' cannot follow 'factur-x'",
        ),
    ] {
        let res = router
            .clone()
            .oneshot(post_binary(
                "/v1/render",
                &[
                    ("template", Some("in.pdf"), fixtures::pages(1)),
                    ("steps", None, steps.as_bytes().to_vec()),
                    ("pdfa", None, pdfa.as_bytes().to_vec()),
                    ("facturxXml", Some("invoice.xml"), xml.clone()),
                ],
            ))
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::BAD_REQUEST, "{steps}");
        let body = text(res).await;
        assert!(body.contains(expected), "{steps}: {body}");
    }
}

/// The text of the file a PDF embeds under `name`.
fn embedded_file(pdf: &[u8], name: &str) -> Option<String> {
    let doc = lopdf::Document::load_mem(pdf).ok()?;
    doc.objects.values().find_map(|object| {
        let spec = object.as_dict().ok()?;
        let file = spec.get(b"UF").or_else(|_| spec.get(b"F")).ok()?;
        if file.as_str().ok()? != name.as_bytes() {
            return None;
        }
        let id = spec
            .get(b"EF")
            .ok()?
            .as_dict()
            .ok()?
            .get(b"F")
            .ok()?
            .as_reference()
            .ok()?;
        let stream = doc.get_object(id).ok()?.as_stream().ok()?;
        let bytes = stream
            .decompressed_content()
            .unwrap_or_else(|_| stream.content.clone());
        String::from_utf8(bytes).ok()
    })
}

#[tokio::test]
async fn facturx_template_is_filled_with_the_request_data() {
    use rusticdoc_core::pdfops::fixtures;
    let router = app(AppState::new(config()));
    let pdfa3 = String::from_utf8_lossy(&fixtures::pdfa_like())
        .replace("<pdfaid:part>2", "<pdfaid:part>3")
        .into_bytes();
    let template = b"<rsm:CrossIndustryInvoice><n>{{ number }}</n><s>{{ seller }}</s></rsm:CrossIndustryInvoice>".to_vec();
    let send = |fields: Vec<(&'static str, Option<&'static str>, Vec<u8>)>| {
        let mut all = vec![
            ("template", Some("in.pdf"), pdfa3.clone()),
            ("steps", None, b"factur-x".to_vec()),
        ];
        all.extend(fields);
        router.clone().oneshot(post_binary("/v1/render", &all))
    };

    // One request: the XML template is filled with the document's data,
    // escaped for XML, and embedded.
    let res = send(vec![
        (
            "data",
            None,
            br#"{"number": "INV-7", "seller": "Smith & Sons"}"#.to_vec(),
        ),
        ("facturxTemplate", Some("invoice.xml"), template.clone()),
    ])
    .await
    .unwrap();
    assert_eq!(res.status(), StatusCode::OK, "{}", text(res).await);
    let out = bytes_of(res).await;
    let embedded = embedded_file(&out, "factur-x.xml").expect("factur-x.xml is embedded");
    assert!(embedded.contains("<n>INV-7</n>"), "{embedded}");
    assert!(embedded.contains("Smith &amp; Sons"), "{embedded}");

    let res = send(vec![
        ("facturxTemplate", Some("invoice.xml"), template.clone()),
        (
            "facturxXml",
            Some("ready.xml"),
            b"<rsm:CrossIndustryInvoice/>".to_vec(),
        ),
    ])
    .await
    .unwrap();
    assert_eq!(res.status(), StatusCode::BAD_REQUEST);
    assert!(text(res).await.contains("not both"));

    let res = send(vec![(
        "facturxTemplate",
        Some("invoice.txt"),
        template.clone(),
    )])
    .await
    .unwrap();
    assert_eq!(res.status(), StatusCode::BAD_REQUEST);
    assert!(text(res).await.contains("not a .xml file"));

    let res = send(vec![(
        "facturxTemplate",
        Some("invoice.xml"),
        b"<i>{{ broken </i>".to_vec(),
    )])
    .await
    .unwrap();
    let status = res.status();
    let body = text(res).await;
    assert!(status.is_client_error(), "{status}: {body}");
    assert!(body.contains("facturxTemplate"), "{body}");
}

/// A validator in the manner of the KoSIT daemon: XML that says GOOD passes,
/// BOOM breaks it, and anything else fails with a report.
async fn stand_in_validator() -> String {
    let validator = Router::new().route(
        "/check",
        post(|body: axum::body::Bytes| async move {
            let says = |word: &[u8]| body.windows(word.len()).any(|w| w == word);
            if says(b"BOOM") {
                (StatusCode::INTERNAL_SERVER_ERROR, "broken")
            } else if says(b"GOOD") {
                (StatusCode::OK, "<report valid=\"true\"/>")
            } else {
                (
                    StatusCode::NOT_ACCEPTABLE,
                    "<report>BR-CO-15 failed</report>",
                )
            }
        }),
    );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let addr = listener.local_addr().unwrap();
    tokio::spawn(async move { axum::serve(listener, validator).await.unwrap() });
    format!("http://{addr}/check")
}

#[tokio::test]
async fn invoice_xml_is_checked_by_the_validator_the_operator_names() {
    use rusticdoc_core::pdfops::fixtures;
    let pdfa3 = String::from_utf8_lossy(&fixtures::pdfa_like())
        .replace("<pdfaid:part>2", "<pdfaid:part>3")
        .into_bytes();
    let facturx = |xml: &[u8], extra: &[(&'static str, &'static [u8])]| {
        let mut parts = vec![
            ("files", Some("in.pdf"), pdfa3.clone()),
            ("files", Some("invoice.xml"), xml.to_vec()),
        ];
        parts.extend(extra.iter().map(|(k, v)| (*k, None, v.to_vec())));
        post_binary("/v1/pdf/factur-x", &parts)
    };
    let validate = |xml: &[u8]| {
        post_binary(
            "/v1/xml/validate",
            &[("files", Some("invoice.xml"), xml.to_vec())],
        )
    };

    // No validator: a check asked for is a 400 that says why.
    let router = app(AppState::new(config()));
    let res = router.clone().oneshot(validate(b"<GOOD/>")).await.unwrap();
    assert_eq!(res.status(), StatusCode::BAD_REQUEST);
    assert!(text(res).await.contains("RUSTICDOC_EINVOICE_VALIDATOR_URL"));
    let res = router
        .clone()
        .oneshot(facturx(b"<GOOD/>", &[("validateXml", b"true")]))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::BAD_REQUEST);

    let mut c = config();
    let address = stand_in_validator().await;
    c.einvoice_validator_url = Some(format!("{address}?token=s3cret"));
    let router = app(AppState::new(c.clone()));

    let res = router.clone().oneshot(validate(b"<GOOD/>")).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let verdict: serde_json::Value = serde_json::from_str(&text(res).await).unwrap();
    assert_eq!(verdict["valid"], true);
    let res = router.clone().oneshot(validate(b"<bad/>")).await.unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    let verdict: serde_json::Value = serde_json::from_str(&text(res).await).unwrap();
    assert_eq!(verdict["valid"], false);
    assert!(verdict["report"].as_str().unwrap().contains("BR-CO-15"));

    // Asked for, a failing XML is refused with the report, and a passing one
    // is embedded.
    let res = router
        .clone()
        .oneshot(facturx(b"<bad/>", &[("validateXml", b"true")]))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::UNPROCESSABLE_ENTITY);
    let body = text(res).await;
    assert!(
        body.contains("xml_invalid") && body.contains("BR-CO-15"),
        "{body}"
    );
    let res = router
        .clone()
        .oneshot(facturx(b"<GOOD/>", &[("validateXml", b"true")]))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK, "{}", text(res).await);
    // Not asked for, nothing is checked.
    let res = router
        .clone()
        .oneshot(facturx(b"<bad/>", &[]))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK);
    // A validator that fails is a 502, not a verdict, and the answer holds
    // neither what it said nor where it is.
    let res = router
        .clone()
        .oneshot(facturx(b"<BOOM/>", &[("validateXml", b"true")]))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::BAD_GATEWAY);
    let body = text(res).await;
    assert!(body.contains("validator_failed"), "{body}");
    assert!(
        !body.contains("broken") && !body.contains("s3cret"),
        "{body}"
    );
    let mut gone = c.clone();
    let closed = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    gone.einvoice_validator_url = Some(format!(
        "http://{}/check?token=s3cret",
        closed.local_addr().unwrap()
    ));
    drop(closed);
    let res = app(AppState::new(gone))
        .oneshot(validate(b"<GOOD/>"))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::BAD_GATEWAY);
    let body = text(res).await;
    assert!(
        !body.contains("s3cret") && !body.contains("127.0.0.1"),
        "{body}"
    );

    // XML with a document type declaration, or not in UTF-8, never leaves.
    for xml in [
        &b"<!DOCTYPE i [<!ENTITY x SYSTEM \"file:///etc/passwd\">]><GOOD>&x;</GOOD>"[..],
        &b"\xff\xfe<\0G\0O\0O\0D\0/\0>\0"[..],
        // "<?xml version="1.0" encoding="IBM037"?><!DOCTYPE" in EBCDIC.
        &b"\x4c\x6f\xa7\x94\x93\x40\xa5\x85\x99\xa2\x89\x96\x95\x7e\x7f\xf1\x4b\xf0\x7f\x6f\x6e\x4c\x5a\xc4\xd6\xc3"[..],
        &b"<?xml version=\"1.0\" encoding=\"UTF-7\"?><GOOD>+ADw-!DOCTYPE</GOOD>"[..],
        &b"<?xml version='1.0' encoding='ISO-8859-1'?><GOOD/>"[..],
        &b"<?xml version=\"1.0\" encoding=UTF-8?><GOOD/>"[..],
    ] {
        let res = router.clone().oneshot(validate(xml)).await.unwrap();
        assert_eq!(res.status(), StatusCode::BAD_REQUEST, "{xml:?}");
    }
    // UTF-8, said or not, goes through.
    for xml in [
        &b"<?xml version=\"1.0\" encoding=\"utf-8\"?><GOOD/>"[..],
        &b"\xef\xbb\xbf<?xml version='1.0'?><GOOD/>"[..],
    ] {
        let res = router.clone().oneshot(validate(xml)).await.unwrap();
        assert_eq!(res.status(), StatusCode::OK, "{xml:?}");
    }
    // XML named as a PDF is not sent as one.
    let res = router
        .clone()
        .oneshot(post_binary(
            "/v1/xml/validate",
            &[(
                "files",
                Some("invoice.pdf"),
                b"<!DOCTYPE i><GOOD/>".to_vec(),
            )],
        ))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::BAD_REQUEST);

    // Required by the operator, every embedded XML is checked.
    c.einvoice_validator_required = true;
    let router = app(AppState::new(c));
    let res = router
        .clone()
        .oneshot(facturx(b"<bad/>", &[]))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::UNPROCESSABLE_ENTITY);
}

/// A UBL invoice template with one tag, enough for the `ubl` step.
const UBL_TEMPLATE: &str = r#"<?xml version="1.0" encoding="UTF-8"?>
<Invoice xmlns="urn:oasis:names:specification:ubl:schema:xsd:Invoice-2"
  xmlns:cac="urn:oasis:names:specification:ubl:schema:xsd:CommonAggregateComponents-2"
  xmlns:cbc="urn:oasis:names:specification:ubl:schema:xsd:CommonBasicComponents-2">
  <cbc:ID>{{ number }}</cbc:ID>
  <cac:AccountingSupplierParty><cac:Party/></cac:AccountingSupplierParty>
</Invoice>"#;

#[tokio::test]
async fn order_x_and_ubl_steps_take_their_xml_from_templates() {
    use rusticdoc_core::pdfops::fixtures;
    let router = app(AppState::new(config()));
    let pdfa3 = String::from_utf8_lossy(&fixtures::pdfa_like())
        .replace("<pdfaid:part>2", "<pdfaid:part>3")
        .into_bytes();

    let res = router
        .clone()
        .oneshot(post_binary(
            "/v1/render",
            &[
                ("template", Some("order.pdf"), pdfa3.clone()),
                ("steps", None, b"order-x".to_vec()),
                ("data", None, br#"{"number": "PO-7730"}"#.to_vec()),
                ("orderxTemplate", Some("order.xml"), b"<rsm:SCRDMCCBDACIOMessageStructure><n>{{ number }}</n></rsm:SCRDMCCBDACIOMessageStructure>".to_vec()),
                ("orderxDocumentType", None, b"ORDER_CHANGE".to_vec()),
            ],
        ))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK, "{}", text(res).await);
    let out = bytes_of(res).await;
    let embedded = embedded_file(&out, "order-x.xml").expect("order-x.xml is embedded");
    assert!(embedded.contains("<n>PO-7730</n>"), "{embedded}");
    assert!(String::from_utf8_lossy(&out).contains("ORDER_CHANGE"));

    // `ubl` turns the result around: the UBL document, with the PDF inside.
    let res = router
        .clone()
        .oneshot(post_binary(
            "/v1/render",
            &[
                ("template", Some("INV-7.pdf"), fixtures::pages(3)),
                ("steps", None, b"ubl".to_vec()),
                ("data", None, br#"{"number": "INV-7"}"#.to_vec()),
                (
                    "ublTemplate",
                    Some("invoice.xml"),
                    UBL_TEMPLATE.as_bytes().to_vec(),
                ),
            ],
        ))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK, "{}", text(res).await);
    assert!(
        res.headers()[header::CONTENT_TYPE]
            .to_str()
            .unwrap()
            .contains("xml")
    );
    // The pages of the PDF inside, as a PDF result would count them.
    assert_eq!(res.headers()["x-page-count"], "3");
    let ubl = text(res).await;
    assert!(
        ubl.contains("<cbc:ID>INV-7</cbc:ID><cac:Attachment>"),
        "{ubl}"
    );
    assert!(
        ubl.contains("mimeCode=\"application/pdf\" filename=\"INV-7.pdf\""),
        "{ubl}"
    );

    // Split first, and each UBL document in the ZIP counts its own PDF.
    let res = router
        .clone()
        .oneshot(post_binary(
            "/v1/render",
            &[
                ("template", Some("INV-7.pdf"), fixtures::pages(5)),
                ("steps", None, b"split,ubl".to_vec()),
                ("splitMode", None, b"intervals".to_vec()),
                ("splitSpan", None, b"2".to_vec()),
                (
                    "ublXml",
                    Some("invoice.xml"),
                    UBL_TEMPLATE.replace("{{ number }}", "INV-7").into_bytes(),
                ),
            ],
        ))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK, "{}", text(res).await);
    assert_eq!(res.headers()[header::CONTENT_TYPE], "application/zip");
    assert_eq!(res.headers()["x-page-counts"], "2,2,1");

    // A UBL invoice that already carries a PDF that can't be read can't be
    // counted: no header for one, and none for a ZIP, never a 0 that would
    // let the pages of the PDF the step attached through uncounted.
    let unreadable = UBL_TEMPLATE.replace("{{ number }}", "INV-7").replace(
        "<cac:AccountingSupplierParty>",
        r#"<cac:AdditionalDocumentReference><cbc:ID>x</cbc:ID><cac:Attachment><cbc:EmbeddedDocumentBinaryObject mimeCode="application/pdf">aGVsbG8=</cbc:EmbeddedDocumentBinaryObject></cac:Attachment></cac:AdditionalDocumentReference><cac:AccountingSupplierParty>"#,
    );
    for (steps, many) in [("ubl", false), ("split,ubl", true)] {
        let res = router
            .clone()
            .oneshot(post_binary(
                "/v1/render",
                &[
                    ("template", Some("INV-7.pdf"), fixtures::pages(5)),
                    ("steps", None, steps.as_bytes().to_vec()),
                    ("splitMode", None, b"intervals".to_vec()),
                    ("splitSpan", None, b"2".to_vec()),
                    (
                        "ublXml",
                        Some("invoice.xml"),
                        unreadable.clone().into_bytes(),
                    ),
                ],
            ))
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::OK, "{}", text(res).await);
        assert_eq!(
            res.headers()[header::CONTENT_TYPE] == "application/zip",
            many,
            "{steps}"
        );
        assert!(res.headers().get("x-page-count").is_none(), "{steps}");
        assert!(res.headers().get("x-page-counts").is_none(), "{steps}");
    }

    // XML that carries no PDF has no pages to count.
    let res = router
        .clone()
        .oneshot(post_form(
            "/v1/render",
            &[
                ("template", Some("note.xml"), "<note>{{ text }}</note>"),
                ("data", None, r#"{"text": "hello"}"#),
            ],
        ))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK, "{}", text(res).await);
    assert!(res.headers().get("x-page-count").is_none());

    let res = router
        .clone()
        .oneshot(post_binary(
            "/v1/render",
            &[
                ("template", Some("INV-7.pdf"), fixtures::pages(1)),
                ("steps", None, b"ubl,flatten".to_vec()),
                (
                    "ublXml",
                    Some("invoice.xml"),
                    UBL_TEMPLATE.replace("{{ number }}", "1").into_bytes(),
                ),
            ],
        ))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::BAD_REQUEST);
    assert!(text(res).await.contains("cannot follow 'ubl'"));
}

#[tokio::test]
async fn xml_is_signed_with_xades_and_files_go_in_asic_e_containers() {
    use rusticdoc_core::pdfops::fixtures;
    let ubl = UBL_TEMPLATE.replace("{{ number }}", "INV-7").into_bytes();
    let cii = b"<rsm:CrossIndustryInvoice xmlns:rsm=\"urn:un:unece:uncefact:data:standard:CrossIndustryInvoice:100\"><x/></rsm:CrossIndustryInvoice>".to_vec();

    // No key: a 503 that names the setting.
    let router = app(AppState::new(config()));
    let res = router
        .clone()
        .oneshot(post_binary(
            "/v1/xml/sign",
            &[("files", Some("invoice.xml"), ubl.clone())],
        ))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::SERVICE_UNAVAILABLE);

    let dir = tempfile::tempdir().unwrap();
    let router = app(AppState::new(signing_config(dir.path())));
    let res = router
        .clone()
        .oneshot(post_binary(
            "/v1/xml/sign",
            &[("files", Some("invoice.xml"), ubl.clone())],
        ))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK, "{}", text(res).await);
    let signed = text(res).await;
    assert!(
        signed.contains("<sac:SignatureInformation><ds:Signature "),
        "{signed}"
    );
    assert!(signed.contains("ecdsa-sha256"));

    for (parts, expected) in [
        (vec![("files", Some("cii.xml"), cii.clone())], "ASiC-E"),
        (
            vec![
                ("files", Some("invoice.xml"), ubl.clone()),
                ("reason", None, b"x".to_vec()),
            ],
            "PDF signature",
        ),
        (
            vec![
                ("files", Some("invoice.xml"), ubl.clone()),
                ("level", None, b"b-lta".to_vec()),
            ],
            "up to b-t",
        ),
        (
            vec![("files", Some("in.pdf"), fixtures::pages(1))],
            "one XML file",
        ),
    ] {
        let res = router
            .clone()
            .oneshot(post_binary("/v1/xml/sign", &parts))
            .await
            .unwrap();
        assert_eq!(res.status(), StatusCode::BAD_REQUEST);
        let body = text(res).await;
        assert!(body.contains(expected), "{body}");
    }

    let res = router
        .clone()
        .oneshot(post_binary(
            "/v1/xml/asic",
            &[
                ("files", Some("invoice.xml"), cii.clone()),
                ("files", Some("invoice.pdf"), fixtures::pages(1)),
            ],
        ))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK, "{}", text(res).await);
    assert_eq!(
        res.headers()[header::CONTENT_TYPE],
        "application/vnd.etsi.asic-e+zip"
    );
    assert!(
        res.headers()[header::CONTENT_DISPOSITION]
            .to_str()
            .unwrap()
            .contains("invoice.asice")
    );
    let container = bytes_of(res).await;
    assert_eq!(&container[30..38], b"mimetype");

    // In one request: the UBL document carries the PDF and is signed.
    let res = router
        .clone()
        .oneshot(post_binary(
            "/v1/render",
            &[
                ("template", Some("INV-7.pdf"), fixtures::pages(1)),
                ("steps", None, b"ubl,sign".to_vec()),
                ("ublXml", Some("invoice.xml"), ubl.clone()),
            ],
        ))
        .await
        .unwrap();
    assert_eq!(res.status(), StatusCode::OK, "{}", text(res).await);
    let signed = text(res).await;
    assert!(signed.contains("EmbeddedDocumentBinaryObject"));
    assert!(signed.contains("<ds:Signature "));
}
