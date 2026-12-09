use axum::extract::{Request, State};
use axum::http::HeaderMap;
use axum::response::Response;
use axum::{Extension, Json};
use rusticdoc_core::job::{parse_steps, safe_file_name};
use rusticdoc_core::render::MAX_BATCH_NAME_BYTES;
use rusticdoc_core::{RenderRequest, Step, template};
use serde::Serialize;
use utoipa::ToSchema;

use crate::auth::Principal;
use crate::error::{ApiError, ApiResult, BinaryFile, ErrorBody};
use crate::jobs::Delivery;
use crate::metrics::StageLabels;
use crate::routes::form::{Form, request_id};
use crate::routes::forms::{finish, finish_within};
use crate::routes::{options, templates};
use crate::state::AppState;
use crate::webhook::{self, Hook};

// Documented here; parsed by hand.
/// The multipart form `/v1/render`, `/v1/render/batch` and
/// `/v1/templates/validate` accept.
#[derive(ToSchema)]
#[allow(dead_code)]
pub struct RenderForm {
    /// The template file. Send this or `templateId`.
    #[schema(value_type = String, format = Binary, required = false)]
    pub template: Option<String>,
    /// The id of a stored template, from `POST /v1/templates`, or an alias as
    /// `name` or `name@version`. Send this or `template`. Files in the form are
    /// then only further inputs, for `merge`.
    #[schema(rename = "templateId")]
    pub template_id: Option<String>,
    /// Text templates this one may `include`, `import` or `extends`, each
    /// found by its whole file name, folders included (`parts/footer.txt`). A
    /// name no part answers is looked up as a stored template's alias or id.
    /// Parts no template names are dropped. At most 64 partials and 4 MiB.
    #[schema(value_type = Vec<String>, format = Binary, required = false)]
    pub partials: Option<Vec<String>>,
    /// JSON object the template sees as its root, sent as text or as a file.
    #[schema(value_type = Option<String>, example = r#"{"customer": {"name": "Ada"}}"#)]
    pub data: Option<serde_json::Value>,
    /// JSON object visible as `ctx`, sent as text or as a file.
    #[schema(value_type = Option<String>)]
    pub ctx: Option<serde_json::Value>,
    /// `true` prints a value missing from the data as nothing instead of
    /// failing the render. Default `false`, so a misspelt name is an error.
    #[schema(rename = "undefinedAsEmpty")]
    pub undefined_as_empty: Option<bool>,
    /// What an Office template's result may keep of what rendering takes
    /// out, comma-separated: `macros`, `objects` (OLE objects and ActiveX
    /// controls), `externalLinks`, `privateLinks` (hyperlinks to private
    /// addresses), or `all`. Default: none of them.
    #[schema(example = "privateLinks")]
    pub keep: Option<String>,
    /// The language, such as `fr`, `fr-CA` or `en-us`, in any case. It wins
    /// over the template's `lang`: it picks translations for `t`, and when CLDR
    /// has data for it, how `number`, `currency` and `date` write numbers,
    /// money and month names.
    #[schema(example = "fr-CA")]
    pub lang: Option<String>,
    /// Translations for `t`, by language, each a flat object of keys and texts.
    /// They win over the service's dictionaries and the template's own. At most
    /// 10,000 entries, keys of 256 bytes and texts of 16 KiB.
    #[schema(value_type = Option<Object>, example = json!({"fr": {"total": "Montant"}, "en-gb": {"total": "Total"}}))]
    pub translations: Option<serde_json::Value>,
    /// The time zone `date` shows moments in: an offset such as `+02:00`, or an
    /// IANA zone such as `Europe/Paris`. Wins over the template's.
    #[schema(example = "Europe/Paris")]
    pub timezone: Option<String>,
    /// The currency `currency` uses when given none, such as `EUR`. Wins over
    /// the template's.
    pub currency: Option<String>,
    /// Comma-separated steps, run in the order given: `convert`, `pdfa`,
    /// `pdfua`, `merge`, `split`, `watermark`, `stamp`, `underlay`, `rotate`,
    /// `flatten`, `optimize`, `bookmarks`, `metadata`, `embed`, `factur-x`,
    /// `order-x`, `ubl`, `encrypt`, `sign`. Each reads the fields described
    /// as its own. `sign` signs cryptographically with the service's key; it
    /// must be last and cannot be combined with `encrypt`. `factur-x` and
    /// `order-x` need PDF/A-3b, so `convert`, `pdfa`, `pdfua` and `encrypt`
    /// cannot follow them. `ubl` returns the UBL document with the PDF inside,
    /// so only `sign` may follow it.
    #[schema(example = "convert,pdfa,encrypt")]
    pub steps: Option<String>,
    /// Output format for `convert`: `pdf`, `docx`, `xlsx`, `pptx`, `odt`,
    /// `ods`, `odp`, `html` (images inside), `txt` or `eml` (an email ready
    /// to send). Default `pdf`.
    pub to: Option<String>,
    /// PDF/A level for `pdfa`: `PDF/A-1b`, `PDF/A-2b`, `PDF/A-2u`,
    /// `PDF/A-3b`, `PDF/A-3u`, `PDF/A-4`.
    pub pdfa: Option<String>,
    /// PDF/UA level for `pdfua`: `PDF/UA-1` (the default) or `PDF/UA-2`.
    pub pdfua: Option<String>,
    /// JSON object of metadata fields for `metadata`, sent as text.
    #[schema(value_type = Option<String>)]
    pub metadata: Option<serde_json::Value>,
    /// For `encrypt`: the password that opens the document.
    #[schema(rename = "userPassword")]
    pub user_password: Option<String>,
    /// For `encrypt`: the password that lifts its restrictions. Defaults to
    /// `userPassword`.
    #[schema(rename = "ownerPassword")]
    pub owner_password: Option<String>,
    /// For `sign`: why the document was signed.
    pub reason: Option<String>,
    /// For `sign`: where it was signed.
    pub location: Option<String>,
    /// For `sign`: how to reach the signer.
    #[schema(rename = "contactInfo")]
    pub contact_info: Option<String>,
    /// For `sign`: the signer's name as shown.
    #[schema(rename = "signerName")]
    pub signer_name: Option<String>,
    /// For `sign`: `b-b`, `b-t`, `b-lt` or `b-lta`, as on `/v1/pdf/sign`.
    pub level: Option<String>,
    /// For `sign`: certify with DocMDP permission `1`, `2` or `3` instead of
    /// approving.
    pub certify: Option<u8>,
    /// For `sign`: a named key instead of the default one.
    #[schema(rename = "signingKey")]
    pub signing_key: Option<String>,
    /// For `sign`: a PNG or JPEG to show the signature with, at `page`, `x`,
    /// `y` and `width`. With `x` and `y` and no image, the signature is shown
    /// as text: the signer, the date and the reason.
    #[schema(rename = "signatureImage", value_type = String, format = Binary, required = false)]
    pub signature_image: Option<String>,
    /// For a visible `sign`: the 1-based page. Default 1.
    pub page: Option<u32>,
    /// For a visible `sign`: points from the page's left edge.
    pub x: Option<f32>,
    /// For a visible `sign`: points from the page's bottom edge.
    pub y: Option<f32>,
    /// For a visible `sign`: width in points. Default the image's natural
    /// size, or 200 for text.
    pub width: Option<f32>,
    /// For `split`: `pages` (default) or `intervals`.
    #[schema(rename = "splitMode")]
    pub split_mode: Option<String>,
    /// For `split`: page ranges such as `1-3,5` with `pages`, or a page count
    /// with `intervals`. Required by the step.
    #[schema(rename = "splitSpan")]
    pub split_span: Option<String>,
    /// For `split` with `pages`: `true` gives one document holding the pages
    /// instead of one per range.
    #[schema(rename = "splitUnify")]
    pub split_unify: Option<bool>,
    /// For `watermark`: what to draw under the page content, `text`, `image`
    /// or `pdf`.
    #[schema(rename = "watermarkSource")]
    pub watermark_source: Option<String>,
    /// For `watermark` with a `text` source: the text to draw.
    #[schema(rename = "watermarkExpression")]
    pub watermark_expression: Option<String>,
    /// For `watermark`: a JSON object of `pos`, `op`, `rot`, `sc`, `fontsize`
    /// and `fillc`, each value a string, sent as text.
    #[schema(rename = "watermarkOptions", value_type = Option<Object>)]
    pub watermark_options: Option<serde_json::Value>,
    /// For `watermark`: the pages to mark, such as `1-3`. Default all.
    #[schema(rename = "watermarkPages")]
    pub watermark_pages: Option<String>,
    /// For `watermark` with an `image` or `pdf` source: the files to draw. At
    /// most five marks a request.
    #[schema(value_type = Vec<String>, format = Binary, required = false)]
    pub watermark: Option<Vec<String>>,
    /// For `stamp`: what to draw over the page content, `text`, `image` or
    /// `pdf`.
    #[schema(rename = "stampSource")]
    pub stamp_source: Option<String>,
    /// For `stamp` with a `text` source: the text to draw.
    #[schema(rename = "stampExpression")]
    pub stamp_expression: Option<String>,
    /// For `stamp`: a JSON object of `pos`, `op`, `rot`, `sc`, `fontsize` and
    /// `fillc`, each value a string, sent as text.
    #[schema(rename = "stampOptions", value_type = Option<Object>)]
    pub stamp_options: Option<serde_json::Value>,
    /// For `stamp`: the pages to mark, such as `1-3`. Default all.
    #[schema(rename = "stampPages")]
    pub stamp_pages: Option<String>,
    /// For `stamp` with an `image` or `pdf` source: the files to draw. At
    /// most five marks a request.
    #[schema(value_type = Vec<String>, format = Binary, required = false)]
    pub stamp: Option<Vec<String>>,
    /// For `rotate`: `90` (default), `180`, `270` or `-90`.
    #[schema(rename = "rotateAngle")]
    pub rotate_angle: Option<String>,
    /// For `rotate`: the pages to turn, such as `1-3`. Default all.
    #[schema(rename = "rotatePages")]
    pub rotate_pages: Option<String>,
    /// For `bookmarks`: a JSON array of `{"title", "page", "children"}` that
    /// replaces the outline, sent as text.
    #[schema(value_type = Option<Vec<Object>>)]
    pub bookmarks: Option<serde_json::Value>,
    /// For `embed`: the files to attach.
    #[schema(value_type = Vec<String>, format = Binary, required = false)]
    pub embeds: Option<Vec<String>>,
    /// For `embed`: a JSON object mapping a file name to
    /// `{"mimeType": "..."}`, sent as text.
    #[schema(rename = "embedsMetadata", value_type = Option<Object>)]
    pub embeds_metadata: Option<serde_json::Value>,
    /// For `factur-x`: the invoice XML to embed, in CII syntax. A `convert`
    /// to PDF before `factur-x` exports PDF/A-3b, which the invoice needs.
    #[schema(rename = "facturxXml", value_type = String, format = Binary, required = false)]
    pub facturx_xml: Option<String>,
    /// For `factur-x`, in place of `facturxXml`: the invoice XML as a `.xml`
    /// template, filled with the same `data` as the document, so one request
    /// makes both.
    #[schema(rename = "facturxTemplate", value_type = String, format = Binary, required = false)]
    pub facturx_template: Option<String>,
    /// For `order-x`: the order XML to embed, a UN/CEFACT Cross Industry
    /// Order. A `convert` to PDF before `order-x` exports PDF/A-3b.
    #[schema(rename = "orderxXml", value_type = String, format = Binary, required = false)]
    pub orderx_xml: Option<String>,
    /// For `order-x`, in place of `orderxXml`: the order XML as a `.xml`
    /// template, filled with the same `data` as the document.
    #[schema(rename = "orderxTemplate", value_type = String, format = Binary, required = false)]
    pub orderx_template: Option<String>,
    /// For `ubl`: a UBL 2.1 Invoice or CreditNote, such as a Peppol BIS
    /// Billing 3.0 invoice. The step attaches the PDF to it, and the UBL
    /// document is the result.
    #[schema(rename = "ublXml", value_type = String, format = Binary, required = false)]
    pub ubl_xml: Option<String>,
    /// For `ubl`, in place of `ublXml`: the UBL document as a `.xml`
    /// template, filled with the same `data` as the document.
    #[schema(rename = "ublTemplate", value_type = String, format = Binary, required = false)]
    pub ubl_template: Option<String>,
    /// For `order-x`: `BASIC`, `COMFORT` (default) or `EXTENDED`.
    #[schema(rename = "orderxProfile")]
    pub orderx_profile: Option<String>,
    /// For `order-x`: `ORDER` (default), `ORDER_CHANGE` or `ORDER_RESPONSE`.
    #[schema(rename = "orderxDocumentType")]
    pub orderx_document_type: Option<String>,
    /// For `factur-x`: `MINIMUM`, `BASIC_WL`, `BASIC`, `EN16931` (default),
    /// `EXTENDED` or `XRECHNUNG`.
    #[schema(rename = "facturxConformanceLevel")]
    pub facturx_conformance_level: Option<String>,
    /// `true` checks the XML that `factur-x`, `order-x` and `ubl` embed
    /// with the service's EN 16931 validator first, and refuses it with a
    /// `422` and the validator's report when it fails. A `400` when the
    /// service has no validator.
    #[schema(rename = "validateXml")]
    pub validate_xml: Option<bool>,
    /// With a PDF template and data, `true` fixes the filled values into the
    /// page.
    pub flatten: Option<bool>,
    /// With a PDF template and data, `false` keeps the annotations that held
    /// tags. They are removed by default.
    #[schema(rename = "stripAnnotations")]
    pub strip_annotations: Option<bool>,
    /// The hex SHA-256 of a template this caller sent recently, in place of
    /// the file.
    #[schema(rename = "templateHash")]
    pub template_hash: Option<String>,
    /// Files to fetch from URLs instead of uploading them, as a JSON array of
    /// `{"url": "..."}` sent as text. At most 10 entries.
    #[schema(rename = "downloadFrom", value_type = Option<Vec<Object>>)]
    pub download_from: Option<serde_json::Value>,
    /// Fonts for this request only, at most 8, each on a LibreOffice worker of
    /// its own. A `fontLibrary` is faster.
    #[schema(value_type = Vec<String>, format = Binary, required = false)]
    pub fonts: Option<Vec<String>>,
    /// For `/v1/render/batch`: the array to render once per element.
    #[schema(rename = "splitBy")]
    pub split_by: Option<String>,
    /// For `/v1/render/batch`: each file's name, as a template.
    #[schema(rename = "batchName")]
    pub batch_name: Option<String>,
    /// File name of the result, without extension.
    #[schema(rename = "outputFilename")]
    pub output_filename: Option<String>,
    /// What turns HTML into PDF: `fagus` (default), a layout engine with
    /// no browser and no network, or `libreoffice`.
    #[schema(rename = "htmlEngine", example = "fagus")]
    pub html_engine: Option<String>,
    /// Images (PNG, JPEG, GIF, SVG, WebP), stylesheets and fonts an HTML page names
    /// by file name, as in `<img src="logo.png">`. Every stylesheet applies to
    /// the whole page. Nothing is fetched from anywhere else.
    #[schema(value_type = Vec<String>, format = Binary, required = false)]
    pub assets: Option<Vec<String>>,
    /// A ZIP of images and stylesheets for this request's templates and pages to
    /// name, as an upload to `/v1/assets`. A name in it wins over a mounted or a
    /// stored one.
    #[schema(rename = "assetLibrary", value_type = String, format = Binary, required = false)]
    pub asset_library: Option<String>,
    /// The hex SHA-256 of an `assetLibrary` this caller sent recently, in place of
    /// the file.
    #[schema(rename = "assetLibraryHash")]
    pub asset_library_hash: Option<String>,
    /// A ZIP of TTF, OTF and TTC fonts for this request alone, at most 200 of
    /// them, as an upload to `/v1/fonts`. LibreOffice and HTML layout draw with
    /// them, and validation counts them as loaded. Cannot be sent with `fonts`.
    #[schema(rename = "fontLibrary", value_type = String, format = Binary, required = false)]
    pub font_library: Option<String>,
    /// The hex SHA-256 of a `fontLibrary` this caller sent recently, in place of
    /// the file.
    #[schema(rename = "fontLibraryHash")]
    pub font_library_hash: Option<String>,
    /// For `underlay`: the PDF the document is laid over, page by page, such
    /// as letterhead or a pre-printed form.
    #[schema(value_type = String, format = Binary, required = false)]
    pub underlay: Option<String>,
    /// Further files, used by `merge`.
    #[schema(value_type = Vec<String>, format = Binary, required = false)]
    pub files: Option<Vec<String>>,
}

/// The JSON body `/v1/render`, `/v1/render/batch` and
/// `/v1/templates/validate` accept with `Content-Type: application/json`, for a
/// stored template: there are no files to send. Every text field of the
/// multipart form is accepted under the same name, with the same meaning and
/// limits; objects such as `data` and `metadata` are sent as JSON rather than as
/// text, and `steps` may be a list. Fields that carry files cannot be sent.
#[derive(ToSchema)]
#[allow(dead_code)]
pub struct RenderJson {
    /// The stored template: its id, or an alias as `name` or `name@version`.
    #[schema(rename = "templateId", example = "invoice")]
    pub template_id: String,
    /// The object the template sees as its root.
    #[schema(example = json!({"customer": {"name": "Ada"}}))]
    pub data: Option<serde_json::Value>,
    /// The object visible as `ctx`.
    pub ctx: Option<serde_json::Value>,
    /// `true` prints a value missing from the data as nothing.
    #[schema(rename = "undefinedAsEmpty")]
    pub undefined_as_empty: Option<bool>,
    /// What an Office template's result may keep of what rendering takes
    /// out, comma-separated: `macros`, `objects` (OLE objects and ActiveX
    /// controls), `externalLinks`, `privateLinks` (hyperlinks to private
    /// addresses), or `all`. Default: none of them.
    #[schema(example = "privateLinks")]
    pub keep: Option<String>,
    /// The language, such as `fr`, `fr-CA` or `en-us`, in any case. It wins
    /// over the template's `lang`: it picks translations for `t`, and when CLDR
    /// has data for it, how `number`, `currency` and `date` write numbers,
    /// money and month names.
    #[schema(example = "fr-CA")]
    pub lang: Option<String>,
    /// Translations for `t`, by language, each a flat object of keys and texts.
    /// They win over the service's dictionaries and the template's own. At most
    /// 10,000 entries, keys of 256 bytes and texts of 16 KiB.
    #[schema(value_type = Option<Object>, example = json!({"fr": {"total": "Montant"}, "en-gb": {"total": "Total"}}))]
    pub translations: Option<serde_json::Value>,
    /// The time zone `date` shows moments in: an offset such as `+02:00`, or an
    /// IANA zone such as `Europe/Paris`. Wins over the template's.
    #[schema(example = "Europe/Paris")]
    pub timezone: Option<String>,
    /// The currency `currency` uses when given none, such as `EUR`. Wins over
    /// the template's.
    pub currency: Option<String>,
    /// The steps in order, as a list or as comma-separated text.
    #[schema(value_type = Option<Vec<String>>, example = json!(["convert", "pdfa"]))]
    pub steps: Option<serde_json::Value>,
    /// Output format for `convert`: `pdf`, `docx`, `xlsx`, `pptx`, `odt`,
    /// `ods`, `odp`, `html` (images inside), `txt` or `eml` (an email ready
    /// to send). Default `pdf`.
    pub to: Option<String>,
    /// PDF/A level for `pdfa`.
    pub pdfa: Option<String>,
    /// Metadata fields for `metadata`.
    pub metadata: Option<serde_json::Value>,
    #[schema(rename = "userPassword")]
    pub user_password: Option<String>,
    #[schema(rename = "ownerPassword")]
    pub owner_password: Option<String>,
    /// File name of the result, without extension.
    #[schema(rename = "outputFilename")]
    pub output_filename: Option<String>,
    /// `fagus` (default) or `libreoffice`, for HTML.
    #[schema(rename = "htmlEngine")]
    pub html_engine: Option<String>,
    /// For `/v1/render/batch`: the array to render once per element.
    #[schema(rename = "splitBy")]
    pub split_by: Option<String>,
    /// For `/v1/render/batch`: each file's name, as a template.
    #[schema(rename = "batchName")]
    pub batch_name: Option<String>,
    /// The hex SHA-256 of an `assetLibrary` this caller sent recently in a
    /// multipart form.
    #[schema(rename = "assetLibraryHash")]
    pub asset_library_hash: Option<String>,
    /// The hex SHA-256 of a `fontLibrary` this caller sent recently in a
    /// multipart form.
    #[schema(rename = "fontLibraryHash")]
    pub font_library_hash: Option<String>,
    /// URLs to fetch as further inputs, as on the multipart form.
    #[schema(rename = "downloadFrom", value_type = Option<Vec<Object>>)]
    pub download_from: Option<serde_json::Value>,
}

/// Render a template
///
/// Fills a template and runs the steps.
///
/// Send a multipart form, or JSON with a `templateId` (see `RenderJson`).
///
/// Add `Prefer: respond-async` to get 202 at once, with the job in the body and
/// its address in `Location`, and fetch the result from `/v1/jobs/{id}/result`
/// once it is done. This needs `RUSTICDOC_STORE`.
///
/// Add `X-Rusticdoc-Webhook-Url` to get 204 at once and the result by webhook.
/// With `RUSTICDOC_WEBHOOK_SECRET` set, deliveries are signed:
/// `X-Rusticdoc-Signature` is `v1=` and the hex HMAC-SHA256 of
/// `<timestamp>.<event>.<request id>.<body>`, with the timestamp in
/// `X-Rusticdoc-Timestamp`, the event in `X-Rusticdoc-Event` and the request id in
/// `X-Request-Id`. The key is the secret's bytes.
#[utoipa::path(
    post, path = "/v1/render", tag = "render",
    request_body(content(
        (RenderForm = "multipart/form-data"),
        (RenderJson = "application/json"),
    )),
    params(
        ("X-Rusticdoc-Webhook-Url" = Option<String>, Header, description = "Deliver the result here instead of in the response"),
        ("X-Rusticdoc-Webhook-Error-Url" = Option<String>, Header, description = "Deliver failures here as JSON"),
        ("Prefer" = Option<String>, Header, description = "`respond-async` to run in the background and answer 202"),
    ),
    responses(
        (status = 200, description = "The rendered file", content_type = "application/octet-stream", body = BinaryFile,
            headers(("X-Page-Count" = u32, description = "How many pages the file has, when it is a PDF of up to 32 MB, or a UBL invoice of up to 48 MB, whose count is the pages of every PDF it carries; left out when they cannot all be counted"))),
        (status = 202, description = "Accepted as a background job (`Prefer: respond-async`)", body = crate::routes::jobs::JobSchema),
        (status = 204, description = "Accepted; the result goes to the webhook"),
        (status = 400, description = "The request is wrong", body = ErrorBody), (status = 401, description = "Credentials required", body = ErrorBody), (status = 422, description = "The template failed to render", body = ErrorBody),
        (status = 501, description = "Not supported in this version", body = ErrorBody), (status = 503, description = "An engine is unavailable or the request timed out", body = ErrorBody),
    ),
    security(("api_key" = []), ("bearer" = []))
)]
pub async fn render(
    State(state): State<AppState>,
    Extension(principal): Extension<Principal>,
    Hook(hook): Hook,
    headers: HeaderMap,
    req: Request,
) -> ApiResult<Response> {
    let mut form = Form::from_request(req, &state).await?;
    // First, because the first file left is the template.
    let data = form.json("data")?;
    let ctx = form.json("ctx")?;
    form.open_library(&state, &principal).await?;
    let mut render_choices = render_options(&mut form, &state)?;
    let stored = templates::named_in(&mut form, &state).await?;
    let from_store = stored.is_some();
    let template = match stored {
        Some(template) => template,
        None => match form
            .files
            .iter()
            .position(|f| f.name != "data.json" && f.name != "ctx.json")
        {
            Some(pos) => form.files.remove(pos),
            None => match form
                .field("templateHash")
                .map(str::trim)
                .filter(|h| !h.is_empty())
            {
                // Stateless by contract: a miss is a 404 and the client sends
                // the file again.
                Some(hash) => template::recall(&principal.0, hash).ok_or_else(|| {
                    ApiError::new(
                        axum::http::StatusCode::NOT_FOUND,
                        "template_not_cached",
                        "no template with that hash is cached; send the file",
                    )
                })?,
                None => {
                    return Err(ApiError::bad_request(
                        "no template in the form; send it as a file part, a 'templateId' or a 'templateHash'",
                    ));
                }
            },
        },
    };
    // A stored template is there to be asked for by id, and a delete has to end it.
    if !from_store {
        template::remember(&principal.0, &template);
    }
    templates::partials_for(&mut form, &state, &template, &mut render_choices, None).await?;
    let mut req = RenderRequest::new(template);
    req.data = data;
    req.ctx = ctx;
    req.render_options = render_choices;
    let mut options = options::convert_options(&form)?;
    // Here PDF/A and PDF/UA happen where the step list says, not on every
    // conversion.
    options.pdfa = None;
    options.pdfua = false;
    req.convert_options = options;
    for (template, xml) in XML_TEMPLATES {
        fill_xml_template(&mut form, &state, &req, template, xml).await?;
    }
    req.steps = named_steps(&mut form)?;
    sign_appearance(&mut form, &mut req.steps)?;
    // Here, so a webhook request hears about a bad step list at once.
    state.engines.check_steps(&req.steps)?;
    crate::validator::check_form_steps(&state, form.bool("validateXml"), &req.steps).await?;
    req.output_name = form.output_name();
    req.extra = std::mem::take(&mut form.files);

    // A PDF template is a form: fill it here, then run the steps on the
    // result like any other document.
    if req.template.extension() == "pdf" && !req.data.as_object().is_none_or(|m| m.is_empty()) {
        rusticdoc_core::pdfops::require_pdf(&req.template)?;
        let mut data = req.data.clone();
        if let serde_json::Value::Object(map) = &mut data {
            map.entry("ctx").or_insert(req.ctx.clone());
        }
        let options = rusticdoc_core::pdfform::FillOptions {
            flatten: form.bool("flatten"),
            strip_tag_annotations: form
                .field("stripAnnotations")
                .map(|v| v != "false")
                .unwrap_or(true),
        };
        let filled = state
            .pipeline
            .renderer()
            .fill(
                &req.template.bytes,
                &data,
                &options,
                state.config.max_render_bytes,
                state.config.api_timeout,
                &req.render_options,
            )
            .await?;
        req.template = rusticdoc_core::Document::new(req.template.name.clone(), filled);
        req.templating = false;
    }

    run(state, hook, request_id(&headers), req).await
}

/// What the form asks of the template stage: `undefinedAsEmpty`, `lang`,
/// `timezone`, `currency` and `translations`, checked here so a bad value is a
/// 400 naming the field, and the service's dictionaries for the language.
/// Reads `translations` as JSON, so call it before choosing the template: a
/// `translations.json` file part is not one.
pub(crate) fn render_options(
    form: &mut Form,
    state: &AppState,
) -> ApiResult<rusticdoc_template::RenderOptions> {
    use rusticdoc_template::locale;
    let text = |name: &str| {
        form.field(name)
            .map(str::trim)
            .filter(|v| !v.is_empty())
            .map(str::to_string)
    };
    let lang = match text("lang") {
        None => None,
        Some(raw) => Some(locale::normalize_lang(&raw).ok_or_else(|| {
            ApiError::bad_request(format!(
                "'lang' is {raw:?}, which is not a language tag such as fr, fr-CA or en-us"
            ))
        })?),
    };
    let timezone = text("timezone");
    if let Some(tz) = &timezone {
        locale::check_timezone(tz)
            .map_err(|e| ApiError::bad_request(format!("'timezone': {e}")))?;
    }
    let currency = text("currency");
    if let Some(code) = &currency
        && (code.chars().count() > MAX_CURRENCY_CHARS || code.chars().any(char::is_control))
    {
        return Err(ApiError::bad_request(format!(
            "'currency' is a code such as EUR, of at most {MAX_CURRENCY_CHARS} characters"
        )));
    }
    let undefined_as_empty = form.bool("undefinedAsEmpty");
    let mut keep = rusticdoc_template::Keep::default();
    if let Some(list) = form.field("keep") {
        for item in list.split(',').map(str::trim).filter(|s| !s.is_empty()) {
            match item {
                "macros" => keep.macros = true,
                "objects" => keep.objects = true,
                "externalLinks" => keep.external_links = true,
                "privateLinks" => keep.private_links = true,
                "all" => keep = rusticdoc_template::Keep::ALL,
                other => {
                    return Err(ApiError::bad_request(format!(
                        "'keep' has '{other}'; use macros, objects, externalLinks, privateLinks or all"
                    )));
                }
            }
        }
    }
    let translations = match form.json("translations")? {
        serde_json::Value::Object(map) if map.is_empty() => Default::default(),
        value => rusticdoc_template::translate::parse_translations(&value, "translations")
            .map_err(ApiError::bad_request)?,
    };
    let dictionary = state.dictionaries.for_lang(lang.as_deref());
    Ok(rusticdoc_template::RenderOptions {
        undefined_as_empty,
        keep,
        lang,
        timezone,
        currency,
        translations,
        dictionary,
        assets: rusticdoc_core::assets::AssetDirs {
            sent: form.library.clone(),
            ..state.assets.clone()
        },
        // Filled once the template is known.
        partials: Default::default(),
    })
}

/// Longest `currency` field: codes are three letters, and anything longer
/// is printed as given.
const MAX_CURRENCY_CHARS: usize = 16;

/// The form's `steps` list. Steps that carry files or repeat
/// (`watermark`, `stamp`, `embed`, `factur-x`) are built from their own
/// fields, in the position the list names.
fn named_steps(form: &mut Form) -> ApiResult<Vec<Step>> {
    let list = form.field("steps").unwrap_or("").to_string();
    let carried = options::post_steps(form, false)?;
    let mut steps = Vec::new();
    for name in list.split(',').map(str::trim).filter(|n| !n.is_empty()) {
        if name.eq_ignore_ascii_case("underlay") {
            steps.push(options::underlay(form)?);
            continue;
        }
        let wanted: Option<fn(&Step) -> bool> = match name.to_ascii_lowercase().as_str() {
            "watermark" => Some(|s| matches!(s, Step::Watermark { .. })),
            "stamp" => Some(|s| matches!(s, Step::Stamp { .. })),
            "embed" => Some(|s| matches!(s, Step::Embed { .. })),
            "factur-x" | "facturx" => Some(|s| matches!(s, Step::Facturx { .. })),
            "order-x" | "orderx" => Some(|s| matches!(s, Step::Orderx { .. })),
            "ubl" => Some(|s| matches!(s, Step::Ubl { .. })),
            _ => None,
        };
        match wanted {
            Some(matches) => {
                let before = steps.len();
                steps.extend(carried.iter().filter(|s| matches(s)).cloned());
                if steps.len() == before {
                    return Err(ApiError::bad_request(format!(
                        "step '{name}' has nothing to do; send its fields"
                    )));
                }
            }
            None => steps.extend(parse_steps(name, &form.fields)?),
        }
    }
    Ok(steps)
}

/// The fields that take an XML document as a template, and the field the
/// filled document stands in for.
const XML_TEMPLATES: [(&str, &str); 3] = [
    ("facturxTemplate", "facturxXml"),
    ("orderxTemplate", "orderxXml"),
    ("ublTemplate", "ublXml"),
];

/// `facturxTemplate` and its kind: the XML as a template. It is filled with
/// the request's data and stands in for `facturxXml`, so the step embeds
/// what the same data made of it.
async fn fill_xml_template(
    form: &mut Form,
    state: &AppState,
    req: &RenderRequest,
    field: &str,
    stands_for: &str,
) -> ApiResult<()> {
    let mut sent = form.take_field(field);
    let Some(template) = sent.pop() else {
        return Ok(());
    };
    if !sent.is_empty() {
        return Err(ApiError::bad_request(format!("send at most one '{field}'")));
    }
    if form.by_field.get(stands_for).is_some_and(|x| !x.is_empty()) {
        return Err(ApiError::bad_request(format!(
            "send '{stands_for}' or '{field}', not both"
        )));
    }
    if template.extension() != "xml" {
        return Err(ApiError::bad_request(format!(
            "'{field}' is an XML template, and '{}' is not a .xml file",
            template.name
        )));
    }
    let xml = state
        .pipeline
        .renderer()
        .render(
            &template,
            &req.data,
            &req.ctx,
            state.config.max_render_bytes,
            state.config.api_timeout,
            &req.render_options,
        )
        .await
        .map_err(|e| match e {
            rusticdoc_core::Error::Template(m) => {
                rusticdoc_core::Error::Template(format!("{field}: {m}"))
            }
            other => other,
        })?;
    form.by_field
        .entry(stands_for.to_string())
        .or_default()
        .push(xml);
    Ok(())
}

/// The `sign` step's appearance, from the fields `/v1/pdf/sign` reads: an
/// image under `signatureImage` at `page`, `x`, `y` and `width`, or text at
/// that place when no image is sent.
fn sign_appearance(form: &mut Form, steps: &mut [Step]) -> ApiResult<()> {
    let mut images = form.take_field("signatureImage");
    if !steps.iter().any(|s| matches!(s, Step::Sign { .. })) {
        if !images.is_empty() {
            return Err(ApiError::bad_request(
                "'signatureImage' is for the 'sign' step, and the steps have none",
            ));
        }
        return Ok(());
    }
    if images.len() > 1 {
        return Err(ApiError::bad_request(
            "send at most one 'signatureImage' to show the signature with",
        ));
    }
    let appearance = crate::routes::pdfops::appearance(form, images.pop())?;
    for step in steps {
        if let Step::Sign { options } = step {
            options.appearance = appearance.clone();
            options.validate()?;
        }
    }
    Ok(())
}

/// Runs a request now, or hands it to a webhook task.
pub async fn run(
    state: AppState,
    hook: Delivery,
    request_id: String,
    req: RenderRequest,
) -> ApiResult<Response> {
    let st = state.clone();
    finish(
        state,
        hook,
        request_id,
        async move { execute(&st, req).await },
    )
    .await
}

/// Render a batch
///
/// Renders the template once per element of an array in the data and
/// returns the files in a ZIP.
///
/// `splitBy` names the array with a dotted path such as `items` or
/// `order.lines`. Each render sees the whole data with that array replaced
/// by the one element, plus `item` (the element) and `batch` (`index`,
/// `count`). `batchName` is a template for each file's name, default
/// `{{ batch.index }}`.
#[utoipa::path(
    post, path = "/v1/render/batch", tag = "render",
    request_body(content(
        (RenderForm = "multipart/form-data"),
        (RenderJson = "application/json"),
    )),
    params(
        ("X-Rusticdoc-Webhook-Url" = Option<String>, Header, description = "Deliver the ZIP here instead of in the response"),
        ("Prefer" = Option<String>, Header, description = "`respond-async` to run in the background and answer 202"),
    ),
    responses(
        (status = 200, description = "A ZIP of the rendered files", content_type = "application/zip", body = BinaryFile,
            headers(("X-Page-Counts" = String, description = "How many pages each file in the ZIP has, like `3,12,0`, in the order the ZIP lists them; a UBL invoice counts every PDF it carries, and any other file is 0; left out when a UBL invoice cannot be counted"))),
        (status = 202, description = "Accepted as a background job (`Prefer: respond-async`)", body = crate::routes::jobs::JobSchema),
        (status = 204, description = "Accepted; the result goes to the webhook"),
        (status = 400, description = "The request is wrong", body = ErrorBody), (status = 422, description = "The template failed to render", body = ErrorBody),
    ),
    security(("api_key" = []), ("bearer" = []))
)]
pub async fn batch(
    State(state): State<AppState>,
    Extension(principal): Extension<Principal>,
    Hook(hook): Hook,
    headers: HeaderMap,
    req: Request,
) -> ApiResult<Response> {
    // The route's time limit is the batch's; reading the form gets the usual one.
    let read = Form::from_request(req, &state);
    let mut form = webhook::within(state.config.api_timeout, read).await?;
    // First, because the first file left is the template.
    let data = form.json("data")?;
    let ctx = form.json("ctx")?;
    form.open_library(&state, &principal).await?;
    let mut render_choices = render_options(&mut form, &state)?;
    let stored = templates::named_in(&mut form, &state).await?;
    let template = match stored {
        Some(template) => template,
        None => match form
            .files
            .iter()
            .position(|f| f.name != "data.json" && f.name != "ctx.json")
        {
            Some(pos) => form.files.remove(pos),
            None => {
                return Err(ApiError::bad_request(
                    "no template in the form; send it as a file part or a 'templateId'",
                ));
            }
        },
    };
    templates::partials_for(&mut form, &state, &template, &mut render_choices, None).await?;
    let mut steps = parse_steps(form.field("steps").unwrap_or(""), &form.fields)?;
    sign_appearance(&mut form, &mut steps)?;
    state.engines.check_steps(&steps)?;
    let split_by = form
        .field("splitBy")
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| ApiError::bad_request("'splitBy' names the array to split on"))?
        .to_string();
    let name_template = form
        .field("batchName")
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .unwrap_or("{{ batch.index }}")
        .to_string();
    let zip_name = form.output_name().unwrap_or_else(|| {
        std::path::Path::new(&template.name)
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or("batch")
            .to_string()
    });

    let elements = match lookup(&data, &split_by) {
        Some(serde_json::Value::Array(items)) => items.clone(),
        Some(_) => {
            return Err(ApiError::bad_request(format!(
                "'{split_by}' is not an array in the data"
            )));
        }
        None => {
            return Err(ApiError::bad_request(format!(
                "'{split_by}' is not in the data"
            )));
        }
    };
    if elements.is_empty() {
        return Err(ApiError::bad_request(format!("'{split_by}' is empty")));
    }
    let limit = state.config.batch_limit.max(1);
    if elements.len() > limit {
        return Err(ApiError::bad_request(format!(
            "'{split_by}' has {} elements; the limit per batch is {limit}",
            elements.len()
        )));
    }
    // Each render works on its own copy of the data, so the memory a batch
    // needs is elements x data; keep that within a few bodies.
    let data_size = serde_json::to_vec(&data).map(|v| v.len()).unwrap_or(0);
    if data_size.saturating_mul(elements.len()) > state.config.body_limit.saturating_mul(4) {
        return Err(ApiError::bad_request(format!(
            "{} elements of {data_size} bytes of data each is more than this service renders in one batch; split the request",
            elements.len()
        )));
    }

    let count = elements.len();
    let font_library = form.font_library.clone();
    let limit = state.config.batch_timeout;
    let max_render = state.config.max_render_bytes;
    let st = state.clone();
    let job = async move {
        let renderer = st.pipeline.renderer().clone();
        let started = std::time::Instant::now();
        // One worker for the job while nothing else runs between renders. With
        // steps, a conversion can take far longer than a render, so the place
        // among the workers is not held through it.
        let mut session = None;
        let mut outputs = Vec::with_capacity(count);
        for (index, element) in elements.into_iter().enumerate() {
            // Built just before it runs and dropped after, never all at once.
            let mut one = data.clone();
            replace(
                &mut one,
                &split_by,
                serde_json::Value::Array(vec![element.clone()]),
            );
            if let serde_json::Value::Object(map) = &mut one {
                map.insert("item".into(), element);
                map.insert(
                    "batch".into(),
                    serde_json::json!({ "index": index + 1, "count": count }),
                );
            }
            let current = match &mut session {
                Some(current) => current,
                empty => {
                    let left = limit.saturating_sub(started.elapsed());
                    empty.insert(renderer.session(left).await?)
                }
            };
            let name = current
                .text(&name_template, &one, MAX_BATCH_NAME_BYTES, &render_choices)
                .await
                .map_err(|e| match e {
                    rusticdoc_core::Error::Template(m) => {
                        rusticdoc_core::Error::Template(format!("batchName: {m}"))
                    }
                    other => other,
                })?;
            let rendered = current
                .render(&template, &one, &ctx, max_render, &render_choices)
                .await?;
            if !steps.is_empty() {
                session = None;
            }
            let mut req = RenderRequest::new(rendered);
            req.templating = false;
            req.steps = steps.clone();
            req.convert_options.sent_assets = render_choices.assets.sent.clone();
            req.convert_options.font_library = font_library.clone();
            req.output_name = Some(safe_file_name(&name, &(index + 1).to_string()));
            outputs.push(execute(&st, req).await?);
        }
        crate::routes::form::zip(&zip_name, &outputs, st.config.api_timeout).await
    };
    finish_within(state, hook, request_id(&headers), limit, job).await
}

fn lookup<'a>(data: &'a serde_json::Value, path: &str) -> Option<&'a serde_json::Value> {
    path.split('.').try_fold(data, |v, key| match v {
        serde_json::Value::Object(m) => m.get(key),
        serde_json::Value::Array(a) => key.parse::<usize>().ok().and_then(|i| a.get(i)),
        _ => None,
    })
}

fn replace(data: &mut serde_json::Value, path: &str, value: serde_json::Value) {
    let mut keys = path.split('.').peekable();
    let mut cur = data;
    while let Some(key) = keys.next() {
        let last = keys.peek().is_none();
        let next = match cur {
            serde_json::Value::Object(m) => m.get_mut(key),
            serde_json::Value::Array(a) => {
                key.parse::<usize>().ok().and_then(move |i| a.get_mut(i))
            }
            _ => None,
        };
        match next {
            Some(slot) if last => {
                *slot = value;
                return;
            }
            Some(slot) => cur = slot,
            None => return,
        }
    }
}

pub async fn execute(state: &AppState, req: RenderRequest) -> ApiResult<rusticdoc_core::Output> {
    let gauge = state
        .metrics
        .inflight
        .get_or_create(&StageLabels {
            stage: "pipeline".into(),
        })
        .clone();
    gauge.inc();
    let result = tokio::time::timeout(state.config.api_timeout, state.pipeline.run(req)).await;
    gauge.dec();
    let out = match result {
        Ok(Ok(out)) => out,
        Ok(Err(e)) => return Err(e.into()),
        Err(_) => return Err(rusticdoc_core::Error::Timeout(state.config.api_timeout).into()),
    };
    state.metrics.record_timings(&out.timings);
    Ok(out)
}

#[derive(Serialize, ToSchema)]
pub struct Validation {
    /// True when the template renders with the sample data.
    pub ok: bool,
    /// SHA-256 of the template, the cache key.
    pub template_hash: String,
    pub format: String,
    /// The engine that would handle it: `office`, `text` or `none`.
    pub engine: &'static str,
    /// The first error, when `ok` is false.
    pub error: Option<String>,
    /// Every problem found: `severity`, `message`, and a `location` with
    /// `part`, `place` and `snippet` where known.
    #[schema(value_type = Vec<Object>)]
    pub diagnostics: Vec<serde_json::Value>,
    /// Fonts the template names that the service has neither loaded nor
    /// mapped to a substitute with the same metrics. Text set in them renders
    /// in a fallback font, which moves line and page breaks. Each also appears
    /// in `diagnostics` as a warning.
    pub missing_fonts: Vec<String>,
    /// Every font the template names that the service has not loaded, and
    /// what draws it instead: a stand-in from the image's or the operator's
    /// rules, or LibreOffice's own fallback. A font in the request's
    /// `fontLibrary` counts as loaded, so it is in neither list.
    #[schema(value_type = Vec<FontSubstituteSchema>)]
    pub font_substitutes: Vec<rusticdoc_core::fonts::Substitute>,
}

/// A font a template names that is not loaded, and what draws it.
#[derive(Serialize, ToSchema)]
#[allow(dead_code)]
pub struct FontSubstituteSchema {
    /// The family the template names.
    pub family: String,
    /// The family that draws it. Absent when that isn't known.
    pub drawn_with: Option<String>,
    /// True when the stand-in keeps the font's widths, and so its line breaks.
    pub metric_compatible: bool,
    /// `image` or `operator` for a stand-in in those rules, `fallback` when no
    /// rule names one.
    #[schema(example = "image")]
    pub source: String,
}

/// Validate a template
///
/// Checks a template against sample data without converting anything.
#[utoipa::path(
    post, path = "/v1/templates/validate", tag = "render",
    request_body(content(
        (RenderForm = "multipart/form-data"),
        (RenderJson = "application/json"),
    )),
    responses((status = 200, description = "The validation result", body = Validation), (status = 400, description = "The request is wrong", body = ErrorBody)),
    security(("api_key" = []), ("bearer" = []))
)]
pub async fn validate(
    State(state): State<AppState>,
    Extension(principal): Extension<Principal>,
    req: Request,
) -> ApiResult<Json<Validation>> {
    let mut form = Form::from_request(req, &state).await?;
    // First, because the first file left is the template.
    let data = form.json("data")?;
    let ctx = form.json("ctx")?;
    form.open_library(&state, &principal).await?;
    let mut render_choices = render_options(&mut form, &state)?;
    let template = match templates::named_in(&mut form, &state).await? {
        Some(template) => template,
        None => form.require_file("a template file, or a 'templateId',")?,
    };
    let mut partial_notes = Vec::new();
    templates::partials_for(
        &mut form,
        &state,
        &template,
        &mut render_choices,
        Some(&mut partial_notes),
    )
    .await?;
    let format = template.extension();
    let engine = if template::is_office_format(&format) {
        "office"
    } else if template::is_text_template(&format) {
        "text"
    } else {
        "none"
    };
    let hash = template::template_hash(&template.bytes);
    let diagnostics = state
        .pipeline
        .renderer()
        .validate(
            &template,
            &data,
            &ctx,
            state.config.max_render_bytes,
            state.config.api_timeout,
            &render_choices,
        )
        .await?;
    let mut diagnostics = diagnostics;
    diagnostics.extend(
        partial_notes
            .into_iter()
            .map(|message| rusticdoc_template::Diagnostic {
                severity: rusticdoc_template::Severity::Warning,
                message,
                location: None,
            }),
    );
    let wanted = rusticdoc_core::fonts::referenced(&template);
    let font_substitutes = if wanted.is_empty() {
        Vec::new()
    } else {
        let mut catalog = crate::routes::fonts::loaded(&state).await?;
        // The request's own fonts are as good as loaded, for this request.
        if let Some(library) = &form.font_library {
            catalog = std::sync::Arc::new(catalog.with_library(library.fonts()));
        }
        let hints = rusticdoc_core::fonts::family_hints(&template);
        rusticdoc_core::fonts::substitutes(&wanted, &format, &hints, &catalog)
    };
    let missing_fonts: Vec<String> = font_substitutes
        .iter()
        .filter(|s| s.is_missing())
        .map(|s| s.family.clone())
        .collect();
    for substitute in font_substitutes.iter().filter(|s| s.is_missing()) {
        let family = &substitute.family;
        let instead = match &substitute.drawn_with {
            Some(face) => format!("it will be drawn in {face}"),
            None => "another font will stand in".to_string(),
        };
        let mut message = format!(
            "the template uses the font '{family}', which the service does not have; \
             {instead}, which can move line and page breaks"
        );
        if let Some(advice) = state.config.missing_font_advice() {
            message.push_str(". ");
            message.push_str(advice);
        }
        diagnostics.push(rusticdoc_template::Diagnostic {
            severity: rusticdoc_template::Severity::Warning,
            message,
            location: None,
        });
    }
    let error = diagnostics
        .iter()
        .find(|d| matches!(d.severity, rusticdoc_template::Severity::Error))
        .map(|d| match &d.location {
            Some(l) => format!("{} ({} {}: {})", d.message, l.part, l.place, l.snippet),
            None => d.message.clone(),
        });
    Ok(Json(Validation {
        ok: error.is_none(),
        template_hash: hash,
        format,
        engine,
        error,
        diagnostics: diagnostics
            .iter()
            .map(|d| serde_json::to_value(d).unwrap_or_default())
            .collect(),
        missing_fonts,
        font_substitutes,
    }))
}
