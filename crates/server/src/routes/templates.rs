//! Stored templates: upload once, then render by id from any replica. They
//! are one set for the whole store.

use std::sync::Arc;

use axum::extract::{Multipart, Path, Query, Request, State};
use axum::http::{HeaderMap, HeaderName, StatusCode, header};
use axum::response::{IntoResponse, Response};
use axum::{Extension, Json};
use rusticdoc_core::store::{self, Store, StoreError, TemplateMeta, TemplatePage};
use rusticdoc_core::{Document, template};
use serde::{Deserialize, Serialize};
use utoipa::{IntoParams, ToSchema};

use crate::auth::Principal;
use crate::error::{ApiError, ApiResult, ErrorBody};
use crate::routes::form::{Form, disposition, sanitize};
use crate::state::AppState;

/// The most templates one page lists.
const MAX_PAGE: usize = 200;
const DEFAULT_PAGE: usize = 50;

/// The store, or a clear answer that this service has none.
pub fn store_of(state: &AppState) -> ApiResult<Arc<Store>> {
    state.store.clone().ok_or_else(|| {
        ApiError::new(
            StatusCode::NOT_IMPLEMENTED,
            "store_not_configured",
            "this service stores nothing until RUSTICDOC_STORE names a shared directory or bucket",
        )
    })
}

/// Reads as not found rather than as the store's failure, where the id is the
/// client's to get right.
pub fn user_store_error(e: StoreError) -> ApiError {
    match e {
        StoreError::NotFound => ApiError::new(
            StatusCode::NOT_FOUND,
            "not_found",
            "there is no such object here",
        ),
        other => other.into(),
    }
}

/// Where templates and aliases live: one set for the whole store.
pub const SCOPE: &str = store::SHARED_SCOPE;

/// The stored template a form's `templateId` names, if it names one. A form that
/// also has a `template` file is asking for two different things.
pub async fn named_in(form: &mut Form, state: &AppState) -> ApiResult<Option<Document>> {
    let Some(id) = form
        .field("templateId")
        .map(str::trim)
        .filter(|id| !id.is_empty())
    else {
        return Ok(None);
    };
    if form.by_field.contains_key("template") {
        return Err(ApiError::bad_request(
            "send a 'template' file or a 'templateId', not both",
        ));
    }
    let store = store_of(state)?;
    let (_, document) = resolve(&store, SCOPE, id).await?;
    Ok(Some(document))
}

/// The template id `reference` names: an id as it is, or an alias, as it is now
/// or as `name@version` was. A bad version is the client's to fix.
pub async fn resolve_id(store: &Store, scope: &str, reference: &str) -> ApiResult<String> {
    let reference = reference.trim();
    if store::is_template_id(reference) {
        return Ok(reference.to_string());
    }
    let (name, version) = match reference.rsplit_once('@') {
        Some((name, version)) => match version.parse::<usize>() {
            Ok(v) if v > 0 => (name, Some(v)),
            _ => {
                return Err(ApiError::bad_request(format!(
                    "'{version}' is not a version; use name@1, name@2 and so on"
                )));
            }
        },
        None => (reference, None),
    };
    if !store::is_alias_name(name) {
        return Err(ApiError::new(
            StatusCode::NOT_FOUND,
            "not_found",
            "that is neither a template id nor an alias",
        ));
    }
    match store.resolve_alias(scope, name, version).await {
        Ok(id) => Ok(id),
        Err(StoreError::NotFound) => Err(ApiError::new(
            StatusCode::NOT_FOUND,
            "not_found",
            match version {
                Some(v) => format!("there is no alias '{name}' with a version {v} here"),
                None => format!("there is no alias '{name}' here"),
            },
        )),
        Err(e) => Err(e.into()),
    }
}

/// The template `reference` names, by id or alias, with its id. An alias whose
/// template was deleted since says so.
pub async fn resolve(store: &Store, scope: &str, reference: &str) -> ApiResult<(String, Document)> {
    let id = resolve_id(store, scope, reference).await?;
    match store.template_content(scope, &id).await {
        Ok(doc) => Ok((id, doc)),
        Err(StoreError::NotFound) if !store::is_template_id(reference.trim()) => {
            Err(ApiError::new(
                StatusCode::NOT_FOUND,
                "not_found",
                format!(
                    "'{}' names template {id}, which has been deleted",
                    reference.trim()
                ),
            ))
        }
        Err(e) => Err(user_store_error(e)),
    }
}

/// Stored partials `partials_for` looks up at once.
const LOOKUPS_AT_ONCE: usize = 8;

/// Office templates whose tags `office_tags` keeps at once.
const OFFICE_TAGS_KEPT: usize = 256;

/// The tags of an Office template, read in a render worker: the file is the
/// client's, and opening it is what the workers are for.
async fn office_tags(state: &AppState, template: &Document) -> ApiResult<Arc<Vec<String>>> {
    use sha2::{Digest, Sha256};
    let key: [u8; 32] = Sha256::digest(&template.bytes).into();
    if let Some(tags) = state.office_tags.lock().expect("office tags").get(&key) {
        return Ok(tags.clone());
    }
    let tags = Arc::new(
        state
            .pipeline
            .renderer()
            .tags(template, state.config.api_timeout)
            .await?,
    );
    let mut kept = state.office_tags.lock().expect("office tags");
    if kept.len() >= OFFICE_TAGS_KEPT {
        kept.clear();
    }
    kept.insert(key, tags.clone());
    Ok(tags)
}

/// A partial found for a name: its text, and where it came from.
struct Found {
    text: String,
    stored: bool,
}

/// Looks `name` up among the stored templates: an id, an alias or
/// `alias@version`. `None` when it is none of those.
async fn stored_partial(state: &AppState, name: &str) -> ApiResult<Option<String>> {
    let reference = name.trim();
    if !store::is_template_id(reference)
        && !store::is_alias_name(reference.split('@').next().unwrap_or(""))
    {
        return Ok(None);
    }
    let Some(store) = state.store.clone() else {
        return Ok(None);
    };
    let doc = match resolve(&store, SCOPE, reference).await {
        Ok((_, doc)) => doc,
        Err(e) if e.status == StatusCode::NOT_FOUND => return Ok(None),
        Err(e) => return Err(e),
    };
    if !template::is_text_template(&doc.extension()) {
        return Err(ApiError::bad_request(format!(
            "{name:?} is a stored {} template; a partial is a text template",
            doc.extension()
        )));
    }
    String::from_utf8(doc.bytes.to_vec())
        .map(Some)
        .map_err(|_| ApiError::bad_request(format!("partial {name:?} is not UTF-8 text")))
}

/// Puts the text of each template `template` includes, imports or extends
/// into `options.partials`, and of each template those use in turn. A
/// `partials` file part the request sent answers for its file name; any
/// other name is a stored template's id or alias, as `templateId` takes.
/// Parts the templates never name are dropped, unless a tag picks its
/// partial from a variable. Names at the same depth are looked up together.
///
/// With `notes`, says there which sent parts stand in for a stored template
/// of the same name, for validation to report.
pub async fn partials_for(
    form: &mut Form,
    state: &AppState,
    template: &Document,
    options: &mut rusticdoc_template::RenderOptions,
    notes: Option<&mut Vec<String>>,
) -> ApiResult<()> {
    use rusticdoc_template::partials::{self, MAX_DEPTH, MAX_PARTIAL_BYTES, MAX_PARTIALS};
    let mut sent = std::collections::BTreeMap::new();
    for doc in form.take_field("partials") {
        // A name need not end in a text extension: it is what the template
        // calls it, such as an alias. Office files and PDFs are not partials.
        let ext = doc.extension();
        if template::is_office_format(&ext) || ext == "pdf" {
            return Err(ApiError::bad_request(format!(
                "partial {:?} is not a text template; send .txt, .html, .xml or another text format",
                doc.name
            )));
        }
        let text = String::from_utf8(doc.bytes.to_vec()).map_err(|_| {
            ApiError::bad_request(format!("partial {:?} is not UTF-8 text", doc.name))
        })?;
        sent.insert(doc.name.clone(), text);
    }
    let ext = template.extension();
    let source = if template::is_office_format(&ext) {
        if sent.is_empty() && state.store.is_none() {
            // Nowhere to find a partial: a template that uses one fails at
            // its render, naming it, without reading the file twice.
            String::new()
        } else {
            office_tags(state, template).await?.join("\n")
        }
    } else if template::is_text_template(&ext) {
        String::from_utf8_lossy(&template.bytes).into_owned()
    } else {
        String::new()
    };
    let too_many = || {
        ApiError::bad_request(format!(
            "a template may use at most {MAX_PARTIALS} partials holding {MAX_PARTIAL_BYTES} bytes together"
        ))
    };
    // Lookups of stored partials so far, found or not, and the bytes found.
    let mut tried = 0usize;
    let mut bytes = 0usize;
    let mut by_variable = partials::picks_by_variable(&source);
    let mut found: std::collections::BTreeMap<String, Found> = std::collections::BTreeMap::new();
    let mut level = partials::referenced(&source);
    let mut depth = 1;
    while !level.is_empty() {
        if depth > MAX_DEPTH {
            return Err(ApiError::bad_request(format!(
                "partials go more than {MAX_DEPTH} deep, at {:?}",
                level[0].name
            )));
        }
        let mut new_names = Vec::new();
        let mut wanted: Vec<partials::Use> = Vec::new();
        for usage in level {
            if found.contains_key(&usage.name) || wanted.iter().any(|w| w.name == usage.name) {
                continue;
            }
            match sent.get(&usage.name) {
                Some(text) => {
                    let text = text.clone();
                    bytes += text.len();
                    new_names.push(usage.name.clone());
                    found.insert(
                        usage.name,
                        Found {
                            text,
                            stored: false,
                        },
                    );
                }
                None => wanted.push(usage),
            }
        }
        // Bounded before anything is looked up: a template can name any
        // number of partials, and each lookup reads the store. Names found
        // nowhere count too, so they can't be used to read it for nothing.
        tried += wanted.len();
        if found.len() + tried > MAX_PARTIALS {
            return Err(too_many());
        }
        let mut looked_up: Vec<Option<String>> = Vec::with_capacity(wanted.len());
        for chunk in wanted.chunks(LOOKUPS_AT_ONCE) {
            looked_up.extend(
                futures_util::future::try_join_all(
                    chunk.iter().map(|usage| stored_partial(state, &usage.name)),
                )
                .await?,
            );
        }
        for (usage, text) in wanted.into_iter().zip(looked_up) {
            match text {
                Some(text) => {
                    bytes += text.len();
                    if bytes > MAX_PARTIAL_BYTES {
                        return Err(too_many());
                    }
                    new_names.push(usage.name.clone());
                    found.insert(usage.name, Found { text, stored: true });
                }
                // `ignore missing`: the render prints nothing for it.
                None if usage.optional => {}
                None => {
                    return Err(ApiError::new(
                        StatusCode::UNPROCESSABLE_ENTITY,
                        "template_error",
                        format!(
                            "the template uses {:?}, which is neither a 'partials' part of the request nor a stored template's id or alias",
                            usage.name
                        ),
                    ));
                }
            }
        }
        level = Vec::new();
        for name in &new_names {
            let text = &found[name].text;
            by_variable |= partials::picks_by_variable(text);
            level.extend(partials::referenced(text));
        }
        depth += 1;
    }
    if by_variable {
        // Which part a variable names is only known at render: keep them all.
        for (name, text) in sent {
            found.entry(name).or_insert(Found {
                text,
                stored: false,
            });
        }
    }
    let bytes: usize = found.values().map(|p| p.text.len()).sum();
    if found.len() > MAX_PARTIALS || bytes > MAX_PARTIAL_BYTES {
        return Err(too_many());
    }
    if let Some(notes) = notes {
        let sent_names: Vec<&String> = found
            .iter()
            .filter(|(_, p)| !p.stored)
            .map(|(name, _)| name)
            .collect();
        let stored = futures_util::future::join_all(
            sent_names.iter().map(|name| stored_partial(state, name)),
        )
        .await;
        for (name, stored) in sent_names.into_iter().zip(stored) {
            if matches!(stored, Ok(Some(_))) {
                notes.push(format!(
                    "the 'partials' part {name:?} stands in for the stored template of the same name"
                ));
            }
        }
    }
    options.partials = found.into_iter().map(|(name, p)| (name, p.text)).collect();
    Ok(())
}

/// The multipart form `POST /v1/templates` accepts.
#[derive(ToSchema)]
#[allow(dead_code)]
pub struct TemplateUploadForm {
    /// The template: DOCX, XLSX, PPTX, ODT, ODS, ODP, PDF or a text format.
    #[schema(value_type = String, format = Binary)]
    pub template: String,
    /// A name for it, in place of the file's. The extension stays the file's.
    pub name: Option<String>,
}

/// A stored template.
#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
#[allow(dead_code)]
pub struct TemplateSchema {
    /// Pass as `templateId` to `/v1/render`, `/v1/render/batch` or `/v1/templates/validate`,
    /// or point an alias at it with `PUT /v1/aliases/{name}`.
    #[schema(example = "01966f3e-7c1a-7d3c-9a44-1d2f5a6b7c8d")]
    pub id: String,
    #[schema(example = "invoice.docx")]
    pub name: String,
    #[schema(example = "docx")]
    pub format: String,
    pub size: u64,
    /// Hex SHA-256 of the content.
    pub sha256: String,
    /// RFC 3339.
    pub created_at: String,
}

/// One page of templates.
#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
#[allow(dead_code)]
pub struct TemplateList {
    pub templates: Vec<TemplateSchema>,
    /// Pass as `cursor` for the next page. Absent on the last.
    pub next_cursor: Option<String>,
}

#[derive(Deserialize, IntoParams)]
pub struct ListParams {
    /// How many to return, up to 200. Default 50.
    pub limit: Option<usize>,
    /// `nextCursor` from the page before.
    pub cursor: Option<String>,
}

/// Why a file cannot be a template, before anything is stored.
async fn check(state: &AppState, doc: &Document) -> ApiResult<()> {
    let format = doc.extension();
    let known = template::is_office_format(&format)
        || template::is_text_template(&format)
        || format == "pdf";
    if !known {
        return Err(ApiError::bad_request(format!(
            "'{format}' is not a template format; use {}, {} or pdf",
            template::OFFICE_FORMATS.join(", "),
            template::TEXT_FORMATS.join(", "),
        )));
    }
    if format == "pdf" {
        rusticdoc_core::pdfops::require_pdf(doc)?;
        return Ok(());
    }
    let found = state
        .pipeline
        .renderer()
        .check_syntax(doc, state.config.api_timeout)
        .await?;
    let errors: Vec<String> = found
        .iter()
        .filter(|d| d.severity == rusticdoc_template::Severity::Error)
        .take(5)
        .map(|d| d.message.clone())
        .collect();
    if errors.is_empty() {
        Ok(())
    } else {
        Err(ApiError::new(
            StatusCode::UNPROCESSABLE_ENTITY,
            "template_error",
            errors.join("; "),
        ))
    }
}

/// Upload a template
///
/// Stores a template and returns its id. Syntax is checked now, without data, so a
/// broken template is refused here rather than at its first render. The content
/// never changes: to change a template, store the new one and use its id.
#[utoipa::path(
    post, path = "/v1/templates", tag = "templates", operation_id = "uploadTemplate",
    request_body(content_type = "multipart/form-data", content = TemplateUploadForm),
    responses(
        (status = 201, description = "Stored", body = TemplateSchema),
        (status = 400, description = "Not a template format", body = ErrorBody),
        (status = 403, description = "The store's quota is used up", body = ErrorBody),
        (status = 413, description = "Too large", body = ErrorBody),
        (status = 422, description = "The template has syntax errors", body = ErrorBody),
        (status = 501, description = "RUSTICDOC_STORE is not set", body = ErrorBody),
        (status = 503, description = "The store cannot be reached", body = ErrorBody),
    ),
    security(("api_key" = []), ("bearer" = []))
)]
pub async fn upload(
    State(state): State<AppState>,
    Extension(principal): Extension<Principal>,
    multipart: Multipart,
) -> ApiResult<Response> {
    let store = store_of(&state)?;
    let mut form = Form::read(multipart, &state).await?;
    let doc = match form.files.len() {
        1 => form.files.remove(0),
        0 => {
            return Err(ApiError::bad_request(
                "no file in the form; send the template",
            ));
        }
        _ => return Err(ApiError::bad_request("send one template at a time")),
    };
    if doc.bytes.len() > state.config.max_template_bytes {
        return Err(ApiError::new(
            StatusCode::PAYLOAD_TOO_LARGE,
            "template_too_large",
            format!(
                "the template is {} bytes; the limit is {}",
                doc.bytes.len(),
                state.config.max_template_bytes
            ),
        ));
    }
    // A chosen name changes what it is called, never what format it is.
    let doc = match form.field("name").map(sanitize).filter(|n| !n.is_empty()) {
        Some(name) if !doc.extension().is_empty() => {
            let stem = name
                .strip_suffix(&format!(".{}", doc.extension()))
                .unwrap_or(&name);
            Document::new(format!("{stem}.{}", doc.extension()), doc.bytes.clone())
        }
        _ => doc,
    };
    check(&state, &doc).await?;

    let scope = SCOPE;
    let usage = store.template_usage(scope).await?;
    if usage.count >= state.config.max_templates
        || usage.bytes + doc.bytes.len() as u64 > state.config.max_template_storage
    {
        return Err(ApiError::new(
            StatusCode::FORBIDDEN,
            "quota_exceeded",
            format!(
                "the store holds {} templates of {} bytes; the limits are {} and {}",
                usage.count,
                usage.bytes,
                state.config.max_templates,
                state.config.max_template_storage
            ),
        ));
    }
    let meta = store.put_template(scope, &doc).await?;
    tracing::info!(
        log_type = "audit", action = "template.upload", caller = %principal.0,
        template = %meta.id, size = meta.size, "template stored"
    );
    let root = state.config.root_path.trim_end_matches('/');
    Ok((
        StatusCode::CREATED,
        [(header::LOCATION, format!("{root}/v1/templates/{}", meta.id))],
        Json(meta),
    )
        .into_response())
}

/// List templates
///
/// Lists the stored templates, oldest first.
#[utoipa::path(
    get, path = "/v1/templates", tag = "templates", operation_id = "listTemplates",
    params(ListParams),
    responses(
        (status = 200, description = "A page of templates", body = TemplateList),
        (status = 501, description = "RUSTICDOC_STORE is not set", body = ErrorBody),
        (status = 503, description = "The store cannot be reached", body = ErrorBody),
    ),
    security(("api_key" = []), ("bearer" = []))
)]
pub async fn list(
    State(state): State<AppState>,
    Query(params): Query<ListParams>,
) -> ApiResult<Json<TemplatePage>> {
    let store = store_of(&state)?;
    let limit = params.limit.unwrap_or(DEFAULT_PAGE).clamp(1, MAX_PAGE);
    let page = store
        .list_templates(SCOPE, limit, params.cursor.as_deref())
        .await?;
    Ok(Json(page))
}

/// Get a template
///
/// One template's details.
#[utoipa::path(
    get, path = "/v1/templates/{id}", tag = "templates", operation_id = "getTemplate",
    params(("id" = String, Path, description = "The template's id, or an alias as `name` or `name@version`")),
    responses(
        (status = 200, description = "The template", body = TemplateSchema),
        (status = 404, description = "No such template", body = ErrorBody),
        (status = 501, description = "RUSTICDOC_STORE is not set", body = ErrorBody),
        (status = 503, description = "The store cannot be reached", body = ErrorBody),
    ),
    security(("api_key" = []), ("bearer" = []))
)]
pub async fn show(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> ApiResult<Json<TemplateMeta>> {
    let store = store_of(&state)?;
    let scope = SCOPE;
    let id = resolve_id(&store, scope, &id).await?;
    let meta = store
        .template_meta(scope, &id)
        .await
        .map_err(user_store_error)?;
    Ok(Json(meta))
}

/// Download a template
///
/// Downloads a template as it was uploaded.
#[utoipa::path(
    get, path = "/v1/templates/{id}/content", tag = "templates", operation_id = "downloadTemplate",
    params(("id" = String, Path, description = "The template's id, or an alias as `name` or `name@version`")),
    responses(
        (status = 200, description = "The file", content_type = "application/octet-stream", body = crate::error::BinaryFile),
        (status = 404, description = "No such template", body = ErrorBody),
        (status = 501, description = "RUSTICDOC_STORE is not set", body = ErrorBody),
        (status = 503, description = "The store cannot be reached", body = ErrorBody),
    ),
    security(("api_key" = []), ("bearer" = []))
)]
pub async fn content(State(state): State<AppState>, Path(id): Path<String>) -> ApiResult<Response> {
    let store = store_of(&state)?;
    let (_, doc) = resolve(&store, SCOPE, &id).await?;
    // Always a download: a stored HTML template must not run on this origin.
    Ok((
        [
            (header::CONTENT_TYPE, "application/octet-stream".to_string()),
            (header::CONTENT_DISPOSITION, disposition(&doc.name)),
        ],
        doc.bytes,
    )
        .into_response())
}

/// Delete a template
///
/// Deletes a template. Every replica stops serving it at once.
#[utoipa::path(
    delete, path = "/v1/templates/{id}", tag = "templates", operation_id = "deleteTemplate",
    params(("id" = String, Path, description = "The template's id")),
    responses(
        (status = 204, description = "Deleted"),
        (status = 404, description = "No such template", body = ErrorBody),
        (status = 501, description = "RUSTICDOC_STORE is not set", body = ErrorBody),
        (status = 503, description = "The store cannot be reached", body = ErrorBody),
    ),
    security(("api_key" = []), ("bearer" = []))
)]
pub async fn remove(
    State(state): State<AppState>,
    Extension(principal): Extension<Principal>,
    Path(id): Path<String>,
) -> ApiResult<StatusCode> {
    let store = store_of(&state)?;
    store
        .delete_template(SCOPE, &id)
        .await
        .map_err(user_store_error)?;
    tracing::info!(
        log_type = "audit", action = "template.delete", caller = %principal.0,
        template = %id, "template deleted"
    );
    Ok(StatusCode::NO_CONTENT)
}

/// A template another template's tags name: what `include`, `import`,
/// `from` and `extends` give, written as text.
#[derive(Serialize, ToSchema)]
pub struct PartialUse {
    /// The name, as the tag writes it.
    #[schema(example = "money")]
    pub name: String,
    /// Every tag naming it says `ignore missing`, so it may be missing.
    pub optional: bool,
}

/// The partials a template's tags name, from its tags.
fn partial_uses(tags: &[String]) -> (Vec<PartialUse>, bool) {
    let source = tags.join("\n");
    let uses = rusticdoc_template::partials::referenced(&source)
        .into_iter()
        .map(|u| PartialUse {
            name: u.name,
            optional: u.optional,
        })
        .collect();
    (
        uses,
        rusticdoc_template::partials::picks_by_variable(&source),
    )
}

/// What a stored template reads from its data.
#[derive(Serialize, ToSchema)]
#[serde(rename_all = "camelCase")]
pub struct TemplateVariables {
    /// The template's id, also when it was asked for by alias.
    pub template_id: String,
    #[schema(example = "docx")]
    pub format: String,
    /// Every path the template reads, parents first: `customer.name`, `items`
    /// (an array), `items[].price`. For a PDF form, its fields' names and the
    /// tags in their values; tags in annotations are not listed.
    pub variables: Vec<crate::variables::Variable>,
    /// Data of the right shape, with empty strings where values go.
    #[schema(value_type = Object)]
    pub example: serde_json::Value,
    /// The other templates its tags name, which a render looks up as
    /// `partials` parts or stored templates. Not those they name in turn.
    pub partials: Vec<PartialUse>,
    /// A tag picks its partial from a variable, as in `{% include page %}`.
    pub partials_by_variable: bool,
}

/// List a template's variables
///
/// Lists the data a template reads: each path, which paths are arrays it loops
/// over, and the fields it reads from their items, with a skeleton of data.
/// Read from the template's tags, so a path built at render time, such as
/// `row[column]`, is listed only as far as it is written.
#[utoipa::path(
    get, path = "/v1/templates/{id}/variables", tag = "templates", operation_id = "templateVariables",
    params(("id" = String, Path, description = "The template's id, or an alias as `name` or `name@version`")),
    responses(
        (status = 200, description = "What the template reads", body = TemplateVariables),
        (status = 404, description = "No such template", body = ErrorBody),
        (status = 422, description = "The template has syntax errors", body = ErrorBody),
        (status = 501, description = "RUSTICDOC_STORE is not set", body = ErrorBody),
        (status = 503, description = "The store cannot be reached", body = ErrorBody),
    ),
    security(("api_key" = []), ("bearer" = []))
)]
pub async fn variables(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> ApiResult<Json<TemplateVariables>> {
    let store = store_of(&state)?;
    let (id, doc) = resolve(&store, SCOPE, &id).await?;
    let (found, partials, partials_by_variable) = read_variables(&state, &doc).await?;
    Ok(Json(TemplateVariables {
        template_id: id,
        format: doc.extension(),
        variables: found.variables,
        example: found.example,
        partials,
        partials_by_variable,
    }))
}

/// What a template sent as a file reads from its data.
#[derive(Serialize, ToSchema)]
pub struct DraftVariables {
    #[schema(example = "docx")]
    pub format: String,
    /// Every path the template reads, parents first, as for a stored
    /// template.
    pub variables: Vec<crate::variables::Variable>,
    /// Data of the right shape, with empty strings where values go.
    #[schema(value_type = Object)]
    pub example: serde_json::Value,
    /// The other templates its tags name, as for a stored template.
    pub partials: Vec<PartialUse>,
    /// A tag picks its partial from a variable, as in `{% include page %}`.
    #[serde(rename = "partialsByVariable")]
    pub partials_by_variable: bool,
}

/// The form `POST /v1/templates/variables` takes.
#[derive(ToSchema)]
#[allow(dead_code)]
pub struct DraftVariablesForm {
    /// The template: Office, text, HTML or a PDF form.
    #[schema(value_type = String, format = Binary)]
    pub template: Vec<u8>,
}

/// List a file's variables
///
/// Lists the data a template sent as a file reads, as
/// `GET /v1/templates/{id}/variables` does for a stored one, without storing
/// it. Needs no store.
#[utoipa::path(
    post, path = "/v1/templates/variables", tag = "templates", operation_id = "draftVariables",
    request_body(content((DraftVariablesForm = "multipart/form-data"))),
    responses(
        (status = 200, description = "What the template reads", body = DraftVariables),
        (status = 400, description = "The request has no template file", body = ErrorBody),
        (status = 422, description = "The template has syntax errors", body = ErrorBody),
    ),
    security(("api_key" = []), ("bearer" = []))
)]
pub async fn draft_variables(
    State(state): State<AppState>,
    req: Request,
) -> ApiResult<Json<DraftVariables>> {
    let mut form = Form::from_request(req, &state).await?;
    let doc = form.require_file("the template as a 'template' file")?;
    let (found, partials, partials_by_variable) = read_variables(&state, &doc).await?;
    Ok(Json(DraftVariables {
        format: doc.extension(),
        variables: found.variables,
        example: found.example,
        partials,
        partials_by_variable,
    }))
}

/// The paths a template reads: a PDF form's fields and the tags in their
/// values, or the tags of any other template. Then the partials those tags
/// name, and whether one is picked from a variable.
async fn read_variables(
    state: &AppState,
    doc: &Document,
) -> ApiResult<(crate::variables::Variables, Vec<PartialUse>, bool)> {
    if doc.extension() == "pdf" {
        rusticdoc_core::pdfops::require_pdf(doc)?;
        let bytes = doc.bytes.clone();
        let fields = rusticdoc_core::pdfops::blocking(state.config.api_timeout, move |_| {
            rusticdoc_core::pdfform::fields(&bytes)
        })
        .await?;
        let fields: Vec<(String, Option<String>)> =
            fields.into_iter().map(|f| (f.name, f.value)).collect();
        let found = analysed(move || crate::variables::analyse_form(&fields)).await?;
        Ok((found, Vec::new(), false))
    } else {
        let tags = state
            .pipeline
            .renderer()
            .tags(doc, state.config.api_timeout)
            .await?;
        let (partials, by_variable) = partial_uses(&tags);
        let found = analysed(move || crate::variables::analyse(&tags)).await?;
        Ok((found, partials, by_variable))
    }
}

/// Runs the analysis off the request threads, since it is all computation, and
/// turns its refusal of a template that names too much into a 422.
async fn analysed(
    work: impl FnOnce() -> Result<crate::variables::Variables, crate::variables::TooMany>
    + Send
    + 'static,
) -> ApiResult<crate::variables::Variables> {
    tokio::task::spawn_blocking(work)
        .await
        .map_err(|e| ApiError::new(StatusCode::INTERNAL_SERVER_ERROR, "io_error", e.to_string()))?
        .map_err(|e| {
            ApiError::new(
                StatusCode::UNPROCESSABLE_ENTITY,
                "template_error",
                e.to_string(),
            )
        })
}

/// The fields `POST /v1/templates/{id}/preview` accepts, as JSON or as a
/// multipart form.
#[derive(ToSchema)]
#[allow(dead_code)]
pub struct PreviewForm {
    /// Sample data the template sees as its root.
    #[schema(example = json!({"customer": {"name": "Ada"}}))]
    pub data: Option<serde_json::Value>,
    /// Visible as `ctx`.
    pub ctx: Option<serde_json::Value>,
    /// The page to draw, from 1. Default 1.
    pub page: Option<u32>,
    /// The image's width in pixels, from 16 to 2000; the height follows the
    /// page. Default 800. Send this or `dpi`.
    pub width: Option<u32>,
    /// Draw at this resolution, from 18 to 300, as large as the page is. An
    /// image may not pass 4000 pixels on a side.
    pub dpi: Option<u32>,
    /// What turns HTML into PDF: `fagus` (default) or `libreoffice`.
    #[schema(rename = "htmlEngine")]
    pub html_engine: Option<String>,
    /// A ZIP of images and stylesheets the template may name, as on `/v1/render`.
    /// Multipart only.
    #[schema(rename = "assetLibrary", value_type = String, format = Binary, required = false)]
    pub asset_library: Option<String>,
    /// The hex SHA-256 of an `assetLibrary` this caller sent recently, in place of
    /// the file.
    #[schema(rename = "assetLibraryHash")]
    pub asset_library_hash: Option<String>,
    /// A ZIP of fonts the template may use, as on `/v1/render`. Multipart only.
    #[schema(rename = "fontLibrary", value_type = String, format = Binary, required = false)]
    pub font_library: Option<String>,
    /// The hex SHA-256 of a `fontLibrary` this caller sent recently, in place of
    /// the file.
    #[schema(rename = "fontLibraryHash")]
    pub font_library_hash: Option<String>,
}

/// Preview a template
///
/// Renders a stored template with sample data and draws one page as a PNG,
/// for checking a template without opening the document. Office templates
/// convert with LibreOffice, HTML with its HTML engine, and PDF forms are filled;
/// poppler's `pdftoppm` draws the page. The page count is in `X-Page-Count`.
#[utoipa::path(
    post, path = "/v1/templates/{id}/preview", tag = "templates", operation_id = "previewTemplate",
    params(("id" = String, Path, description = "The template's id, or an alias as `name` or `name@version`")),
    request_body(content(
        (PreviewForm = "application/json"),
        (PreviewForm = "multipart/form-data"),
    )),
    responses(
        (status = 200, description = "The page as a PNG", content_type = "image/png", body = crate::error::BinaryFile,
            headers(("X-Page-Count" = u32, description = "How many pages the rendered document has"))),
        (status = 400, description = "The request is wrong, or the page does not exist", body = ErrorBody),
        (status = 404, description = "No such template", body = ErrorBody),
        (status = 422, description = "The template failed to render", body = ErrorBody),
        (status = 501, description = "RUSTICDOC_STORE is not set", body = ErrorBody),
        (status = 503, description = "pdftoppm or LibreOffice is unavailable, or the request timed out", body = ErrorBody),
    ),
    security(("api_key" = []), ("bearer" = []))
)]
pub async fn preview(
    State(state): State<AppState>,
    Extension(principal): Extension<Principal>,
    Path(id): Path<String>,
    req: Request,
) -> ApiResult<Response> {
    let store = store_of(&state)?;
    let ask = PreviewAsk::read(&state, &principal, req).await?;
    let (_, template) = resolve(&store, SCOPE, &id).await?;
    ask.draw(&state, template).await
}

/// The form `POST /v1/templates/preview` takes: the fields of
/// [`PreviewForm`], and the template as a file.
#[derive(ToSchema)]
#[allow(dead_code)]
pub struct DraftPreviewForm {
    /// The template: Office, text, HTML or a PDF form.
    #[schema(value_type = String, format = Binary)]
    pub template: Vec<u8>,
    /// Text templates this one may `include`, `import` or `extends`, each
    /// found by its whole file name, folders included (`parts/footer.txt`). A
    /// name no part answers is looked up as a stored template's alias or id.
    /// Parts no template names are dropped. At most 64 partials and 4 MiB.
    #[schema(value_type = Vec<String>, format = Binary, required = false)]
    pub partials: Option<Vec<String>>,
    /// Sample data the template sees as its root, as JSON text.
    #[schema(example = json!({"customer": {"name": "Ada"}}))]
    pub data: Option<serde_json::Value>,
    /// Visible as `ctx`, as JSON text.
    pub ctx: Option<serde_json::Value>,
    /// The page to draw, from 1. Default 1.
    pub page: Option<u32>,
    /// The image's width in pixels, from 16 to 2000; the height follows the
    /// page. Default 800. Send this or `dpi`.
    pub width: Option<u32>,
    /// Draw at this resolution, from 18 to 300, as large as the page is. An
    /// image may not pass 4000 pixels on a side.
    pub dpi: Option<u32>,
    /// What turns HTML into PDF: `fagus` (default) or `libreoffice`.
    #[schema(rename = "htmlEngine")]
    pub html_engine: Option<String>,
    /// A ZIP of images and stylesheets the template may name, as on `/v1/render`.
    #[schema(rename = "assetLibrary", value_type = String, format = Binary, required = false)]
    pub asset_library: Option<String>,
    /// The hex SHA-256 of an `assetLibrary` this caller sent recently, in place of
    /// the file.
    #[schema(rename = "assetLibraryHash")]
    pub asset_library_hash: Option<String>,
    /// A ZIP of fonts the template may use, as on `/v1/render`.
    #[schema(rename = "fontLibrary", value_type = String, format = Binary, required = false)]
    pub font_library: Option<String>,
    /// The hex SHA-256 of a `fontLibrary` this caller sent recently, in place of
    /// the file.
    #[schema(rename = "fontLibraryHash")]
    pub font_library_hash: Option<String>,
}

/// Preview a file
///
/// Renders a template sent as a file with sample data and draws one page as a
/// PNG, as `POST /v1/templates/{id}/preview` does for a stored one, without
/// storing it. Needs no store. The page count is in `X-Page-Count`.
#[utoipa::path(
    post, path = "/v1/templates/preview", tag = "templates", operation_id = "previewDraft",
    request_body(content((DraftPreviewForm = "multipart/form-data"))),
    responses(
        (status = 200, description = "The page as a PNG", content_type = "image/png", body = crate::error::BinaryFile,
            headers(("X-Page-Count" = u32, description = "How many pages the rendered document has"))),
        (status = 400, description = "The request is wrong, has no template file, or the page does not exist", body = ErrorBody),
        (status = 422, description = "The template failed to render", body = ErrorBody),
        (status = 503, description = "pdftoppm or LibreOffice is unavailable, or the request timed out", body = ErrorBody),
    ),
    security(("api_key" = []), ("bearer" = []))
)]
pub async fn draft_preview(
    State(state): State<AppState>,
    Extension(principal): Extension<Principal>,
    req: Request,
) -> ApiResult<Response> {
    let mut ask = PreviewAsk::read(&state, &principal, req).await?;
    let template = ask.form.require_file("the template as a 'template' file")?;
    ask.draw(&state, template).await
}

/// The header that asks for a line of text drawn across the page.
const PREVIEW_MARK: &str = "x-preview-mark";
/// The longest a preview's mark may be.
const MAX_PREVIEW_MARK: usize = 64;

/// The request's `X-Preview-Mark`: one line of 1 to 64 printable ASCII
/// characters. In a header, so that a service in front of this one can mark
/// the previews it hands out whatever the form it passes on says. A value that
/// cannot be drawn is refused, never left out.
fn preview_mark(headers: &HeaderMap) -> ApiResult<Option<String>> {
    let mut sent = headers.get_all(PREVIEW_MARK).iter();
    let Some(value) = sent.next() else {
        return Ok(None);
    };
    let text = value.to_str().unwrap_or("").trim();
    let fits = (1..=MAX_PREVIEW_MARK).contains(&text.len())
        && text.bytes().all(|b| b == b' ' || b.is_ascii_graphic());
    if !fits || sent.next().is_some() {
        return Err(ApiError::bad_request(format!(
            "'X-Preview-Mark' is one line of 1 to {MAX_PREVIEW_MARK} printable ASCII characters"
        )));
    }
    Ok(Some(text.to_string()))
}

/// The header that says how strongly the mark is drawn.
const PREVIEW_MARK_OPACITY: &str = "x-preview-mark-opacity";
/// How strongly a mark is drawn when the request does not say.
const DEFAULT_MARK_OPACITY: f32 = 0.4;
/// The faintest a mark may be asked for. Below this it can no longer be seen
/// on a white page, and a mark nobody can see is no mark.
const MIN_MARK_OPACITY: f32 = 0.05;

/// The request's `X-Preview-Mark-Opacity`: a number from 0.05 (barely there)
/// to 1 (solid), for a mark that should not get in the way of reading the
/// page. Without the header a mark is drawn as it always was. A value outside
/// the range is refused, never rounded into it.
fn preview_mark_opacity(headers: &HeaderMap) -> ApiResult<f32> {
    let mut sent = headers.get_all(PREVIEW_MARK_OPACITY).iter();
    let Some(value) = sent.next() else {
        return Ok(DEFAULT_MARK_OPACITY);
    };
    let text = value.to_str().unwrap_or("").trim();
    // Plain decimals only: `f32::from_str` would also take `inf`, `nan` and
    // exponents, none of which a caller means here.
    let plain = !text.is_empty()
        && text.len() <= 8
        && text.bytes().all(|b| b.is_ascii_digit() || b == b'.');
    match text.parse::<f32>() {
        Ok(n) if plain && sent.next().is_none() && (MIN_MARK_OPACITY..=1.0).contains(&n) => Ok(n),
        _ => Err(ApiError::bad_request(format!(
            "'X-Preview-Mark-Opacity' is a number from {MIN_MARK_OPACITY} to 1"
        ))),
    }
}

/// The header that says how sharp a preview may be at most.
const PREVIEW_MAX_DPI: &str = "x-preview-max-dpi";

/// The request's `X-Preview-Max-Dpi`: a whole number from 18 to 300. A
/// preview is then drawn at no more than that resolution, whatever `width` or
/// `dpi` the form asks for: lowered to it, never refused. In a header for the
/// reason the mark is: a service in front of this one sets it, and a form it
/// passes on cannot ask for more.
fn preview_max_dpi(headers: &HeaderMap) -> ApiResult<Option<u32>> {
    let mut sent = headers.get_all(PREVIEW_MAX_DPI).iter();
    let Some(value) = sent.next() else {
        return Ok(None);
    };
    match crate::preview::parse_max_dpi(value.to_str().unwrap_or("")) {
        Some(n) if sent.next().is_none() => Ok(Some(n)),
        _ => Err(ApiError::bad_request(format!(
            "'X-Preview-Max-Dpi' is a whole number from {} to {}",
            crate::preview::MIN_DPI,
            crate::preview::MAX_DPI
        ))),
    }
}

/// What a preview asks for, read and checked before the template is found.
struct PreviewAsk {
    /// The text to draw across the page, when the request asked for a mark.
    mark: Option<String>,
    /// How strongly the mark is drawn, from 0.05 to 1.
    mark_opacity: f32,
    /// The highest resolution the page may be drawn at, when the request set one.
    max_dpi: Option<u32>,
    form: Form,
    data: serde_json::Value,
    ctx: serde_json::Value,
    render_choices: rusticdoc_template::RenderOptions,
    page: u32,
    size: crate::preview::Size,
    started: std::time::Instant,
}

impl PreviewAsk {
    async fn read(state: &AppState, caller: &Principal, req: Request) -> ApiResult<Self> {
        // Before any work: without the drawing engine none of it is any use.
        if state.config.pdftoppm_bin.is_none() {
            return Err(ApiError::new(
                StatusCode::SERVICE_UNAVAILABLE,
                "engine_unavailable",
                "previews need poppler's pdftoppm, which this service does not have; set RUSTICDOC_PDFTOPPM_BIN",
            ));
        }
        let started = std::time::Instant::now();
        let mark = preview_mark(req.headers())?;
        let mark_opacity = preview_mark_opacity(req.headers())?;
        let max_dpi = preview_max_dpi(req.headers())?;
        let mut form = Form::from_request(req, state).await?;
        // First, because the first file left is the template.
        let data = form.json("data")?;
        let ctx = form.json("ctx")?;
        form.open_library(state, caller).await?;
        let render_choices = crate::routes::render::render_options(&mut form, state)?;
        let page = match form.field("page").map(str::trim).filter(|p| !p.is_empty()) {
            None => 1,
            Some(text) => match text.parse::<u32>() {
                Ok(n) if (1..=crate::preview::MAX_PAGE).contains(&n) => n,
                _ => {
                    return Err(ApiError::bad_request(format!(
                        "'page' is a page number from 1 to {}",
                        crate::preview::MAX_PAGE
                    )));
                }
            },
        };
        let size = crate::preview::Size::parse(form.field("width"), form.field("dpi"))?;
        Ok(Self {
            mark,
            mark_opacity,
            max_dpi,
            form,
            data,
            ctx,
            render_choices,
            page,
            size,
            started,
        })
    }

    /// Renders `template` to PDF, filling a PDF form instead, and draws the
    /// page asked for.
    async fn draw(self, state: &AppState, template: Document) -> ApiResult<Response> {
        let Self {
            mark,
            mark_opacity,
            max_dpi,
            mut form,
            data,
            ctx,
            mut render_choices,
            page,
            size,
            started,
        } = self;
        partials_for(&mut form, state, &template, &mut render_choices, None).await?;
        let bin = state.config.pdftoppm_bin.clone();
        let timeout = state.config.api_timeout;
        let pdf = if template.extension() == "pdf" {
            rusticdoc_core::pdfops::require_pdf(&template)?;
            if data.as_object().is_none_or(|m| m.is_empty()) {
                template.bytes.clone()
            } else {
                let mut data = data;
                if let serde_json::Value::Object(map) = &mut data {
                    map.entry("ctx").or_insert(ctx);
                }
                let options = rusticdoc_core::pdfform::FillOptions {
                    flatten: false,
                    strip_tag_annotations: true,
                };
                state
                    .pipeline
                    .renderer()
                    .fill(
                        &template.bytes,
                        &data,
                        &options,
                        state.config.max_render_bytes,
                        timeout,
                        &render_choices,
                    )
                    .await?
                    .into()
            }
        } else {
            // A preview with no data draws an Office template as written, tags
            // and all, to show its layout; `/v1/render` reads the tags instead.
            let as_written = data.as_object().is_none_or(|m| m.is_empty())
                && rusticdoc_core::template::is_office_format(&template.extension());
            let mut req = rusticdoc_core::RenderRequest::new(template);
            req.templating = !as_written;
            req.data = data;
            req.ctx = ctx;
            req.render_options = render_choices;
            let mut options = crate::routes::options::convert_options(&form)?;
            options.pdfa = None;
            options.pdfua = false;
            req.convert_options = options;
            req.steps = vec![rusticdoc_core::Step::Convert {
                to: rusticdoc_core::Format::parse("pdf")?,
            }];
            state.engines.check_steps(&req.steps)?;
            crate::routes::render::execute(state, req).await?.bytes
        };
        // Over the content of every page, so that whichever page is drawn has
        // it. A viewer draws annotations above a page's content, so one could
        // cover the mark: form fields are flattened into the content first,
        // where the mark goes over them, and the page is then drawn without
        // its annotations.
        //
        // One line across the middle leaves most of a very tall page bare: a
        // template can make its page any height, and the top of such a
        // picture would be a whole unmarked page. So the page that is drawn
        // gets a further line for each stretch of its height, when it is that
        // tall (`preview::mark_rows`).
        let marked = mark.is_some();
        let pdf = match mark {
            None => pdf,
            Some(text) => {
                let mark_text_len = text.chars().count();
                let left = timeout.saturating_sub(started.elapsed());
                let pdf = state
                    .engines
                    .pdf
                    .flatten(&Document::new("preview.pdf", pdf), left)
                    .await?
                    .bytes;
                let overlay = rusticdoc_core::pdfops::Overlay {
                    kind: rusticdoc_core::pdfops::OverlayKind::Text {
                        text,
                        font_size: 24.0,
                        colour: "#808080".into(),
                    },
                    position: rusticdoc_core::pdfops::Position::Center,
                    opacity: mark_opacity,
                    rotation: 30.0,
                    scale: 0.62,
                    pages: String::new(),
                    placement: None,
                };
                let left = timeout.saturating_sub(started.elapsed());
                let shape = crate::preview::unturned_shape(pdf.clone(), page, left).await?;
                let rows = shape
                    .map(|(w, h)| (w, crate::preview::mark_rows(w, h)))
                    .filter(|(_, rows)| rows.len() > 1);
                match rows {
                    None => {
                        let left = timeout.saturating_sub(started.elapsed());
                        state
                            .engines
                            .pdf
                            .stamp(&Document::new("preview.pdf", pdf), &overlay, left)
                            .await?
                            .bytes
                    }
                    Some((page_width, rows)) => {
                        // Each row where the one in the middle would be, moved
                        // up or down: as wide, as strong, at the same angle.
                        let width = overlay.scale * page_width;
                        // A line of this text is about as tall as its width
                        // over half its letters; its height only centres it.
                        let height = width / (0.5 * mark_text_len.max(1) as f32);
                        let mut pdf = pdf;
                        for middle in rows {
                            let row = rusticdoc_core::pdfops::Overlay {
                                pages: page.to_string(),
                                placement: Some(rusticdoc_core::pdfops::Placement {
                                    x: (page_width - width) / 2.0,
                                    y: middle - height / 2.0,
                                    width: Some(width),
                                }),
                                ..overlay.clone()
                            };
                            let left = timeout.saturating_sub(started.elapsed());
                            pdf = state
                                .engines
                                .pdf
                                .stamp(&Document::new("preview.pdf", pdf), &row, left)
                                .await?
                                .bytes;
                        }
                        pdf
                    }
                }
            }
        };
        let left = timeout.saturating_sub(started.elapsed());
        let drawn =
            crate::preview::draw(bin.as_deref(), pdf, page, size, max_dpi, !marked, left).await?;
        Ok((
            [
                (header::CONTENT_TYPE, "image/png".to_string()),
                (
                    header::CONTENT_DISPOSITION,
                    "inline; filename=\"preview.png\"".to_string(),
                ),
                (
                    HeaderName::from_static("x-page-count"),
                    drawn.pages.to_string(),
                ),
            ],
            drawn.png,
        )
            .into_response())
    }
}
