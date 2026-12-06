//! Checks invoice and order XML against EN 16931 with a validator the
//! operator runs, named by `RUSTICDOC_EINVOICE_VALIDATOR_URL`. The service
//! posts the document as the request body and reads the answer by its status,
//! as the KoSIT validator's daemon gives it: 2xx accepts the document, 406 or
//! 422 rejects it with the report in the body, and anything else means the
//! check could not be made.

use axum::http::StatusCode;
use rusticdoc_core::job::Step;

use crate::error::ApiError;

/// The most of a validator's report kept, in bytes. Reports in HTML run
/// long; what is past this is cut.
const MAX_REPORT: usize = 256 * 1024;

/// What the validator said of a document.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Verdict {
    pub valid: bool,
    /// The validator's report, as it sent it, cut at [`MAX_REPORT`].
    pub report: String,
}

#[derive(Clone)]
pub struct XmlValidator {
    url: String,
    client: reqwest::Client,
    /// Check every document a request embeds, asked or not.
    pub required: bool,
}

impl XmlValidator {
    /// The validator the configuration names, if any. Its address is the
    /// operator's choice, so it may be private, as a container beside the
    /// service is; it follows no redirects and uses no proxy from the
    /// environment.
    pub fn from_config(config: &rusticdoc_core::Config) -> Option<Self> {
        let url = config.einvoice_validator_url.clone()?;
        let client = reqwest::Client::builder()
            .user_agent(format!("rusticdoc/{}", rusticdoc_core::VERSION))
            .timeout(config.einvoice_validator_timeout)
            .redirect(reqwest::redirect::Policy::none())
            .no_proxy()
            .build()
            .ok()?;
        Some(Self {
            url,
            client,
            required: config.einvoice_validator_required,
        })
    }

    /// Asks the validator about one document.
    ///
    /// What goes wrong on the way is logged with the validator's address and
    /// answered without it: the address is the operator's, and may carry a
    /// token in its query.
    pub async fn check(&self, bytes: &[u8], content_type: &str) -> Result<Verdict, ApiError> {
        if content_type == "application/xml" {
            refuse_doctype(bytes)?;
        }
        let mut response = self
            .client
            .post(&self.url)
            .header(reqwest::header::CONTENT_TYPE, content_type)
            .body(bytes.to_vec())
            .send()
            .await
            .map_err(|e| self.failed(e))?;
        let status = response.status().as_u16();
        let mut report = Vec::new();
        while let Some(chunk) = response.chunk().await.map_err(|e| self.failed(e))? {
            let room = MAX_REPORT.saturating_sub(report.len());
            report.extend_from_slice(&chunk[..chunk.len().min(room)]);
            if room < chunk.len() {
                break;
            }
        }
        let report = String::from_utf8_lossy(&report).into_owned();
        match status {
            200..=299 => Ok(Verdict {
                valid: true,
                report,
            }),
            406 | 422 => Ok(Verdict {
                valid: false,
                report,
            }),
            other => {
                tracing::warn!(
                    url = %crate::webhook::redact(&self.url),
                    status = other,
                    body = %report.chars().take(500).collect::<String>(),
                    "the EN 16931 validator could not check a document"
                );
                Err(unreachable_validator(&format!("it answered {other}")))
            }
        }
    }

    /// The 502 for a validator that could not be reached or read from.
    fn failed(&self, e: reqwest::Error) -> ApiError {
        let e = e.without_url();
        tracing::warn!(
            url = %crate::webhook::redact(&self.url),
            error = %e,
            "the EN 16931 validator could not be reached"
        );
        let detail = if e.is_timeout() {
            "it did not answer in time"
        } else if e.is_connect() {
            "it could not be reached"
        } else {
            "the exchange with it failed"
        };
        unreachable_validator(detail)
    }

    /// Checks the XML each step of `steps` embeds, when the request asks or
    /// the operator requires it. A document the validator rejects is a 422
    /// with its report.
    pub async fn check_steps(&self, steps: &[Step], asked: bool) -> Result<(), ApiError> {
        if !(asked || self.required) {
            return Ok(());
        }
        for step in steps {
            let (xml, what) = match step {
                Step::Facturx { xml, .. } => (xml, "the Factur-X XML"),
                Step::Orderx { xml, .. } => (xml, "the Order-X XML"),
                Step::Ubl { xml } => (xml, "the UBL XML"),
                _ => continue,
            };
            let verdict = self.check(xml, "application/xml").await?;
            if !verdict.valid {
                return Err(rejected(what, &verdict.report));
            }
        }
        Ok(())
    }
}

/// The 422 for a document the validator rejected.
pub fn rejected(what: &str, report: &str) -> ApiError {
    ApiError::new(
        StatusCode::UNPROCESSABLE_ENTITY,
        "xml_invalid",
        format!("{what} does not pass the EN 16931 check. The validator's report:\n{report}"),
    )
}

/// Refuses XML with a document type declaration before it leaves for the
/// validator. Invoice syntaxes have none, and a declaration is how external
/// entities would reach the validator's parser. The XML must be UTF-8, and
/// say so if its declaration names an encoding: in any other encoding
/// (UTF-16, EBCDIC and the like) a declaration would not show as the bytes
/// this looks for, yet the validator would read it.
fn refuse_doctype(xml: &[u8]) -> Result<(), ApiError> {
    let not_utf8 = || ApiError::bad_request("the XML for the EN 16931 check must be UTF-8");
    let text = std::str::from_utf8(xml).map_err(|_| not_utf8())?;
    let text = text.strip_prefix('\u{feff}').unwrap_or(text);
    if text.contains('\0') {
        return Err(not_utf8());
    }
    if let Some(encoding) = declared_encoding(text)
        && !encoding.eq_ignore_ascii_case("utf-8")
    {
        return Err(not_utf8());
    }
    if text.contains("<!DOCTYPE") {
        return Err(ApiError::bad_request(
            "the XML for the EN 16931 check has a document type declaration; invoice XML has none, so remove it",
        ));
    }
    Ok(())
}

/// The encoding an XML declaration names, if there is a declaration and it
/// names one. A declaration that can't be read is taken as naming one that
/// isn't UTF-8.
fn declared_encoding(text: &str) -> Option<&str> {
    let declaration = text.strip_prefix("<?xml")?;
    let Some(end) = declaration.find("?>") else {
        return Some("");
    };
    let declaration = &declaration[..end];
    let at = declaration.find("encoding")?;
    let rest = declaration[at + "encoding".len()..].trim_start();
    let Some(rest) = rest.strip_prefix('=') else {
        return Some("");
    };
    let rest = rest.trim_start();
    let Some(quote) = rest.chars().next().filter(|c| *c == '"' || *c == '\'') else {
        return Some("");
    };
    let value = &rest[1..];
    Some(value.find(quote).map_or("", |end| &value[..end]))
}

fn unreachable_validator(detail: &str) -> ApiError {
    ApiError::new(
        StatusCode::BAD_GATEWAY,
        "validator_failed",
        format!("the EN 16931 validator could not check the document: {detail}"),
    )
}

/// The 400 for a request that asks for a check this service cannot make.
pub fn not_configured() -> ApiError {
    ApiError::bad_request(
        "this service has no EN 16931 validator; its operator names one with RUSTICDOC_EINVOICE_VALIDATOR_URL",
    )
}

/// Checks the XML in `steps` if the form asks (`validateXml`) or the operator
/// requires it.
pub async fn check_form_steps(
    state: &crate::state::AppState,
    asked: bool,
    steps: &[Step],
) -> Result<(), ApiError> {
    match &state.xml_validator {
        Some(validator) => validator.check_steps(steps, asked).await,
        None if asked && steps.iter().any(embeds_xml) => Err(not_configured()),
        None => Ok(()),
    }
}

fn embeds_xml(step: &Step) -> bool {
    matches!(
        step,
        Step::Facturx { .. } | Step::Orderx { .. } | Step::Ubl { .. }
    )
}
