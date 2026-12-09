use std::path::PathBuf;
use std::time::Duration;

use serde::de::DeserializeOwned;
use serde_json::Value;

use crate::cache::{Cache, CachePolicy};
use crate::error::ApiError;
use crate::limiter::Limiter;
use crate::token::Token;

/// The public API root.
pub const DEFAULT_BASE_URL: &str = "https://leekwars.com/api/";

const USER_AGENT: &str = concat!("leekwars-api/", env!("CARGO_PKG_VERSION"));
const ERROR_BODY_PREFIX: usize = 300;
const MAX_RATE_LIMIT_RETRIES: u32 = 3;
const MAX_RETRY_AFTER: Duration = Duration::from_secs(10);

/// Builder of a [`Client`].
#[derive(Clone, Debug)]
pub struct ClientBuilder {
    base_url: String,
    token: Option<Token>,
    cache_dir: Option<PathBuf>,
    interval: Duration,
    timeout: Duration,
}

impl Default for ClientBuilder {
    fn default() -> Self {
        ClientBuilder {
            base_url: DEFAULT_BASE_URL.to_owned(),
            token: None,
            cache_dir: None,
            interval: Duration::from_millis(200),
            timeout: Duration::from_secs(30),
        }
    }
}

impl ClientBuilder {
    /// API root URL (default [`DEFAULT_BASE_URL`]); a trailing `/` is added if missing.
    pub fn base_url(mut self, url: impl Into<String>) -> Self {
        let mut url = url.into();
        if !url.ends_with('/') {
            url.push('/');
        }
        self.base_url = url;
        self
    }

    /// Authenticates requests with this token.
    pub fn token(mut self, token: Token) -> Self {
        self.token = Some(token);
        self
    }

    /// Enables the response cache in this directory. Use one directory per account: cached
    /// responses of authenticated endpoints are account-specific.
    pub fn cache_dir(mut self, dir: impl Into<PathBuf>) -> Self {
        self.cache_dir = Some(dir.into());
        self
    }

    /// Minimum spacing between requests (default 200 ms, i.e. 5 requests per second).
    pub fn min_interval(mut self, interval: Duration) -> Self {
        self.interval = interval;
        self
    }

    /// Request timeout (default 30 s).
    pub fn timeout(mut self, timeout: Duration) -> Self {
        self.timeout = timeout;
        self
    }

    /// Builds the client.
    pub fn build(self) -> Result<Client, ApiError> {
        let http = reqwest::Client::builder()
            .user_agent(USER_AGENT)
            .timeout(self.timeout)
            .build()
            .map_err(|e| ApiError::Setup(e.to_string()))?;
        Ok(Client {
            http,
            base_url: self.base_url,
            token: self.token,
            cache: self.cache_dir.map(Cache::new),
            limiter: Limiter::new(self.interval),
        })
    }
}

/// HTTP method of a request that sends a form ([`Client::send_form`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Method {
    /// `POST`.
    Post,
    /// `PUT`.
    Put,
    /// `DELETE`.
    Delete,
}

impl Method {
    /// The method's name (`"POST"`, `"PUT"`, `"DELETE"`).
    pub fn as_str(self) -> &'static str {
        match self {
            Method::Post => "POST",
            Method::Put => "PUT",
            Method::Delete => "DELETE",
        }
    }
}

impl std::fmt::Display for Method {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.as_str())
    }
}

/// leekwars.com API client. Cheap to clone; clones share the rate limiter.
#[derive(Clone, Debug)]
pub struct Client {
    http: reqwest::Client,
    base_url: String,
    token: Option<Token>,
    cache: Option<Cache>,
    limiter: Limiter,
}

impl Client {
    /// A builder with the defaults (public API, no token, no cache, 5 requests per second).
    pub fn builder() -> ClientBuilder {
        ClientBuilder::default()
    }

    /// A client for another credential (another account, or a session) sharing this one's
    /// connection pool, base URL and rate limiter, with its own response cache directory
    /// (`None`: no cache). Use it to keep one request budget across all accounts.
    pub fn with_token(&self, token: Option<Token>, cache_dir: Option<PathBuf>) -> Client {
        Client {
            http: self.http.clone(),
            base_url: self.base_url.clone(),
            token,
            cache: cache_dir.map(Cache::new),
            limiter: self.limiter.clone(),
        }
    }

    /// The API root URL (with its trailing `/`).
    pub fn base_url(&self) -> &str {
        &self.base_url
    }

    /// Whether requests are authenticated.
    pub fn is_authenticated(&self) -> bool {
        self.token.is_some()
    }

    fn url(&self, path: &str) -> String {
        format!("{}{}", self.base_url, path.trim_start_matches('/'))
    }

    /// GET an endpoint (`"fight/get/123"`) and return the raw body.
    pub async fn get_bytes(&self, path: &str, policy: CachePolicy) -> Result<Vec<u8>, ApiError> {
        let url = self.url(path);
        if let Some(cache) = &self.cache
            && let Some(body) = cache.read(&url, policy).await?
        {
            return Ok(body);
        }
        let request = self.http.get(&url);
        let body = self.send(path, request).await?;
        if let Some(cache) = &self.cache {
            cache.write(&url, policy, &body).await?;
        }
        Ok(body)
    }

    /// GET an endpoint and decode its JSON.
    pub async fn get<T: DeserializeOwned>(
        &self,
        path: &str,
        policy: CachePolicy,
    ) -> Result<T, ApiError> {
        let body = self.get_bytes(path, policy).await?;
        decode(path, &body)
    }

    /// POST a form to an endpoint and decode its JSON. Never cached.
    ///
    /// Most POST endpoints change the account (start fights, equip items, register…): callers
    /// are responsible for confirming them.
    pub async fn post_form<T: DeserializeOwned>(
        &self,
        path: &str,
        form: &[(&str, &str)],
    ) -> Result<T, ApiError> {
        self.send_form(Method::Post, path, form).await
    }

    /// Sends a form with `method` (`POST`, `PUT` or `DELETE`) and decodes the JSON answer.
    /// Never cached. Values that the API types as `json` are passed as JSON text.
    ///
    /// Like [`post_form`](Self::post_form), this sends what it is given: confirming account
    /// writes is the caller's job.
    pub async fn send_form<T: DeserializeOwned>(
        &self,
        method: Method,
        path: &str,
        form: &[(&str, &str)],
    ) -> Result<T, ApiError> {
        let url = self.url(path);
        let request = match method {
            Method::Post => self.http.post(url),
            Method::Put => self.http.put(url),
            Method::Delete => self.http.delete(url),
        }
        .form(form);
        let body = self.send(path, request).await?;
        decode(path, &body)
    }

    async fn send(
        &self,
        path: &str,
        mut request: reqwest::RequestBuilder,
    ) -> Result<Vec<u8>, ApiError> {
        if let Some(token) = &self.token {
            request = request.bearer_auth(token.expose());
        }
        let network = |source| ApiError::Network {
            path: path.to_owned(),
            source,
        };
        let request = request.build().map_err(network)?;
        let mut retries = 0;
        let (status, body) = loop {
            // Form and empty bodies always clone (no streaming bodies are sent).
            let current = request
                .try_clone()
                .ok_or_else(|| ApiError::Setup(format!("{path}: request cannot be resent")))?;
            self.limiter.wait().await;
            let response = self.http.execute(current).await.map_err(network)?;
            let status = response.status();
            let body = response.bytes().await.map_err(network)?.to_vec();
            if status.as_u16() == 429 && retries < MAX_RATE_LIMIT_RETRIES {
                // `{"error":"rate_limit","limit":5,"retry_after":1}`: the request was not
                // executed, so sending it again is safe (writes included).
                retries += 1;
                tokio::time::sleep(retry_after(&body)).await;
                continue;
            }
            break (status, body);
        };
        if status.is_success() {
            if let Some(error) = api_error(&body) {
                return Err(ApiError::Api {
                    path: path.to_owned(),
                    status: status.as_u16(),
                    error,
                });
            }
            return Ok(body);
        }
        Err(match api_error(&body) {
            Some(error) => ApiError::Api {
                path: path.to_owned(),
                status: status.as_u16(),
                error,
            },
            None => ApiError::Http {
                path: path.to_owned(),
                status: status.as_u16(),
                body: String::from_utf8_lossy(&body[..body.len().min(ERROR_BODY_PREFIX)])
                    .into_owned(),
            },
        })
    }
}

/// How long a `429` answer asks to wait (`retry_after`, seconds; 1 s when absent; at most
/// 10 s).
fn retry_after(body: &[u8]) -> Duration {
    let seconds = serde_json::from_slice::<Value>(body)
        .ok()
        .and_then(|v| v.get("retry_after").and_then(Value::as_f64))
        .filter(|s| s.is_finite() && *s >= 0.0)
        .unwrap_or(1.0);
    Duration::from_secs_f64(seconds).min(MAX_RETRY_AFTER)
}

/// The API's error message, if the body is `{"error": "…", …}`.
fn api_error(body: &[u8]) -> Option<String> {
    if !body.starts_with(b"{") {
        return None;
    }
    let value: Value = serde_json::from_slice(body).ok()?;
    match value.get("error")? {
        Value::String(error) => Some(error.clone()),
        Value::Null | Value::Bool(false) => None,
        other => Some(other.to_string()),
    }
}

pub(crate) fn decode<T: DeserializeOwned>(path: &str, body: &[u8]) -> Result<T, ApiError> {
    serde_json::from_slice(body).map_err(|source| ApiError::Json {
        path: path.to_owned(),
        source,
    })
}
