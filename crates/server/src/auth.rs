//! The API key, sent in `X-Api-Key` or as a bearer token. Nothing is required
//! until the key is configured; health and the API description stay open.

use std::net::SocketAddr;
use std::sync::OnceLock;

use axum::body::Body;
use axum::extract::{ConnectInfo, State};
use axum::http::{HeaderMap, Request, StatusCode, header};
use axum::middleware::Next;
use axum::response::{IntoResponse, Response};
use hmac::{Hmac, KeyInit, Mac};
use sha2::{Digest, Sha256};
use subtle::ConstantTimeEq;

use crate::error::ApiError;
use crate::state::AppState;

/// Who a request is, for the logs and for what it may reuse: `key` when it
/// presented the API key, `public` when the service requires none. Nothing is
/// derived from the key, so no trace of it reaches the logs or the store.
///
/// The second part is the request's `X-Library-Scope`, when it sent one: a name
/// its asset and font libraries are kept under, apart from those of requests
/// with another name or none.
#[derive(Debug, Clone)]
pub struct Principal(pub String, pub Option<String>);

impl Principal {
    /// A request that presented the API key.
    pub fn key() -> Self {
        Self("key".into(), None)
    }

    /// A request to a service that requires no credentials.
    pub fn public() -> Self {
        Self("public".into(), None)
    }

    /// Whose libraries this request may recall, and whose it adds to. A `:`
    /// cannot be in either part, so no two callers share one by accident.
    pub fn library_scope(&self) -> String {
        match &self.1 {
            Some(name) => format!("{}:{name}", self.0),
            None => self.0.clone(),
        }
    }
}

/// The header that names a library scope.
pub const LIBRARY_SCOPE: &str = "x-library-scope";
/// The longest a library scope may be.
const MAX_LIBRARY_SCOPE: usize = 64;

/// The request's `X-Library-Scope`: 1 to 64 letters, digits, `_` and `-`.
/// Anything else is refused, so that a name a proxy meant to send is never
/// read as no name at all.
fn library_scope(headers: &HeaderMap) -> Result<Option<String>, ApiError> {
    let mut sent = headers.get_all(LIBRARY_SCOPE).iter();
    let Some(value) = sent.next() else {
        return Ok(None);
    };
    let name = value.to_str().unwrap_or("");
    let fits = (1..=MAX_LIBRARY_SCOPE).contains(&name.len())
        && name
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-');
    if !fits || sent.next().is_some() {
        return Err(ApiError::bad_request(format!(
            "'X-Library-Scope' is one name of 1 to {MAX_LIBRARY_SCOPE} letters, digits, '_' and '-'"
        )));
    }
    Ok(Some(name.to_string()))
}

/// The key a request presents, as a bearer token or in `X-Api-Key`.
fn presented_key(headers: &HeaderMap) -> Option<&str> {
    let bearer = headers
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.strip_prefix("Bearer ").map(str::trim));
    let api_key = headers
        .get("x-api-key")
        .and_then(|v| v.to_str().ok())
        .map(str::trim);
    bearer.or(api_key)
}

/// The caller the request's key proves, if any.
pub fn identify(state: &AppState, headers: &HeaderMap) -> Option<Principal> {
    let key = state.config.api_key.as_deref()?;
    let presented = presented_key(headers)?;
    is_the_key(key, presented).then(Principal::key)
}

/// Who a request said it was, for the log: where the key came from and a digest
/// prefix, never the key.
fn presented(headers: &HeaderMap) -> String {
    let prefix = |value: &str| hex::encode(Sha256::digest(value.as_bytes()))[..12].to_string();
    let authorization = headers
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok());
    if let Some(value) = authorization {
        let (scheme, credential) = value.split_once(' ').unwrap_or((value, ""));
        if scheme.eq_ignore_ascii_case("bearer") {
            return format!("bearer:{}", prefix(credential.trim()));
        }
        return "other".to_string();
    }
    match headers.get("x-api-key").and_then(|v| v.to_str().ok()) {
        Some(key) => format!("key:{}", prefix(key.trim())),
        None => "none".to_string(),
    }
}

/// The caller a request ended up as, on its response for the access log.
#[derive(Debug, Clone)]
pub struct LoggedCaller(pub String);

pub async fn require(
    State(state): State<AppState>,
    mut req: Request<Body>,
    next: Next,
) -> Response {
    if !state.config.auth_configured() {
        let mut principal = Principal::public();
        match library_scope(req.headers()) {
            Ok(scope) => principal.1 = scope,
            Err(refusal) => return refusal.into_response(),
        }
        req.extensions_mut().insert(principal);
        return next.run(req).await;
    }
    if let Some(mut principal) = identify(&state, req.headers()) {
        let caller = LoggedCaller(principal.0.clone());
        // After the key: a request that proved nothing is told nothing else.
        match library_scope(req.headers()) {
            Ok(scope) => principal.1 = scope,
            Err(refusal) => {
                let mut res = refusal.into_response();
                res.extensions_mut().insert(caller);
                return res;
            }
        }
        req.extensions_mut().insert(principal);
        let mut res = next.run(req).await;
        res.extensions_mut().insert(caller);
        return res;
    }
    let caller = presented(req.headers());
    let remote_addr = req
        .extensions()
        .get::<ConnectInfo<SocketAddr>>()
        .map(|peer| peer.0.to_string())
        .unwrap_or_else(|| "-".to_string());
    tracing::warn!(%remote_addr, %caller, "authentication failed");
    let mut res = ApiError::new(
        StatusCode::UNAUTHORIZED,
        "unauthorized",
        "a valid API key is required",
    )
    .into_response();
    res.extensions_mut().insert(LoggedCaller(caller));
    res
}

/// True when `presented` is the key. Their tags are compared, not the values,
/// so the time says nothing about the key's length or how far a wrong one got.
fn is_the_key(key: &str, presented: &str) -> bool {
    tag(key.as_bytes()).ct_eq(&tag(presented.as_bytes())).into()
}

/// HMAC-SHA256 of a value under a key drawn when the first request is checked.
/// A tag is compared and dropped, never stored or sent, and no caller can
/// work one out, since the key never leaves the process.
fn tag(value: &[u8]) -> [u8; 32] {
    static KEY: OnceLock<[u8; 32]> = OnceLock::new();
    let key = KEY.get_or_init(|| {
        let mut key = [0; 32];
        getrandom::fill(&mut key).expect("the system has random bytes");
        key
    });
    let mut mac = Hmac::<Sha256>::new_from_slice(key).expect("hmac accepts any key length");
    mac.update(value);
    mac.finalize().into_bytes().into()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_whole_key_matches() {
        assert!(is_the_key("first", "first"));
        assert!(!is_the_key("first", "second"));
        assert!(!is_the_key("first", ""));
        assert!(!is_the_key("first", "firs"));
        assert!(!is_the_key("first", "first "));
    }

    #[test]
    fn a_library_scope_is_one_plain_name() {
        let with = |values: &[&str]| {
            let mut headers = HeaderMap::new();
            for value in values {
                headers.append(LIBRARY_SCOPE, value.parse().unwrap());
            }
            library_scope(&headers)
        };
        assert_eq!(with(&[]).unwrap(), None);
        assert_eq!(with(&["org_01-A"]).unwrap().as_deref(), Some("org_01-A"));
        assert_eq!(with(&[&"a".repeat(64)]).unwrap().map(|s| s.len()), Some(64));
        for wrong in [
            vec![""],
            vec!["a b"],
            vec!["a:b"],
            vec!["a/b"],
            vec!["a,b"],
            vec!["a", "b"],
        ] {
            assert!(with(&wrong).is_err(), "{wrong:?}");
        }
        assert!(with(&[&"a".repeat(65)]).is_err());

        let mut caller = Principal::key();
        assert_eq!(caller.library_scope(), "key");
        caller.1 = Some("org_1".into());
        assert_eq!(caller.library_scope(), "key:org_1");
    }

    #[test]
    fn a_value_has_one_tag_and_another_value_has_another() {
        assert_eq!(tag(b"first"), tag(b"first"));
        assert_ne!(tag(b"first"), tag(b"second"));
        assert_ne!(tag(b"first"), [0; 32]);
    }
}
