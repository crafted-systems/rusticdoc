//! The HTTP side of `rusticdoc cloud`: which addresses a key may go to, how it
//! is sent, and what an error looks like.
//!
//! The key travels only in the Authorization header, marked sensitive, only
//! over TLS (or to this machine), and only to the API URL itself: redirects
//! are refused, never followed. Every error passes through [`Client::scrub`]
//! before anyone sees it.

use std::fmt;
use std::time::Duration;

use anyhow::{Context, anyhow, bail};
use reqwest::header::{AUTHORIZATION, HeaderValue, LOCATION};
use reqwest::{Method, RequestBuilder, Response, StatusCode, Url};

use super::key::ApiKey;

/// The production API, used when nothing else is said.
pub const PRODUCTION_URL: &str = "https://api.rusticdoc.com";

/// How long to wait for a connection.
const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);

/// The most of an error body read, to quote from it.
const MAX_ERROR_BODY: usize = 64 * 1024;

/// Hosts an `http://` URL may name: this machine, for testing.
const LOOPBACK: [&str; 3] = ["127.0.0.1", "[::1]", "localhost"];

/// Checks an API URL and gives it back without a trailing slash: `https://`
/// only, or `http://` to this machine; no user name, password, query or
/// fragment.
pub fn check_api_url(text: &str) -> anyhow::Result<String> {
    let mut url =
        Url::parse(text.trim()).with_context(|| format!("the API URL `{text}` is not a URL"))?;
    if !url.username().is_empty() || url.password().is_some() {
        bail!("the API URL must not carry a user name or password");
    }
    if url.query().is_some() {
        bail!("the API URL must not carry a query (`?…`)");
    }
    if url.fragment().is_some() {
        bail!("the API URL must not carry a fragment (`#…`)");
    }
    let Some(host) = url.host_str() else {
        bail!("the API URL needs a host");
    };
    match url.scheme() {
        "https" => {}
        "http" if LOOPBACK.contains(&host) => {}
        "http" => bail!(
            "the API URL must use https://; http:// is allowed only to 127.0.0.1, ::1 or \
             localhost, for testing"
        ),
        other => bail!("the API URL must use https://, not {other}:"),
    }
    let path = url.path().trim_end_matches('/').to_string();
    url.set_path(&path);
    Ok(url.as_str().trim_end_matches('/').to_string())
}

/// An error answer from the API, as `{ "error": "...", "message": "..." }`
/// or whatever else came back.
#[derive(Debug)]
pub struct ApiError {
    pub status: StatusCode,
    pub code: Option<String>,
    pub message: String,
    pub request_id: Option<String>,
}

impl fmt::Display for ApiError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut about = Vec::new();
        if let Some(code) = &self.code {
            about.push(code.clone());
        }
        about.push(format!("HTTP {}", self.status.as_u16()));
        if let Some(id) = &self.request_id {
            about.push(format!("request {id}"));
        }
        write!(f, "{} ({})", self.message, about.join(", "))
    }
}

impl std::error::Error for ApiError {}

/// A client that sends one key to one API.
pub struct Client {
    http: reqwest::Client,
    base: Url,
    key: ApiKey,
    auth: HeaderValue,
    timeout: Duration,
}

impl Client {
    pub fn new(api_url: &str, key: ApiKey, timeout: Duration) -> anyhow::Result<Client> {
        let base = Url::parse(&check_api_url(api_url)?)?;
        let mut builder = reqwest::Client::builder();
        if base.scheme() == "http" {
            // Plain HTTP goes only to this machine, and never through a proxy
            // that would see the key.
            builder = builder.no_proxy();
        }
        let http = builder
            .redirect(reqwest::redirect::Policy::none())
            .https_only(base.scheme() == "https")
            .connect_timeout(CONNECT_TIMEOUT)
            .timeout(timeout)
            .user_agent(concat!("rusticdoc-cli/", env!("CARGO_PKG_VERSION")))
            .build()
            .context("set up the HTTP client")?;
        let mut auth = HeaderValue::from_str(&format!("Bearer {}", key.secret()))
            .map_err(|_| anyhow!("the key cannot be sent in a header"))?;
        auth.set_sensitive(true);
        Ok(Client {
            http,
            base,
            key,
            auth,
            timeout,
        })
    }

    pub fn key(&self) -> &ApiKey {
        &self.key
    }

    /// The API URL, without a trailing slash.
    pub fn api_url(&self) -> String {
        self.base.as_str().trim_end_matches('/').to_string()
    }

    /// The address of an API path, each part one path segment, encoded, so a
    /// template reference cannot reach another route.
    pub fn url(&self, parts: &[&str]) -> anyhow::Result<Url> {
        for part in parts {
            if part.is_empty() || *part == "." || *part == ".." {
                bail!("`{part}` cannot be part of an API path");
            }
        }
        let mut url = self.base.clone();
        url.path_segments_mut()
            .map_err(|_| anyhow!("the API URL cannot take a path"))?
            .pop_if_empty()
            .extend(parts);
        Ok(url)
    }

    /// For `api`: a path as written, `/v1/…` with an optional query, which
    /// must stay under `/v1/` once dot segments are resolved.
    pub fn raw_url(&self, path: &str) -> anyhow::Result<Url> {
        if !path.starts_with("/v1/") {
            bail!("the path must start with /v1/, as in /v1/templates");
        }
        if path.contains('#') {
            bail!("the path must not carry a fragment (`#…`)");
        }
        let (path, query) = match path.split_once('?') {
            Some((p, q)) => (p, Some(q)),
            None => (path, None),
        };
        let root = self.base.path().trim_end_matches('/').to_string();
        let mut url = self.base.clone();
        url.set_path(&format!("{root}{path}"));
        url.set_query(query);
        if !url.path().starts_with(&format!("{root}/v1/")) {
            bail!("the path must stay under /v1/");
        }
        Ok(url)
    }

    /// A request with the key in its Authorization header.
    pub fn request(&self, method: Method, url: Url) -> RequestBuilder {
        self.http
            .request(method, url)
            .header(AUTHORIZATION, self.auth.clone())
    }

    /// Sends a request. A redirect is an error; any other status comes back.
    pub async fn send(&self, request: RequestBuilder) -> anyhow::Result<Response> {
        let response = request.send().await.map_err(|e| self.transport(e))?;
        if response.status().is_redirection() {
            return Err(redirect_error(&response));
        }
        Ok(response)
    }

    /// Sends a request, and makes any answer but 2xx an [`ApiError`].
    pub async fn call(&self, request: RequestBuilder) -> anyhow::Result<Response> {
        let response = self.send(request).await?;
        if !response.status().is_success() {
            return Err(self.api_error(response).await.into());
        }
        Ok(response)
    }

    /// Reads an error answer: the API's JSON shape, or a short, cleaned quote
    /// of anything else.
    pub async fn api_error(&self, mut response: Response) -> ApiError {
        let status = response.status();
        let request_id = response
            .headers()
            .get("x-request-id")
            .and_then(|v| v.to_str().ok())
            .map(|v| self.scrub(&clean(v, 100)));
        let mut body = Vec::new();
        while body.len() < MAX_ERROR_BODY {
            match response.chunk().await {
                Ok(Some(chunk)) => body.extend_from_slice(&chunk),
                _ => break,
            }
        }
        let said = serde_json::from_slice::<serde_json::Value>(&body).ok();
        let field = |name: &str| {
            said.as_ref()
                .and_then(|v| v.get(name))
                .and_then(|v| v.as_str())
                .map(|s| self.scrub(&clean(s, 2000)))
        };
        let (code, message) = match (field("error"), field("message")) {
            (code, Some(message)) => (code, message),
            (Some(code), None) => (Some(code.clone()), code),
            (None, None) => {
                let quote = self.scrub(&clean(&String::from_utf8_lossy(&body), 200));
                let message = if quote.is_empty() {
                    format!(
                        "the service answered {} with no explanation",
                        status.canonical_reason().unwrap_or("an error")
                    )
                } else {
                    format!("the service answered without a JSON error: {quote}")
                };
                (None, message)
            }
        };
        ApiError {
            status,
            code,
            message,
            request_id,
        }
    }

    /// The text with the key taken out, wherever it appears.
    pub fn scrub(&self, text: &str) -> String {
        text.replace(self.key.secret(), "[redacted]")
    }

    fn transport(&self, error: reqwest::Error) -> anyhow::Error {
        if error.is_timeout() {
            return anyhow!(
                "no answer from the service within {} s; give more time with --timeout",
                self.timeout.as_secs()
            );
        }
        anyhow!(self.scrub(&format!(
            "could not reach the service: {:#}",
            anyhow::Error::from(error)
        )))
    }
}

/// A redirect is never followed: it would send the key on to wherever it points.
fn redirect_error(response: &Response) -> anyhow::Error {
    let status = response.status().as_u16();
    let host = response
        .headers()
        .get(LOCATION)
        .and_then(|v| v.to_str().ok())
        .and_then(|location| response.url().join(location).ok())
        .and_then(|url| url.host_str().map(|h| clean(h, 255)));
    let to = match host {
        Some(host) => format!("a redirect to {host}"),
        None => "a redirect".to_string(),
    };
    anyhow!(
        "the service answered HTTP {status}, {to}; redirects are not followed, so the key \
         only ever goes to the API URL itself. Check --api-url or RUSTICDOC_CLOUD_URL"
    )
}

/// Text from the network made safe to print: no control characters, runs of
/// white space made one space, cut at `max` characters.
fn clean(text: &str, max: usize) -> String {
    let words: Vec<&str> = text.split_whitespace().collect();
    let joined = words.join(" ");
    let mut out: String = joined
        .chars()
        .filter(|c| !c.is_control())
        .take(max)
        .collect();
    if joined.chars().count() > max {
        out.push('…');
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};

    const KEY: &str = "rd_test_eu_SeCrEtSeCrEtSeCrEtSeCrEtSeCrEt0123";

    #[test]
    fn https_urls_are_taken_and_normalised() {
        assert_eq!(
            check_api_url("https://api.rusticdoc.com/").unwrap(),
            "https://api.rusticdoc.com"
        );
        assert_eq!(
            check_api_url("https://api.staging.rusticdoc.com").unwrap(),
            "https://api.staging.rusticdoc.com"
        );
        assert_eq!(
            check_api_url("https://example.com/rusticdoc//").unwrap(),
            "https://example.com/rusticdoc"
        );
        assert_eq!(
            check_api_url("http://127.0.0.1:8080/").unwrap(),
            "http://127.0.0.1:8080"
        );
        assert_eq!(
            check_api_url("http://[::1]:3000").unwrap(),
            "http://[::1]:3000"
        );
        assert_eq!(
            check_api_url("http://localhost:3000").unwrap(),
            "http://localhost:3000"
        );
    }

    #[test]
    fn unsafe_urls_are_refused() {
        for bad in [
            "http://api.rusticdoc.com",
            "http://10.0.0.1:8080",
            "http://127.0.0.1.nip.io",
            "ftp://api.rusticdoc.com",
            "https://user:pass@api.rusticdoc.com",
            "https://user@api.rusticdoc.com",
            "https://api.rusticdoc.com/?x=1",
            "https://api.rusticdoc.com/#top",
            "file:///etc/passwd",
            "api.rusticdoc.com",
            "",
        ] {
            assert!(check_api_url(bad).is_err(), "{bad} was accepted");
        }
    }

    fn client(base: &str) -> Client {
        Client::new(base, ApiKey::parse(KEY).unwrap(), Duration::from_secs(5)).unwrap()
    }

    #[test]
    fn paths_stay_where_they_are_put() {
        let c = client("https://api.rusticdoc.com");
        assert_eq!(
            c.url(&["v1", "templates", "invoice@2"]).unwrap().as_str(),
            "https://api.rusticdoc.com/v1/templates/invoice@2"
        );
        assert_eq!(
            c.url(&["v1", "templates", "a/../../api-keys"])
                .unwrap()
                .as_str(),
            "https://api.rusticdoc.com/v1/templates/a%2F..%2F..%2Fapi-keys"
        );
        assert!(c.url(&["v1", "templates", ".."]).is_err());
        assert_eq!(
            c.raw_url("/v1/templates?name=a.docx").unwrap().as_str(),
            "https://api.rusticdoc.com/v1/templates?name=a.docx"
        );
        assert!(c.raw_url("/health").is_err());
        assert!(c.raw_url("/v1/../health").is_err());
        assert!(c.raw_url("/v1/%2e%2e/health").is_err());
        let rooted = client("https://example.com/root/");
        assert_eq!(
            rooted.raw_url("/v1/usage").unwrap().as_str(),
            "https://example.com/root/v1/usage"
        );
    }

    /// Answers one request with `response`, on a port of its own.
    async fn answer_once(response: String) -> String {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let base = format!("http://{}", listener.local_addr().unwrap());
        tokio::spawn(async move {
            let (mut socket, _) = listener.accept().await.unwrap();
            let mut seen = Vec::new();
            let mut buf = [0u8; 4096];
            while !seen.windows(4).any(|w| w == b"\r\n\r\n") {
                let n = socket.read(&mut buf).await.unwrap();
                if n == 0 {
                    break;
                }
                seen.extend_from_slice(&buf[..n]);
            }
            socket.write_all(response.as_bytes()).await.unwrap();
            socket.shutdown().await.ok();
        });
        base
    }

    #[tokio::test]
    async fn redirects_are_refused() {
        let base = answer_once(
            "HTTP/1.1 302 Found\r\nLocation: https://elsewhere.example/v1/usage\r\n\
             Content-Length: 0\r\nConnection: close\r\n\r\n"
                .into(),
        )
        .await;
        let c = client(&base);
        let url = c.url(&["v1", "usage"]).unwrap();
        let error = c
            .call(c.request(Method::GET, url))
            .await
            .unwrap_err()
            .to_string();
        assert!(error.contains("302"), "{error}");
        assert!(error.contains("elsewhere.example"), "{error}");
        assert!(error.contains("not followed"), "{error}");
    }

    #[tokio::test]
    async fn api_errors_are_read_and_never_show_the_key() {
        let body = format!(r#"{{"error":"unauthorized","message":"the key {KEY} is revoked"}}"#);
        let base = answer_once(format!(
            "HTTP/1.1 401 Unauthorized\r\nContent-Type: application/json\r\n\
             X-Request-Id: req-123\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        ))
        .await;
        let c = client(&base);
        let url = c.url(&["v1", "usage"]).unwrap();
        let error = c
            .call(c.request(Method::GET, url))
            .await
            .unwrap_err()
            .to_string();
        assert_eq!(
            error,
            "the key [redacted] is revoked (unauthorized, HTTP 401, request req-123)"
        );
    }

    #[tokio::test]
    async fn non_json_errors_are_quoted() {
        let body = "<html>\n<b>Bad gateway</b>\n</html>";
        let base = answer_once(format!(
            "HTTP/1.1 502 Bad Gateway\r\nContent-Type: text/html\r\n\
             Content-Length: {}\r\nConnection: close\r\n\r\n{body}",
            body.len()
        ))
        .await;
        let c = client(&base);
        let url = c.url(&["v1", "usage"]).unwrap();
        let error = c
            .call(c.request(Method::GET, url))
            .await
            .unwrap_err()
            .to_string();
        assert_eq!(
            error,
            "the service answered without a JSON error: <html> <b>Bad gateway</b> </html> (HTTP 502)"
        );
    }

    #[tokio::test]
    async fn a_failed_connection_does_not_show_the_key() {
        // A port that was free a moment ago, and so refuses.
        let port = std::net::TcpListener::bind("127.0.0.1:0")
            .unwrap()
            .local_addr()
            .unwrap()
            .port();
        let c = client(&format!("http://127.0.0.1:{port}"));
        let url = c.url(&["v1", "usage"]).unwrap();
        let error = c.call(c.request(Method::GET, url)).await.unwrap_err();
        let text = format!("{error:#} {error:?}");
        assert!(!text.contains(KEY), "{text}");
        assert!(!text.contains("SeCrEt"), "{text}");
    }
}
