//! XML documents on their own: checking invoice and order XML against
//! EN 16931, signing it with XAdES, and ASiC-E containers.

use axum::Json;
use axum::extract::{Multipart, State};
use axum::http::HeaderMap;
use axum::response::Response;
use rusticdoc_core::Output;
use rusticdoc_core::pdfops::sign::SignOptions;
use serde::Serialize;
use utoipa::ToSchema;

use crate::error::{ApiError, ApiResult, BinaryFile, ErrorBody};
use crate::routes::form::{Form, request_id};
use crate::routes::forms::finish;
use crate::state::AppState;
use crate::webhook::Hook;

/// Multipart body of `/v1/xml/validate`.
#[derive(ToSchema)]
#[allow(dead_code)]
pub struct XmlValidateForm {
    /// One invoice or order XML, in CII or UBL syntax. A hybrid PDF is sent
    /// on when the validator reads PDFs, as the Mustang one does.
    #[schema(value_type = String, format = Binary)]
    pub files: String,
}

/// What the validator said.
#[derive(Serialize, ToSchema)]
pub struct XmlVerdict {
    /// True when the document passes.
    pub valid: bool,
    /// The validator's report, as it sent it.
    pub report: String,
}

/// Check invoice XML
///
/// Sends the document to the EN 16931 validator the operator named with
/// `RUSTICDOC_EINVOICE_VALIDATOR_URL`, and returns its verdict. A document
/// that fails is still a `200`, with `valid` false and the report saying why.
#[utoipa::path(
    post, path = "/v1/xml/validate", tag = "convert", operation_id = "xml_validate",
    request_body(content_type = "multipart/form-data", content = XmlValidateForm),
    responses(
        (status = 200, description = "The verdict", body = XmlVerdict),
        (status = 400, description = "No file, or no validator on this service", body = ErrorBody),
        (status = 502, description = "The validator could not be reached or failed", body = ErrorBody),
    ),
    security(("api_key" = []), ("bearer" = []))
)]
pub async fn validate(
    State(state): State<AppState>,
    multipart: Multipart,
) -> ApiResult<Json<XmlVerdict>> {
    let mut form = Form::read(multipart, &state).await?;
    let validator = state
        .xml_validator
        .as_ref()
        .ok_or_else(crate::validator::not_configured)?;
    if form.files.len() != 1 {
        return Err(ApiError::bad_request(
            "send one XML file, or one hybrid PDF, as 'files'",
        ));
    }
    let doc = form.files.remove(0);
    let content_type = match doc.extension().as_str() {
        "xml" => "application/xml",
        "pdf" => "application/pdf",
        _ => {
            return Err(ApiError::bad_request(format!(
                "'{}' is neither XML nor PDF",
                doc.name
            )));
        }
    };
    if content_type == "application/pdf" {
        // Sent as a PDF, the bytes skip the XML checks, so they must be one.
        rusticdoc_core::pdfops::require_pdf(&doc)?;
    }
    let verdict = validator.check(&doc.bytes, content_type).await?;
    Ok(Json(XmlVerdict {
        valid: verdict.valid,
        report: verdict.report,
    }))
}

/// Multipart body of `/v1/xml/sign`.
#[derive(ToSchema)]
#[allow(dead_code)]
pub struct XmlSignForm {
    /// One XML document. A UBL invoice or credit note takes the signature
    /// in its signature extension; other XML, as the root's last child. A
    /// CII invoice or Order-X order has no place for one: put it in an ASiC-E
    /// container with `/v1/xml/asic`.
    #[schema(value_type = String, format = Binary)]
    pub files: String,
    /// `b-b` or `b-t` (with an RFC 3161 timestamp). Default the service's
    /// `RUSTICDOC_SIGNING_LEVEL`, and `b-t` when that goes further.
    #[schema(example = "b-t")]
    pub level: Option<String>,
    /// A named key instead of the default one.
    #[schema(rename = "signingKey")]
    pub signing_key: Option<String>,
    #[schema(rename = "outputFilename")]
    pub output_filename: Option<String>,
}

/// Multipart body of `/v1/xml/asic`.
#[derive(ToSchema)]
#[allow(dead_code)]
pub struct AsicForm {
    /// The files the container holds, signed together, such as an invoice
    /// XML and its PDF. Each needs its own plain file name.
    #[schema(value_type = Vec<String>, format = Binary)]
    pub files: Vec<String>,
    /// `b-b` or `b-t`, as for `/v1/xml/sign`.
    pub level: Option<String>,
    #[schema(rename = "signingKey")]
    pub signing_key: Option<String>,
    /// File name of the container, without `.asice`. Default the first
    /// file's name.
    #[schema(rename = "outputFilename")]
    pub output_filename: Option<String>,
}

/// The signing fields an XML signature takes. The PDF ones are refused, so
/// nothing a client sends is quietly dropped.
fn xml_sign_options(form: &Form) -> ApiResult<SignOptions> {
    for name in [
        "reason",
        "location",
        "contactInfo",
        "signerName",
        "certify",
        "page",
        "x",
        "y",
        "width",
    ] {
        if form.field(name).is_some() {
            return Err(ApiError::bad_request(format!(
                "'{name}' belongs to a PDF signature; an XML signature takes 'level' and 'signingKey'"
            )));
        }
    }
    Ok(SignOptions::from_fields(&|name| {
        form.field(name).map(String::from)
    })?)
}

/// Sign XML
///
/// Signs one XML document with an enveloped XAdES signature (ETSI EN 319
/// 132-1) at `b-b` or `b-t`, with the service's key.
#[utoipa::path(
    post, path = "/v1/xml/sign", tag = "convert", operation_id = "xml_sign",
    request_body(content_type = "multipart/form-data", content = XmlSignForm),
    responses(
        (status = 200, description = "The signed XML", content_type = "application/xml", body = BinaryFile),
        (status = 400, description = "The request is wrong", body = ErrorBody),
        (status = 503, description = "Signing is not configured", body = ErrorBody),
    ),
    security(("api_key" = []), ("bearer" = []))
)]
pub async fn sign(
    State(state): State<AppState>,
    Hook(hook): Hook,
    headers: HeaderMap,
    multipart: Multipart,
) -> ApiResult<Response> {
    let mut form = Form::read(multipart, &state).await?;
    let signing = &state.engines.signing;
    if !signing.is_configured() {
        signing.key(None)?;
    }
    if form.files.len() != 1 || form.files[0].extension() != "xml" {
        return Err(ApiError::bad_request("send one XML file as 'files'"));
    }
    let doc = form.files.remove(0);
    let options = xml_sign_options(&form)?;
    signing.check_xml(&options)?;
    let name = form
        .output_name()
        .map(|s| format!("{s}.xml"))
        .unwrap_or_else(|| doc.name.clone());
    let st = state.clone();
    let job = async move {
        let signed = st
            .engines
            .signing
            .sign_xml(&doc, &options, st.config.api_timeout)
            .await?;
        Ok(Output {
            name,
            content_type: "application/xml",
            bytes: signed.bytes,
            timings: vec![("sign".into(), 0)],
        })
    };
    finish(state, hook, request_id(&headers), job).await
}

/// Make an ASiC-E container
///
/// Puts the files in an ASiC-E container (ETSI EN 319 162-1) with one
/// detached XAdES signature over all of them, at `b-b` or `b-t`. This is how
/// an XML invoice that has no place for a signature, such as a CII one, is
/// signed, together with its PDF if wanted.
#[utoipa::path(
    post, path = "/v1/xml/asic", tag = "convert", operation_id = "xml_asic",
    request_body(content_type = "multipart/form-data", content = AsicForm),
    responses(
        (status = 200, description = "The container", content_type = "application/vnd.etsi.asic-e+zip", body = BinaryFile),
        (status = 400, description = "The request is wrong", body = ErrorBody),
        (status = 503, description = "Signing is not configured", body = ErrorBody),
    ),
    security(("api_key" = []), ("bearer" = []))
)]
pub async fn asic(
    State(state): State<AppState>,
    Hook(hook): Hook,
    headers: HeaderMap,
    multipart: Multipart,
) -> ApiResult<Response> {
    let mut form = Form::read(multipart, &state).await?;
    let signing = &state.engines.signing;
    if !signing.is_configured() {
        signing.key(None)?;
    }
    let options = xml_sign_options(&form)?;
    signing.check_xml(&options)?;
    let files = std::mem::take(&mut form.files);
    let stem = form.output_name().unwrap_or_else(|| {
        files
            .first()
            .map(|f| match f.name.rsplit_once('.') {
                Some((stem, _)) if !stem.is_empty() => stem.to_string(),
                _ => f.name.clone(),
            })
            .unwrap_or_else(|| "signed".into())
    });
    let name = format!("{stem}.asice");
    let st = state.clone();
    let job = async move {
        let container = st
            .engines
            .signing
            .asic(files, &options, &name, st.config.api_timeout)
            .await?;
        Ok(Output {
            name: container.name,
            content_type: rusticdoc_core::pdfops::sign::asic::MIMETYPE,
            bytes: container.bytes,
            timings: vec![("asic".into(), 0)],
        })
    };
    finish(state, hook, request_id(&headers), job).await
}
