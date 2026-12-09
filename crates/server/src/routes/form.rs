//! Reading a multipart form into documents and fields, fetching
//! `downloadFrom` URLs, and writing a document back as a download.

use std::collections::BTreeMap;
use std::time::Duration;

use axum::body::Body;
use axum::extract::{FromRequest as _, Multipart, Request};
use axum::http::{HeaderMap, HeaderValue, StatusCode, header};
use axum::response::Response;
use rusticdoc_core::assets::SentAssets;
use rusticdoc_core::libraries::{LibraryError, SentFonts};
use rusticdoc_core::limits::MAX_TEXT_PARTS;
use rusticdoc_core::{Document, Output};
use serde::Deserialize;

use crate::auth::Principal;
use crate::error::{ApiError, ApiResult};
use crate::state::AppState;
use crate::webhook;

/// File parts under these field names are not inputs to convert; routes
/// read them from [`Form::by_field`].
/// Fields that only ever hold files.
const FILE_FIELDS: &[&str] = &["template", "files"];

const SPECIAL_FIELDS: &[&str] = &[
    "partials",
    "embeds",
    "signatureImage",
    "watermark",
    "stamp",
    "underlay",
    "facturx",
    "facturX",
    "facturxXml",
    "facturxTemplate",
    "orderxXml",
    "orderxTemplate",
    "ublXml",
    "ublTemplate",
    "fonts",
    "assets",
    "assetLibrary",
    "fontLibrary",
];

#[derive(Debug, Default)]
pub struct Form {
    /// Every file part that is an input, in order.
    pub files: Vec<Document>,
    /// Every file part by its field name, including the inputs.
    pub by_field: BTreeMap<String, Vec<Document>>,
    /// Every text part, last value wins.
    pub fields: BTreeMap<String, String>,
    /// Every value of every text part, in order, for fields that repeat.
    pub multi: BTreeMap<String, Vec<String>>,
    /// The library in `assetLibrary` or `assetLibraryHash`, once
    /// [`Form::open_library`] has read it.
    pub library: Option<SentAssets>,
    /// The fonts in `fontLibrary` or `fontLibraryHash`, once
    /// [`Form::open_library`] has read them.
    pub font_library: Option<SentFonts>,
}

/// One entry of the `downloadFrom` field.
#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
struct DownloadFrom {
    url: String,
    #[serde(default)]
    extra_http_headers: BTreeMap<String, String>,
    /// Routes the file to a field bucket: `embeds`, `watermark`, `stamp`.
    #[serde(default)]
    field: String,
    #[serde(default)]
    embedded: bool,
}

impl Form {
    pub async fn read(mut multipart: Multipart, state: &AppState) -> ApiResult<Self> {
        let mut form = Form::default();
        let max_files = state.config.max_form_parts;
        let (mut files, mut texts) = (0usize, 0usize);
        while let Some(field) = multipart.next_field().await? {
            let name = field.name().unwrap_or("").to_string();
            match field.file_name().map(|f| f.to_string()) {
                Some(file_name) if !file_name.is_empty() => {
                    files += 1;
                    if files > max_files {
                        return Err(ApiError::bad_request(format!(
                            "the form has more than {max_files} files"
                        )));
                    }
                    let bytes = field.bytes().await?;
                    let file_name = if name == "partials" {
                        partial_name(&file_name)
                    } else {
                        sanitize(&file_name)
                    };
                    form.add_file(&name, Document::new(file_name, bytes));
                }
                _ => {
                    texts += 1;
                    if texts > MAX_TEXT_PARTS {
                        return Err(ApiError::bad_request(format!(
                            "the form has more than {MAX_TEXT_PARTS} fields"
                        )));
                    }
                    let text = field.text().await?;
                    form.multi
                        .entry(name.clone())
                        .or_default()
                        .push(text.clone());
                    form.fields.insert(name, text);
                }
            }
        }
        if let Some(raw) = form.fields.remove("downloadFrom") {
            form.download_from(&raw, state).await?;
        }
        Ok(form)
    }

    /// Reads a multipart form, as [`Form::read`], or a JSON object when the
    /// request says `Content-Type: application/json`. JSON is for requests with
    /// no files to send, such as a render by `templateId`: each member becomes
    /// the field of that name, with the same meaning and the same checks.
    pub async fn from_request(req: Request, state: &AppState) -> ApiResult<Self> {
        if !is_json(req.headers()) {
            let multipart = Multipart::from_request(req, state)
                .await
                .map_err(|e| ApiError::bad_request(e.body_text()))?;
            return Self::read(multipart, state).await;
        }
        let limit = state.config.body_limit;
        let bytes = axum::body::to_bytes(req.into_body(), limit)
            .await
            .map_err(|_| {
                ApiError::new(
                    StatusCode::PAYLOAD_TOO_LARGE,
                    "payload_too_large",
                    format!("the body is larger than the limit of {limit} bytes"),
                )
            })?;
        let value: serde_json::Value = serde_json::from_slice(&bytes)
            .map_err(|e| ApiError::bad_request(format!("the body is not valid JSON: {e}")))?;
        Self::from_json(value, state).await
    }

    /// A form from a JSON object. Strings, numbers and booleans become text
    /// fields; objects and arrays are kept as JSON text, as a form carries
    /// `data` or `metadata`. `steps` may be a list of names. Files cannot come
    /// this way, so a member that names one is refused rather than ignored.
    pub async fn from_json(value: serde_json::Value, state: &AppState) -> ApiResult<Self> {
        let serde_json::Value::Object(members) = value else {
            return Err(ApiError::bad_request(
                "the JSON body must be an object of fields",
            ));
        };
        if members.len() > MAX_TEXT_PARTS {
            return Err(ApiError::bad_request(format!(
                "the body has more than {MAX_TEXT_PARTS} fields"
            )));
        }
        let mut form = Form::default();
        for (name, value) in members {
            if FILE_FIELDS.contains(&name.as_str()) || SPECIAL_FIELDS.contains(&name.as_str()) {
                return Err(ApiError::bad_request(format!(
                    "'{name}' is a file, and a JSON body cannot carry files; send multipart/form-data, or a 'templateId'"
                )));
            }
            let text = match value {
                serde_json::Value::Null => continue,
                serde_json::Value::String(text) => text,
                serde_json::Value::Bool(b) => b.to_string(),
                serde_json::Value::Number(n) => n.to_string(),
                serde_json::Value::Array(items) if name == "steps" => {
                    let mut names = Vec::with_capacity(items.len());
                    for item in items {
                        match item {
                            serde_json::Value::String(step) => names.push(step),
                            _ => {
                                return Err(ApiError::bad_request(
                                    "'steps' is a list of step names",
                                ));
                            }
                        }
                    }
                    names.join(",")
                }
                other => other.to_string(),
            };
            form.multi
                .entry(name.clone())
                .or_default()
                .push(text.clone());
            form.fields.insert(name, text);
        }
        if let Some(raw) = form.fields.remove("downloadFrom") {
            form.download_from(&raw, state).await?;
        }
        Ok(form)
    }

    fn add_file(&mut self, field: &str, doc: Document) {
        if !SPECIAL_FIELDS.contains(&field) {
            self.files.push(doc.clone());
        }
        self.by_field
            .entry(field.to_string())
            .or_default()
            .push(doc);
    }

    /// Fetches each `downloadFrom` entry through the same vetting as
    /// webhooks: resolved up front, private addresses refused unless
    /// allowed, pinned to the vetted addresses, no redirects, and capped at
    /// the body limit.
    async fn download_from(&mut self, raw: &str, state: &AppState) -> ApiResult<()> {
        let config = &state.config;
        if config.download_from_disabled {
            return Err(ApiError::bad_request(
                "'downloadFrom' is disabled on this service",
            ));
        }
        let entries: Vec<DownloadFrom> = serde_json::from_str(raw).map_err(|e| {
            ApiError::bad_request(format!(
                "'downloadFrom' is not a JSON array of {{url}}: {e}"
            ))
        })?;
        if entries.len() > config.download_from_max_entries {
            return Err(ApiError::bad_request(format!(
                "'downloadFrom' has {} entries; the limit is {}",
                entries.len(),
                config.download_from_max_entries
            )));
        }
        // One budget for every download in the request, spent as bytes
        // arrive, so a response cannot be read past it.
        let mut budget = config.body_limit;
        for entry in entries {
            let target = webhook::resolve(&entry.url, &state.url_policies.download).await?;
            let shown = webhook::redact(&entry.url);
            let client = webhook::client_for(
                &target,
                config.api_timeout,
                config.outbound_proxy.as_deref(),
            )
            .map_err(|e| {
                ApiError::new(StatusCode::INTERNAL_SERVER_ERROR, "io_error", e.to_string())
            })?;
            let mut req = client.get(&target.url);
            for (k, v) in &entry.extra_http_headers {
                if webhook::is_reserved_header(k) || k.eq_ignore_ascii_case("content-disposition") {
                    return Err(ApiError::bad_request(format!(
                        "'downloadFrom' header '{k}' cannot be set"
                    )));
                }
                req = req.header(k, v);
            }
            let mut res = req.send().await.map_err(|e| {
                let e = e.without_url();
                ApiError::bad_request(format!("download '{shown}': {e}"))
            })?;
            if !res.status().is_success() {
                return Err(ApiError::bad_request(format!(
                    "download '{shown}': status {}",
                    res.status().as_u16()
                )));
            }
            if res.content_length().unwrap_or(0) as usize > budget {
                return Err(ApiError::bad_request(format!(
                    "download '{shown}' is larger than the body limit"
                )));
            }
            let name = res
                .headers()
                .get(header::CONTENT_DISPOSITION)
                .and_then(|v| v.to_str().ok())
                .and_then(disposition_filename)
                .or_else(|| {
                    reqwest::Url::parse(&target.url)
                        .ok()
                        .and_then(|u| {
                            u.path_segments()
                                .and_then(|mut s| s.next_back().map(str::to_string))
                        })
                        .filter(|s| !s.is_empty())
                })
                .unwrap_or_else(|| "download".to_string());
            let mut bytes = Vec::new();
            while let Some(chunk) = res.chunk().await.map_err(|e| {
                let e = e.without_url();
                ApiError::bad_request(format!("download '{shown}': {e}"))
            })? {
                if chunk.len() > budget {
                    return Err(ApiError::bad_request(format!(
                        "download '{shown}' is larger than the body limit"
                    )));
                }
                budget -= chunk.len();
                bytes.extend_from_slice(&chunk);
            }
            let field = if entry.embedded || entry.field == "embedded" {
                "embeds".to_string()
            } else if entry.field.is_empty() {
                "files".to_string()
            } else {
                entry.field.clone()
            };
            self.add_file(&field, Document::new(sanitize(&name), bytes));
        }
        Ok(())
    }

    /// Reads `assetLibrary`, the ZIP of assets a request brings, or finds the one
    /// `assetLibraryHash` names, and the same for `fontLibrary` and
    /// `fontLibraryHash`. What the form's options and steps are read after this
    /// see them. A request with an `X-Library-Scope` recalls only what was sent
    /// under that name, whatever hash its form names.
    pub async fn open_library(&mut self, state: &AppState, caller: &Principal) -> ApiResult<()> {
        self.open_asset_library(state, caller).await?;
        self.open_font_library(state, caller).await
    }

    async fn open_asset_library(&mut self, state: &AppState, caller: &Principal) -> ApiResult<()> {
        let mut files = self.take_field("assetLibrary");
        let hash = self
            .field("assetLibraryHash")
            .map(str::trim)
            .filter(|hash| !hash.is_empty());
        if files.len() + usize::from(hash.is_some()) > 1 {
            return Err(ApiError::bad_request(
                "send one 'assetLibrary' or one 'assetLibraryHash'",
            ));
        }
        // Stateless by contract, as for a template: a miss is a 404 and the client
        // sends the ZIP again.
        if let Some(hash) = hash {
            let found = state.libraries.recall(&caller.library_scope(), hash);
            self.library = Some(found.ok_or_else(|| {
                ApiError::new(
                    StatusCode::NOT_FOUND,
                    "asset_library_not_cached",
                    "no asset library with that hash is cached; send the ZIP",
                )
            })?);
            return Ok(());
        }
        let Some(zip) = files.pop() else {
            if self.fields.contains_key("assetLibrary") {
                return Err(ApiError::bad_request("'assetLibrary' is a file"));
            }
            return Ok(());
        };
        let (libraries, scope) = (state.libraries.clone(), caller.library_scope());
        let unpacked =
            rusticdoc_core::pdfops::blocking(state.config.api_timeout, move |deadline| {
                Ok(libraries.add(&scope, &zip, &deadline))
            })
            .await?;
        self.library = Some(unpacked.map_err(|e| match e {
            LibraryError::Full => ApiError::new(
                StatusCode::SERVICE_UNAVAILABLE,
                "busy",
                "the asset libraries in use have all the disk they may take; try again later",
            ),
            LibraryError::Failed(e) => e.into(),
        })?);
        Ok(())
    }

    /// Reads `fontLibrary`, the ZIP of fonts a request brings, or finds the one
    /// `fontLibraryHash` names, under the same rules as an asset library.
    async fn open_font_library(&mut self, state: &AppState, caller: &Principal) -> ApiResult<()> {
        let mut files = self.take_field("fontLibrary");
        let hash = self
            .field("fontLibraryHash")
            .map(str::trim)
            .filter(|hash| !hash.is_empty());
        if files.len() + usize::from(hash.is_some()) > 1 {
            return Err(ApiError::bad_request(
                "send one 'fontLibrary' or one 'fontLibraryHash'",
            ));
        }
        if (!files.is_empty() || hash.is_some()) && self.by_field.contains_key("fonts") {
            return Err(ApiError::bad_request(
                "send 'fonts' or a 'fontLibrary', not both; put the fonts in the library",
            ));
        }
        if let Some(hash) = hash {
            let found = state.font_libraries.recall(&caller.library_scope(), hash);
            self.font_library = Some(found.ok_or_else(|| {
                ApiError::new(
                    StatusCode::NOT_FOUND,
                    "font_library_not_cached",
                    "no font library with that hash is cached; send the ZIP",
                )
            })?);
            return Ok(());
        }
        let Some(zip) = files.pop() else {
            if self.fields.contains_key("fontLibrary") {
                return Err(ApiError::bad_request("'fontLibrary' is a file"));
            }
            return Ok(());
        };
        let (libraries, scope) = (state.font_libraries.clone(), caller.library_scope());
        let unpacked =
            rusticdoc_core::pdfops::blocking(state.config.api_timeout, move |deadline| {
                Ok(libraries.add(&scope, &zip, &deadline))
            })
            .await?;
        self.font_library = Some(unpacked.map_err(|e| match e {
            LibraryError::Full => ApiError::new(
                StatusCode::SERVICE_UNAVAILABLE,
                "busy",
                "the font libraries in use have all the disk they may take; try again later",
            ),
            LibraryError::Failed(e) => e.into(),
        })?);
        Ok(())
    }

    /// The `outputFilename` the client asked for, as a safe base name.
    pub fn output_name(&self) -> Option<String> {
        self.field("outputFilename")
            .map(str::trim)
            .filter(|name| !name.is_empty())
            .map(sanitize)
    }

    pub fn field(&self, name: &str) -> Option<&str> {
        self.fields.get(name).map(String::as_str)
    }

    /// Every value a repeated text field was sent with.
    pub fn all(&self, name: &str) -> Vec<String> {
        self.multi.get(name).cloned().unwrap_or_default()
    }

    /// A field holding JSON, or an empty object when absent. It may come as text
    /// (`-F "data=<f.json"`), as a file part in that field (`-F data=@f.json`), or
    /// as a file part with the field's name in any field (`data.json`). A file part
    /// read here stops being an input, so read these before choosing a template.
    pub fn json(&mut self, name: &str) -> ApiResult<serde_json::Value> {
        let parts = self.by_field.remove(name).unwrap_or_default();
        for part in &parts {
            if let Some(pos) = self
                .files
                .iter()
                .position(|f| f.name == part.name && f.bytes == part.bytes)
            {
                self.files.remove(pos);
            }
        }
        let text = self.fields.get(name);
        if parts.len() + usize::from(text.is_some()) > 1 {
            return Err(ApiError::bad_request(format!(
                "field '{name}' was sent more than once; send it as text or as one file"
            )));
        }
        if let Some(text) = text {
            return serde_json::from_str(text).map_err(|e| {
                ApiError::bad_request(format!("field '{name}' is not valid JSON: {e}"))
            });
        }
        let named = self
            .files
            .iter()
            .position(|f| f.name == format!("{name}.json"));
        let file = match (parts.into_iter().next(), named) {
            (Some(file), _) => file,
            (None, Some(pos)) => self.files.remove(pos),
            (None, None) => return Ok(serde_json::Value::Object(Default::default())),
        };
        serde_json::from_slice(&file.bytes).map_err(|e| {
            ApiError::bad_request(format!(
                "file '{}' sent as '{name}' is not valid JSON: {e}",
                file.name
            ))
        })
    }

    pub fn bool(&self, name: &str) -> bool {
        matches!(
            self.field(name)
                .map(|v| v.trim().to_ascii_lowercase())
                .as_deref(),
            Some("true" | "1" | "yes")
        )
    }

    pub fn require_file(&mut self, what: &str) -> ApiResult<Document> {
        if self.files.is_empty() {
            return Err(ApiError::bad_request(format!(
                "no file in the form; send {what}"
            )));
        }
        Ok(self.files.remove(0))
    }

    /// File parts sent under a field name such as `embeds`.
    pub fn take_field(&mut self, field: &str) -> Vec<Document> {
        self.by_field.remove(field).unwrap_or_default()
    }
}

/// True when the request says its body is JSON.
pub fn is_json(headers: &HeaderMap) -> bool {
    headers
        .get(header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.parse::<mime::Mime>().ok())
        .is_some_and(|m| m.type_() == mime::APPLICATION && m.subtype() == mime::JSON)
}

fn disposition_filename(value: &str) -> Option<String> {
    value.split(';').map(str::trim).find_map(|part| {
        part.strip_prefix("filename=")
            .map(|f| f.trim_matches('"').to_string())
            .filter(|f| !f.is_empty())
    })
}

/// Keeps the base name only, without control characters, so a client cannot
/// steer a path or a log line.
pub fn sanitize(name: &str) -> String {
    rusticdoc_core::job::safe_file_name(name, "upload")
}

/// A `partials` part's file name, whole: templates name partials by it, as in
/// `{% include "parts/footer.txt" %}`, and it is only ever a key to look a
/// partial up by, never a path. Control characters go, and it is cut at 255
/// bytes.
pub fn partial_name(name: &str) -> String {
    let mut clean: String = name.chars().filter(|c| !c.is_control()).collect();
    let mut cut = clean.len().min(255);
    while !clean.is_char_boundary(cut) {
        cut -= 1;
    }
    clean.truncate(cut);
    if clean.trim().is_empty() {
        return "upload".to_string();
    }
    clean
}

/// `attachment; filename="..."`, with the RFC 5987 form for a name a quoted
/// string cannot carry.
pub fn disposition(name: &str) -> String {
    let clean: String = name
        .chars()
        .filter(|c| !c.is_control() && *c != '"' && *c != '\\')
        .collect();
    if clean.is_ascii() {
        return format!("attachment; filename=\"{clean}\"");
    }
    let plain: String = clean
        .chars()
        .map(|c| if c.is_ascii() { c } else { '_' })
        .collect();
    let mut encoded = String::new();
    for byte in clean.bytes() {
        if byte.is_ascii_alphanumeric() || matches!(byte, b'.' | b'-' | b'_') {
            encoded.push(byte as char);
        } else {
            encoded.push_str(&format!("%{byte:02X}"));
        }
    }
    format!("attachment; filename=\"{plain}\"; filename*=UTF-8''{encoded}")
}

/// The request id the middleware assigned.
pub fn request_id(headers: &HeaderMap) -> String {
    headers
        .get("x-request-id")
        .and_then(|v| v.to_str().ok())
        .unwrap_or("-")
        .to_string()
}

/// How long a finished PDF may take to have its pages counted. The count is
/// a courtesy to the caller: past this the file goes out without it.
const PAGE_COUNT_TIMEOUT: Duration = Duration::from_secs(5);

/// How long the files of a ZIP may take to have their pages counted, all of
/// them together.
const ZIP_PAGE_COUNT_TIMEOUT: Duration = Duration::from_secs(10);
/// The largest ZIP whose files are counted.
const MAX_COUNTED_ZIP_BYTES: usize = 256 * 1024 * 1024;

/// A file download with the pipeline timings in a header. A PDF also says
/// which fonts it names and how many pages it has, and a ZIP how many pages
/// each of its files has.
pub async fn download(out: Output) -> Response {
    // `X-Page-Counts: 3,12,0`, in the order the ZIP lists its files, with a 0
    // for a file that has no pages to count. All of them or none: a caller
    // reads the list against the files by position.
    let each = if out.content_type == "application/zip" && out.bytes.len() <= MAX_COUNTED_ZIP_BYTES
    {
        let zip = Document::new(out.name.clone(), out.bytes.clone());
        rusticdoc_core::job::zip_page_counts_off_thread(&zip, ZIP_PAGE_COUNT_TIMEOUT)
            .await
            .ok()
            .filter(|counts| !counts.is_empty())
    } else {
        None
    };
    // Bytes are cheap to clone. Very large files skip the font scan and the
    // page count, and the rest are read off the async threads.
    let (fonts, pages) = if out.content_type == "application/pdf"
        && out.bytes.len() <= 32 * 1024 * 1024
    {
        // Counting pages parses the file, so it goes where every other PDF
        // parse goes: behind the blocking permits and under a deadline. A
        // burst of downloads cannot take the runtime's blocking threads, and
        // a file that is slow to read cannot hold a response. The same parse
        // names the fonts, including those in compressed object streams.
        let doc = Document::new(out.name.clone(), out.bytes.clone());
        match rusticdoc_core::pdfops::pages_and_fonts_off_thread(&doc, PAGE_COUNT_TIMEOUT).await {
            Ok((pages, fonts)) => (fonts, Some(pages)),
            // A PDF that cannot be read back, or not in time, is still the
            // caller's file: it goes out without a count, and with the fonts
            // its bytes name, rather than failing here.
            Err(_) => {
                let scanned = out.bytes.clone();
                let fonts = tokio::task::spawn_blocking(move || {
                    rusticdoc_core::fonts::pdf_font_names(&scanned)
                })
                .await
                .unwrap_or_default();
                (fonts, None)
            }
        }
    } else if out.content_type == "application/xml"
        && out.bytes.len() as u64 <= rusticdoc_core::job::MAX_COUNTED_XML_BYTES
    {
        // A UBL invoice carries its PDF, as the `ubl` step makes it: its
        // count is the pages of the PDFs inside, so a caller that meters by
        // length reads the same header whichever form the invoice takes. A
        // UBL invoice that can't be counted, and XML that is not one, go out
        // without the header.
        let pages =
            rusticdoc_core::ubl::page_count_off_thread(out.bytes.clone(), PAGE_COUNT_TIMEOUT)
                .await
                .ok()
                .flatten();
        (Vec::new(), pages)
    } else {
        (Vec::new(), None)
    };
    let mut res = Response::new(Body::from(out.bytes));
    *res.status_mut() = StatusCode::OK;
    let headers = res.headers_mut();
    headers.insert(
        header::CONTENT_TYPE,
        HeaderValue::from_static(out.content_type),
    );
    if let Ok(v) = HeaderValue::from_str(&disposition(&out.name)) {
        headers.insert(header::CONTENT_DISPOSITION, v);
    }
    // Font names are printable ASCII; anything else skips the header.
    if !fonts.is_empty()
        && let Ok(v) = HeaderValue::from_str(&fonts.join(", "))
    {
        headers.insert("x-fonts-used", v);
    }
    // The same header a preview carries, so a caller that meters by length
    // reads one name everywhere.
    if let Some(pages) = pages.filter(|n| *n > 0) {
        headers.insert("x-page-count", HeaderValue::from(pages));
    }
    if let Some(each) = each {
        let list: Vec<String> = each.iter().map(u32::to_string).collect();
        if let Ok(v) = HeaderValue::from_str(&list.join(",")) {
            headers.insert("x-page-counts", v);
        }
    }
    let timings: Vec<String> = out
        .timings
        .iter()
        .map(|(s, ms)| format!("{s};dur={ms}"))
        .collect();
    if let Ok(v) = HeaderValue::from_str(&timings.join(", ")) {
        headers.insert("server-timing", v);
    }
    res
}

/// Several outputs as one ZIP.
pub async fn zip(name: &str, outputs: &[Output], timeout: Duration) -> ApiResult<Output> {
    let docs = outputs
        .iter()
        .map(|out| Document::new(out.name.clone(), out.bytes.clone()))
        .collect();
    let archive = rusticdoc_core::job::zip_off_thread(name, docs, timeout).await?;
    Ok(Output {
        name: archive.name,
        content_type: "application/zip",
        bytes: archive.bytes,
        timings: outputs.iter().flat_map(|o| o.timings.clone()).collect(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn form_with(files: &[(&str, &str, &str)]) -> Form {
        let mut form = Form::default();
        for (field, name, body) in files {
            form.add_file(field, Document::new(*name, body.as_bytes().to_vec()));
        }
        form
    }

    #[test]
    fn a_file_in_the_field_is_read_whatever_its_name() {
        let mut form = form_with(&[
            ("data", "invoice.json", r#"{"a":1}"#),
            ("ctx", "more.json", r#"{"b":2}"#),
            ("template", "invoice.docx", "PK"),
        ]);
        assert_eq!(form.json("data").unwrap()["a"], 1);
        assert_eq!(form.json("ctx").unwrap()["b"], 2);
        assert_eq!(form.files.len(), 1, "only the template is left");
        assert_eq!(form.files[0].name, "invoice.docx");
    }

    #[test]
    fn a_file_named_for_the_field_still_counts_in_any_field() {
        let mut form = form_with(&[
            ("files", "data.json", r#"{"a":1}"#),
            ("files", "t.docx", "PK"),
        ]);
        assert_eq!(form.json("data").unwrap()["a"], 1);
        assert_eq!(form.files.len(), 1);
        assert_eq!(form.files[0].name, "t.docx");
    }

    #[test]
    fn an_identical_input_survives_the_data_file() {
        let body = r#"{"a":1}"#;
        let mut form = form_with(&[("files", "a.json", body), ("data", "a.json", body)]);
        form.json("data").unwrap();
        assert_eq!(form.files.len(), 1);
    }

    #[test]
    fn data_that_is_not_json_or_sent_twice_is_refused() {
        let mut form = form_with(&[("data", "invoice.docx", "PK")]);
        let err = form.json("data").unwrap_err();
        assert_eq!(err.status, StatusCode::BAD_REQUEST);
        assert!(
            err.body.message.contains("invoice.docx"),
            "{}",
            err.body.message
        );

        let mut form = form_with(&[("data", "a.json", "{}"), ("data", "b.json", "{}")]);
        assert!(
            form.json("data")
                .unwrap_err()
                .body
                .message
                .contains("more than once")
        );

        let mut form = form_with(&[("data", "a.json", "{}")]);
        form.fields.insert("data".into(), "{}".into());
        assert!(
            form.json("data")
                .unwrap_err()
                .body
                .message
                .contains("more than once")
        );
    }

    #[test]
    fn no_data_is_an_empty_object() {
        let mut form = form_with(&[("files", "report.docx", "PK")]);
        assert_eq!(form.json("data").unwrap(), serde_json::json!({}));
        assert_eq!(form.files.len(), 1);
    }

    #[test]
    fn file_names_lose_their_directories() {
        assert_eq!(partial_name("parts/footer.txt"), "parts/footer.txt");
        assert_eq!(partial_name("a\u{7}b.txt"), "ab.txt");
        assert_eq!(partial_name("\u{1b}"), "upload");
        assert_eq!(partial_name(&"é".repeat(200)).len(), 254);
        assert_eq!(sanitize("../../etc/passwd"), "passwd");
        assert_eq!(sanitize("C:\\Users\\x\\report.docx"), "report.docx");
        assert_eq!(sanitize(".."), "upload");
    }

    #[test]
    fn control_characters_go_from_names() {
        assert_eq!(sanitize("a\u{7}b\n.pdf"), "ab.pdf");
        assert_eq!(sanitize("\u{1b}"), "upload");
    }

    #[test]
    fn dispositions_carry_any_name() {
        assert_eq!(disposition("a b.pdf"), "attachment; filename=\"a b.pdf\"");
        assert_eq!(disposition("a\"b\n.pdf"), "attachment; filename=\"ab.pdf\"");
        let unicode = disposition("ß.pdf");
        assert!(unicode.contains("filename=\"_.pdf\""), "{unicode}");
        assert!(unicode.contains("UTF-8''%C3%9F.pdf"), "{unicode}");
        assert!(HeaderValue::from_str(&unicode).is_ok());
    }

    #[test]
    fn disposition_names() {
        assert_eq!(
            disposition_filename("attachment; filename=\"a b.pdf\""),
            Some("a b.pdf".into())
        );
        assert_eq!(disposition_filename("inline"), None);
    }
}
