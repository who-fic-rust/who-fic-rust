//! [`IcdApiClient`] and its [`IcdApiClientBuilder`].

use crate::error::IcdApiError;
use crate::types::{CodeInfo, Entity, Icd10Entity, Residual, SearchResults};
use serde::Deserialize;
use std::fmt;
use std::time::{Duration, Instant};
use tokio::sync::Mutex;
use who_fic_icd::icd10::Icd10Code;
use who_fic_icd::icd11::{Cluster, Icd11Code};

/// The real WHO OAuth2 token endpoint.
const DEFAULT_TOKEN_URL: &str = "https://icdaccessmanagement.who.int/connect/token";
/// The real WHO ICD-API base URL.
const DEFAULT_API_BASE_URL: &str = "https://id.who.int";
/// The default `Accept-Language` sent on every request.
const DEFAULT_LANGUAGE: &str = "en";
/// The API-Version header value every request carries, per WHO's spec.
const API_VERSION: &str = "v2";
/// How long before a cached token's reported expiry this client refetches
/// it, to avoid racing a request against the token expiring mid-flight.
const TOKEN_SAFETY_MARGIN: Duration = Duration::from_secs(60);
/// The default limit on opening a connection (API-2).
const DEFAULT_CONNECT_TIMEOUT: Duration = Duration::from_secs(10);
/// The default limit on a whole request, from connecting to the last byte of
/// the response body (API-2).
const DEFAULT_TIMEOUT: Duration = Duration::from_secs(60);

/// The instant a token fetched at `now` with a lifetime of `expires_in_secs` should be
/// refetched: its lifetime minus [`TOKEN_SAFETY_MARGIN`].
///
/// Fallback: `Duration::ZERO` for the usable lifetime — a token whose reported lifetime
/// is shorter than the safety margin is already inside the margin, so it counts as
/// expired at once and the next call refetches (the same as the margin's purpose).
/// A lifetime that cannot be represented as an `Instant` is a malformed token response
/// and is an [`IcdApiError::Auth`], not a clamped expiry (RCA-DECL-5).
fn token_expiry(now: Instant, expires_in_secs: u64) -> Result<Instant, IcdApiError> {
    let usable = Duration::from_secs(expires_in_secs)
        .checked_sub(TOKEN_SAFETY_MARGIN)
        .unwrap_or(Duration::ZERO); // Token management: already inside the margin.
    now.checked_add(usable)
        .ok_or_else(|| IcdApiError::Auth("token response expires_in is out of range".to_string()))
}

/// An async client for the WHO ICD-API (<https://id.who.int>).
///
/// Handles OAuth2 client-credentials authentication (fetching and caching
/// an access token, transparently refreshing it before it expires) and
/// exposes the subset of WHO's ICD-API endpoints this crate implements —
/// see `specs/who-fic-icd-api.md` for the full list and rationale for what
/// is out of scope.
///
/// Use [`IcdApiClient::builder`] for hosted access or [`IcdApiClient::local`] for local access. Cheap to clone-by-reference
/// (methods take `&self`); wrap in an `Arc` to share across tasks if
/// needed.
///
/// # Example
///
/// This example requires real WHO ICD-API credentials, registered for free
/// at <https://icd.who.int/icdapi>, and live network access — so it is
/// marked `no_run` rather than being a runnable doctest.
///
/// ```no_run
/// # async fn example() -> Result<(), Box<dyn std::error::Error>> {
/// use who_fic_icd_api::IcdApiClient;
///
/// let client = IcdApiClient::builder("my-client-id", "my-client-secret").build();
///
/// // Look up a Foundation entity by its numeric ID.
/// let entity = client.entity("257068234").await?;
/// println!("{}", entity.title.value);
///
/// // Resolve an ICD-11 MMS code to its entity and postcoordination axes.
/// let info = client.code_info("2024-01", "mms", "1A00").await?;
/// println!("{:?}", info.id);
/// # Ok(())
/// # }
/// ```
pub struct IcdApiClient {
    http: reqwest::Client,
    /// Used only for the token request. Never follows a redirect, unless the
    /// caller supplied the client (API-3).
    token_http: reqwest::Client,
    api_base_url: String,
    language: String,
    oauth: Option<OAuth>,
}

struct OAuth {
    token_url: String,
    client_id: String,
    client_secret: String,
    token: Mutex<Option<CachedToken>>,
}

impl fmt::Debug for OAuth {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let token_state = match self.token.try_lock() {
            Ok(guard) => {
                if guard.is_some() {
                    "<cached redacted>"
                } else {
                    "<none>"
                }
            }
            Err(_) => "<locked>",
        };
        f.debug_struct("OAuth")
            .field("token_url", &self.token_url)
            .field("client_id", &"<redacted>")
            .field("client_secret", &"<redacted>")
            .field("token", &token_state)
            .finish()
    }
}

impl fmt::Debug for IcdApiClient {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("IcdApiClient")
            .field("api_base_url", &self.api_base_url)
            .field("language", &self.language)
            .field("oauth", &self.oauth)
            .finish_non_exhaustive()
    }
}

struct CachedToken {
    access_token: String,
    expires_at: Instant,
}

#[derive(Deserialize)]
struct TokenResponse {
    access_token: String,
    expires_in: u64,
}

impl IcdApiClient {
    /// Builds a client for a local WHO ICD-API deployment without OAuth2.
    /// Supply the base URL before the `/icd` path.
    ///
    /// ```
    /// use who_fic_icd_api::IcdApiClient;
    /// let client = IcdApiClient::local("http://localhost:8080").language("fr").build();
    /// ```
    pub fn local(api_base_url: impl Into<String>) -> IcdApiClientBuilder {
        IcdApiClientBuilder {
            oauth: None,
            language: DEFAULT_LANGUAGE.to_string(),
            api_base_url: api_base_url.into(),
            http_client: None,
            connect_timeout: DEFAULT_CONNECT_TIMEOUT,
            timeout: DEFAULT_TIMEOUT,
        }
    }

    /// Starts building an [`IcdApiClient`] for the given OAuth2
    /// client-credentials (registered at <https://icd.who.int/icdapi>).
    ///
    /// ```
    /// use who_fic_icd_api::IcdApiClient;
    ///
    /// let client = IcdApiClient::builder("id", "secret").build();
    /// ```
    pub fn builder(
        client_id: impl Into<String>,
        client_secret: impl Into<String>,
    ) -> IcdApiClientBuilder {
        IcdApiClientBuilder {
            oauth: Some(OAuth {
                client_id: client_id.into(),
                client_secret: client_secret.into(),
                token_url: DEFAULT_TOKEN_URL.to_string(),
                token: Mutex::new(None),
            }),
            language: DEFAULT_LANGUAGE.to_string(),
            api_base_url: DEFAULT_API_BASE_URL.to_string(),
            http_client: None,
            connect_timeout: DEFAULT_CONNECT_TIMEOUT,
            timeout: DEFAULT_TIMEOUT,
        }
    }

    /// Fetches an ICD-11 Foundation entity by its numeric foundation ID
    /// (`GET /icd/entity/{id}`).
    ///
    /// `foundation_id` is passed through as a plain string, unvalidated —
    /// see `specs/who-fic-icd-api.md` for why (this crate does not model
    /// Foundation IDs as a typed code).
    pub async fn entity(&self, foundation_id: &str) -> Result<Entity, IcdApiError> {
        let url = format!(
            "{}/icd/entity/{}",
            self.api_base_url,
            percent_encode_path_segment(foundation_id)?
        );
        self.get_json(&url).await
    }

    /// Searches the ICD-11 Foundation (`GET /icd/entity/search?q=...`).
    pub async fn entity_search(&self, query: &str) -> Result<SearchResults, IcdApiError> {
        let url = format!(
            "{}/icd/entity/search?q={}",
            self.api_base_url,
            percent_encode_query_value(query)
        );
        self.get_json(&url).await
    }

    /// Fetches an ICD-11 linearization entity (`GET
    /// /icd/release/11/{releaseId}/{linearizationname}/{id}`), e.g.
    /// `release_id = "2024-01"` (or `"latest"`), `linearization = "mms"`.
    pub async fn linearization_entity(
        &self,
        release_id: &str,
        linearization: &str,
        id: &str,
    ) -> Result<Entity, IcdApiError> {
        let url = format!(
            "{}/icd/release/11/{}/{}/{}",
            self.api_base_url,
            percent_encode_path_segment(release_id)?,
            percent_encode_path_segment(linearization)?,
            percent_encode_path_segment(id)?
        );
        self.get_json(&url).await
    }

    /// Fetches a residual ("other specified" or "unspecified") ICD-11
    /// linearization entity (`GET
    /// /icd/release/11/{releaseId}/{linearizationname}/{id}/{residual}`).
    ///
    /// `id` is the numeric ID of the parent entity: WHO gives a residual
    /// category its parent's ID with `/other` or `/unspecified` appended.
    pub async fn linearization_residual_entity(
        &self,
        release_id: &str,
        linearization: &str,
        id: &str,
        residual: Residual,
    ) -> Result<Entity, IcdApiError> {
        let url = format!(
            "{}/icd/release/11/{}/{}/{}/{}",
            self.api_base_url,
            percent_encode_path_segment(release_id)?,
            percent_encode_path_segment(linearization)?,
            percent_encode_path_segment(id)?,
            residual.as_str()
        );
        self.get_json(&url).await
    }

    /// Searches within an ICD-11 linearization (`GET
    /// /icd/release/11/{releaseId}/{linearizationname}/search?q=...`).
    pub async fn search(
        &self,
        release_id: &str,
        linearization: &str,
        query: &str,
    ) -> Result<SearchResults, IcdApiError> {
        let url = format!(
            "{}/icd/release/11/{}/{}/search?q={}",
            self.api_base_url,
            percent_encode_path_segment(release_id)?,
            percent_encode_path_segment(linearization)?,
            percent_encode_query_value(query)
        );
        self.get_json(&url).await
    }

    /// Resolves a classification code (not a URI) to its entity and
    /// postcoordination axis breakdown (`GET
    /// /icd/release/11/{releaseId}/{linearizationname}/codeinfo/{code}`).
    ///
    /// For callers holding a typed [`Icd11Code`] or parsed postcoordination
    /// [`Cluster`], see [`IcdApiClient::code_info_typed`] and
    /// [`IcdApiClient::code_info_cluster`].
    pub async fn code_info(
        &self,
        release_id: &str,
        linearization: &str,
        code: &str,
    ) -> Result<CodeInfo, IcdApiError> {
        let url = format!(
            "{}/icd/release/11/{}/{}/codeinfo/{}",
            self.api_base_url,
            percent_encode_path_segment(release_id)?,
            percent_encode_path_segment(linearization)?,
            percent_encode_path_segment(code)?
        );
        self.get_json(&url).await
    }

    /// Convenience wrapper over [`IcdApiClient::code_info`] for callers
    /// holding a typed [`Icd11Code`], instead of calling `.as_str()`
    /// themselves.
    pub async fn code_info_typed(
        &self,
        release_id: &str,
        linearization: &str,
        code: &Icd11Code,
    ) -> Result<CodeInfo, IcdApiError> {
        self.code_info(release_id, linearization, code.as_str())
            .await
    }

    /// Convenience wrapper over [`IcdApiClient::code_info`] for callers
    /// holding a parsed postcoordination [`Cluster`], instead of
    /// formatting it themselves.
    pub async fn code_info_cluster(
        &self,
        release_id: &str,
        linearization: &str,
        cluster: &Cluster,
    ) -> Result<CodeInfo, IcdApiError> {
        let formatted = cluster.to_string();
        self.code_info(release_id, linearization, &formatted).await
    }

    /// Fetches an ICD-10 category by code, with its children (`GET
    /// /icd/release/10/{releaseId}/{code}`).
    ///
    /// For callers holding a typed [`who_fic_icd::icd10::Icd10Code`], see
    /// [`IcdApiClient::icd10_category_typed`].
    pub async fn icd10_category(
        &self,
        release_id: &str,
        code: &str,
    ) -> Result<Icd10Entity, IcdApiError> {
        let url = format!(
            "{}/icd/release/10/{}/{}",
            self.api_base_url,
            percent_encode_path_segment(release_id)?,
            percent_encode_path_segment(code)?
        );
        self.get_json(&url).await
    }

    /// Convenience wrapper over [`IcdApiClient::icd10_category`] for
    /// callers holding a typed [`Icd10Code`], instead of calling
    /// `.as_str()` themselves.
    pub async fn icd10_category_typed(
        &self,
        release_id: &str,
        code: &Icd10Code,
    ) -> Result<Icd10Entity, IcdApiError> {
        self.icd10_category(release_id, code.as_str()).await
    }

    /// Performs a `GET` against `url`, decoding a
    /// successful response as `T`.
    ///
    /// In hosted mode a 401 discards the token that was sent and retries once
    /// with a fresh one (API-4). A second 401 is returned to the caller.
    async fn get_json<T: serde::de::DeserializeOwned>(&self, url: &str) -> Result<T, IcdApiError> {
        let response = match &self.oauth {
            None => self.send(url, None).await?,
            Some(oauth) => {
                let mut retried = false;
                loop {
                    let token = oauth.access_token(&self.token_http).await?;
                    let response = self.send(url, Some(&token)).await?;
                    if response.status() != reqwest::StatusCode::UNAUTHORIZED {
                        break response;
                    }
                    oauth.discard(&token).await;
                    if retried {
                        break response;
                    }
                    retried = true;
                }
            }
        };

        let status = response.status();
        let body = read_body(response, API_LIMIT).await?;
        if !status.is_success() {
            return Err(IcdApiError::Status {
                status: status.as_u16(),
                body: String::from_utf8_lossy(&body).into_owned(),
            });
        }
        serde_json::from_slice(&body).map_err(IcdApiError::Decode)
    }

    /// Sends one API request with the headers WHO requires.
    async fn send(&self, url: &str, token: Option<&str>) -> Result<reqwest::Response, IcdApiError> {
        let mut request = self.http.get(url);
        if let Some(token) = token {
            request = request.bearer_auth(token);
        }
        request
            .header(reqwest::header::ACCEPT, "application/json")
            .header("API-Version", API_VERSION)
            .header("Accept-Language", &self.language)
            .send()
            .await
            .map_err(IcdApiError::Http)
    }
}

// API-1: count delivered bytes even for chunked responses.
const API_LIMIT: usize = 8 * 1024 * 1024;
const TOKEN_LIMIT: usize = 64 * 1024;

async fn read_body(mut response: reqwest::Response, limit: usize) -> Result<Vec<u8>, IcdApiError> {
    let mut body = Vec::new();
    while let Some(chunk) = response.chunk().await.map_err(IcdApiError::Http)? {
        if body
            .len()
            .checked_add(chunk.len())
            .is_none_or(|size| size > limit)
        {
            return Err(IcdApiError::ResponseTooLarge { limit });
        }
        // RCA-LEN-4: bounded above by `limit` via `checked_add`.
        body.try_reserve(chunk.len())
            .map_err(|_| IcdApiError::ResponseAllocation)?;
        body.extend_from_slice(&chunk);
    }
    Ok(body)
}

impl OAuth {
    /// Returns a valid access token, using the cached one if it has not yet
    /// reached its safety-margin expiry, otherwise fetching (and caching) a
    /// fresh one.
    ///
    /// Holds the token mutex across the fetch so concurrent callers
    /// serialize on it rather than each triggering their own token
    /// request: the first caller through the lock (per expiry) fetches and
    /// caches; everyone else either finds a still-valid cached token or
    /// waits their turn.
    async fn access_token(&self, http: &reqwest::Client) -> Result<String, IcdApiError> {
        let mut guard = self.token.lock().await;
        if let Some(cached) = guard.as_ref()
            && Instant::now() < cached.expires_at
        {
            return Ok(cached.access_token.clone());
        }

        let started = Instant::now();
        let response = self.fetch_token(http).await?;
        let expires_at = token_expiry(started, response.expires_in)?;
        let access_token = response.access_token;
        *guard = Some(CachedToken {
            access_token: access_token.clone(),
            expires_at,
        });
        Ok(access_token)
    }

    /// Drops the cached token if it is still `rejected`. When another task has
    /// already replaced it, the replacement is kept, so concurrent rejections
    /// of one token cause one refresh.
    async fn discard(&self, rejected: &str) {
        let mut guard = self.token.lock().await;
        if guard
            .as_ref()
            .is_some_and(|cached| cached.access_token == rejected)
        {
            *guard = None;
        }
    }

    /// Fetches a fresh access token from the token endpoint. A redirect is a
    /// non-2xx status here, so it fails without being followed.
    async fn fetch_token(&self, http: &reqwest::Client) -> Result<TokenResponse, IcdApiError> {
        let body = form_urlencode(&[
            ("grant_type", "client_credentials"),
            ("scope", "icdapi_access"),
            ("client_id", self.client_id.as_str()),
            ("client_secret", self.client_secret.as_str()),
        ]);

        let response = http
            .post(&self.token_url)
            .header(
                reqwest::header::CONTENT_TYPE,
                "application/x-www-form-urlencoded",
            )
            .body(body)
            .send()
            .await
            .map_err(|_| IcdApiError::Auth("token request failed".into()))?;

        let status = response.status();
        if !status.is_success() {
            return Err(IcdApiError::Auth(format!(
                "token endpoint returned HTTP {status}"
            )));
        }
        let body = read_body(response, TOKEN_LIMIT)
            .await
            .map_err(|err| IcdApiError::Auth(format!("token response: {err}")))?;
        serde_json::from_slice(&body)
            .map_err(|_| IcdApiError::Auth("malformed token response".into()))
    }
}

/// Builds an [`IcdApiClient`].
///
/// Created by [`IcdApiClient::builder`] or [`IcdApiClient::local`].
///
/// ```
/// use who_fic_icd_api::IcdApiClient;
///
/// let client = IcdApiClient::local("http://localhost:8080")
///     .language("fr")
///     .build();
/// ```
#[must_use = "builders do nothing unless `.build()` is called"]
pub struct IcdApiClientBuilder {
    oauth: Option<OAuth>,
    language: String,
    api_base_url: String,
    http_client: Option<reqwest::Client>,
    connect_timeout: Duration,
    timeout: Duration,
}

impl fmt::Debug for IcdApiClientBuilder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("IcdApiClientBuilder")
            .field("api_base_url", &self.api_base_url)
            .field("language", &self.language)
            .field("has_http_client", &self.http_client.is_some())
            .field("connect_timeout", &self.connect_timeout)
            .field("timeout", &self.timeout)
            .field("oauth", &self.oauth)
            .finish()
    }
}

impl IcdApiClientBuilder {
    /// Sets the `Accept-Language` sent on every API request. Defaults to
    /// `"en"`.
    ///
    /// ```
    /// use who_fic_icd_api::IcdApiClient;
    ///
    /// let client = IcdApiClient::builder("id", "secret").language("fr").build();
    /// ```
    pub fn language(mut self, language: impl Into<String>) -> Self {
        self.language = language.into();
        self
    }

    /// Overrides the OAuth2 token endpoint URL. Defaults to WHO's real
    /// token endpoint; overriding this is how tests point the client at a
    /// local mock server. Ignored in local deployment mode.
    ///
    /// ```
    /// use who_fic_icd_api::IcdApiClient;
    ///
    /// let client = IcdApiClient::builder("id", "secret")
    ///     .token_url("http://127.0.0.1:0/connect/token")
    ///     .build();
    /// ```
    pub fn token_url(mut self, token_url: impl Into<String>) -> Self {
        if let Some(oauth) = &mut self.oauth {
            oauth.token_url = trim_trailing_slash(token_url.into());
        }
        self
    }

    /// Overrides the ICD-API base URL (default `https://id.who.int`).
    /// Overriding this is how tests point the client at a local mock
    /// server.
    ///
    /// ```
    /// use who_fic_icd_api::IcdApiClient;
    ///
    /// let client = IcdApiClient::builder("id", "secret")
    ///     .api_base_url("http://127.0.0.1:0")
    ///     .build();
    /// ```
    pub fn api_base_url(mut self, api_base_url: impl Into<String>) -> Self {
        self.api_base_url = api_base_url.into();
        self
    }

    /// Supplies a pre-built [`reqwest::Client`] (e.g. to share a connection
    /// pool, configure a proxy, or set custom TLS options) instead of
    /// letting [`IcdApiClientBuilder::build`] construct a default one.
    ///
    /// The supplied client keeps its own settings, for API and token requests
    /// alike: [`IcdApiClientBuilder::connect_timeout`] and
    /// [`IcdApiClientBuilder::timeout`] have no effect on it, and a
    /// `reqwest::Client` has no overall timeout unless you set one. It also
    /// keeps its redirect policy. For hosted access, set
    /// `redirect(reqwest::redirect::Policy::none())`, because a redirect
    /// followed from the token endpoint can send the client secret to another
    /// host.
    ///
    /// ```
    /// use who_fic_icd_api::IcdApiClient;
    ///
    /// let custom = reqwest::Client::new();
    /// let client = IcdApiClient::local("http://localhost:8080")
    ///     .http_client(custom)
    ///     .build();
    /// ```
    pub fn http_client(mut self, http_client: reqwest::Client) -> Self {
        self.http_client = Some(http_client);
        self
    }

    /// Limits how long opening a connection may take. Defaults to 10 seconds.
    /// Applies to API and token requests. Ignored when
    /// [`IcdApiClientBuilder::http_client`] supplies the client.
    ///
    /// ```
    /// use std::time::Duration;
    /// use who_fic_icd_api::IcdApiClient;
    ///
    /// let client = IcdApiClient::builder("id", "secret")
    ///     .connect_timeout(Duration::from_secs(3))
    ///     .build();
    /// ```
    pub fn connect_timeout(mut self, connect_timeout: Duration) -> Self {
        self.connect_timeout = connect_timeout;
        self
    }

    /// Limits how long one HTTP request may take in total, from connecting to
    /// the end of the response body. Defaults to 60 seconds. Applies to each
    /// API request and each token request separately. Ignored when
    /// [`IcdApiClientBuilder::http_client`] supplies the client.
    ///
    /// ```
    /// use std::time::Duration;
    /// use who_fic_icd_api::IcdApiClient;
    ///
    /// let client = IcdApiClient::local("http://localhost:8080")
    ///     .timeout(Duration::from_secs(5))
    ///     .build();
    /// ```
    pub fn timeout(mut self, timeout: Duration) -> Self {
        self.timeout = timeout;
        self
    }

    /// Builds the [`IcdApiClient`].
    ///
    /// # Panics
    ///
    /// If either configured HTTP client cannot be built, for example when
    /// TLS initialization fails. A client supplied through
    /// [`IcdApiClientBuilder::http_client`] avoids this.
    ///
    /// ```
    /// use who_fic_icd_api::IcdApiClient;
    ///
    /// let client = IcdApiClient::builder("id", "secret").build();
    /// ```
    pub fn build(self) -> IcdApiClient {
        let (http, token_http) = match self.http_client {
            Some(client) => (client.clone(), client),
            None => {
                // Install the aws-lc-rs provider, whose default key-exchange
                // groups put the post-quantum hybrid X25519MLKEM768 first. This
                // matters only when another dependency links a second provider;
                // an Err only means a process-wide provider is already installed.
                let _ = rustls::crypto::aws_lc_rs::default_provider().install_default();
                let builder = || {
                    reqwest::Client::builder()
                        .connect_timeout(self.connect_timeout)
                        .timeout(self.timeout)
                };
                (
                    default_client(builder()),
                    default_client(builder().redirect(reqwest::redirect::Policy::none())),
                )
            }
        };
        IcdApiClient {
            http,
            token_http,
            oauth: self.oauth,
            api_base_url: trim_trailing_slash(self.api_base_url),
            language: self.language,
        }
    }
}

/// A default client would lose the timeouts and the token redirect policy.
#[expect(
    clippy::expect_used,
    reason = "RCA-EXC-6: build documents a panic on HTTP initialization failure"
)]
fn default_client(builder: reqwest::ClientBuilder) -> reqwest::Client {
    builder
        .build()
        .expect("failed to build configured HTTP client")
}

fn trim_trailing_slash(mut s: String) -> String {
    while s.ends_with('/') {
        s.pop();
    }
    s
}

/// Percent-encodes a single URL path segment (unreserved characters per
/// RFC 3986 pass through; everything else becomes `%XX`).
///
/// This crate has no dependency capable of doing this for it (no `url` or
/// `percent-encoding` crate, per `specs/architecture.md`'s dependency
/// discipline, and `reqwest`'s own helpers for this are gated behind the
/// `query`/`form` features this crate does not enable) — the encoding rules
/// are small and fixed, so a hand-written encoder is the same tradeoff this
/// workspace already makes for code-parsing grammars.
///
/// Rejects an empty, `.` or `..` segment (API-5): URL parsing resolves dot
/// segments, even percent-encoded ones, which would change the endpoint.
fn percent_encode_path_segment(input: &str) -> Result<String, IcdApiError> {
    if matches!(input, "" | "." | "..") {
        return Err(IcdApiError::InvalidPathSegment);
    }
    Ok(percent_encode(input))
}

/// Percent-encodes a URL query *value* (same rule as a path segment for
/// this crate's purposes: WHO's `q` parameter is passed as a normal
/// percent-encoded query value, not `application/x-www-form-urlencoded`
/// space-as-`+` encoding, which only applies to request bodies).
fn percent_encode_query_value(input: &str) -> String {
    percent_encode(input)
}

fn percent_encode(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for byte in input.bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(char::from(byte));
            }
            _ => {
                out.push('%');
                out.push_str(&format!("{byte:02X}"));
            }
        }
    }
    out
}

/// Encodes `pairs` as an `application/x-www-form-urlencoded` body: percent
/// encoding as above, but with a literal space encoded as `+` (per the
/// `application/x-www-form-urlencoded` spec, rather than a URL query's
/// `%20`), joined with `&`.
fn form_urlencode(pairs: &[(&str, &str)]) -> String {
    pairs
        .iter()
        .map(|(key, value)| {
            format!(
                "{}={}",
                percent_encode(key).replace("%20", "+"),
                percent_encode(value).replace("%20", "+")
            )
        })
        .collect::<Vec<_>>()
        .join("&")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[should_panic(expected = "failed to build configured HTTP client")]
    fn failed_client_build_does_not_fall_back_to_defaults() {
        // An invalid header fails just this builder. A fresh default would succeed.
        let builder = reqwest::Client::builder().user_agent("invalid\nheader");
        let _ = default_client(builder);
    }

    #[test]
    fn token_expiry_subtracts_the_margin() {
        let now = Instant::now();
        // Last lifetime that leaves usable time: margin + 1 s.
        assert_eq!(
            token_expiry(now, 61).ok(),
            Some(now + Duration::from_secs(1))
        );
        // Exactly the margin: usable is zero (no fallback needed).
        assert_eq!(token_expiry(now, 60).ok(), Some(now));
        // First failing subtraction: margin - 1 s falls back to ZERO, so already expired.
        assert_eq!(token_expiry(now, 59).ok(), Some(now));
        assert_eq!(token_expiry(now, 0).ok(), Some(now));
    }

    #[test]
    fn token_expiry_rejects_an_unrepresentable_lifetime() {
        assert!(matches!(
            token_expiry(Instant::now(), u64::MAX),
            Err(IcdApiError::Auth(message)) if message == "token response expires_in is out of range"
        ));
    }

    #[test]
    fn percent_encode_leaves_unreserved_characters_alone() {
        assert_eq!(percent_encode("abc-XYZ_123.~"), "abc-XYZ_123.~");
    }

    #[test]
    fn percent_encode_escapes_reserved_characters() {
        assert_eq!(percent_encode("a b&c"), "a%20b%26c");
    }

    #[test]
    fn form_urlencode_uses_plus_for_space() {
        let body = form_urlencode(&[("grant_type", "client credentials")]);
        assert_eq!(body, "grant_type=client+credentials");
    }

    #[test]
    fn form_urlencode_joins_multiple_pairs_with_ampersand() {
        let body = form_urlencode(&[("a", "1"), ("b", "2")]);
        assert_eq!(body, "a=1&b=2");
    }

    #[test]
    fn trim_trailing_slash_removes_all_trailing_slashes() {
        assert_eq!(
            trim_trailing_slash("https://id.who.int/".to_string()),
            "https://id.who.int"
        );
        assert_eq!(
            trim_trailing_slash("https://id.who.int".to_string()),
            "https://id.who.int"
        );
    }
}
