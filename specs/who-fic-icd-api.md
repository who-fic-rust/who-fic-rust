# Spec: `who-fic-icd-api`

An async client for the **WHO ICD-API** (`id.who.int`), the live web
service WHO runs for looking up and searching ICD-10 and ICD-11 entities.
This is the only workspace crate making network calls. It also supports
[local deployments](https://icd.who.int/docs/icd-api/ICDAPI-LocalDeployment/).

Depends on [`who-fic-icd`](who-fic-icd.md) for `Icd10Code`/`Icd11Code` (not
optional — this crate's whole purpose is being their live-data companion).

## Licensing / operational note

For hosted access the user supplies their own WHO ICD-API credentials (registered at
`icd.who.int/icdapi`, free registration, subject to WHO's terms and rate
limits). This crate is a thin, honest wrapper around WHO's REST API; it
does not cache, redistribute, or bundle any response content beyond a
process-lifetime in-memory OAuth2 token cache.

## Verified against WHO's own OpenAPI spec (2026-08-04)

Fetched directly from `https://id.who.int/swagger/v2/swagger.json` (the
spec backing `https://id.who.int/swagger/index.html`, linked from the
ICD-API v2 docs as "the API-Reference"). Endpoint paths and parameters
below are taken directly from that spec, not guessed.

### Local deployment

`IcdApiClient::local(api_base_url: impl Into<String>) -> IcdApiClientBuilder`
explicitly selects unauthenticated mode. Requests use the deployment base
including any path prefix. No credentials, token requests, or bearer
headers are added, even if `token_url` is set. Callers supplying a custom
HTTP client control its own default headers. Keep canonical WHO response
URIs unchanged. All paths, language and version headers, decoding and
errors are shared with hosted mode. Overriding the hosted builder's base
URL alone still requires OAuth2.

### Example configuration

`lookup_code` and `search_and_traverse` share one environment parser.
Hosted mode requires both `WHO_ICD_API_CLIENT_ID` and
`WHO_ICD_API_CLIENT_SECRET` with `WHO_ICD_API_BASE_URL` unset.
Local mode requires only `WHO_ICD_API_BASE_URL` and uses `IcdApiClient::local`.
The deployment URL must use HTTP or HTTPS with a host and may include a path
prefix. Reject embedded credentials, queries and fragments.

Reject mixed or incomplete settings and any blank or non-Unicode value
before building a client or making a request. Errors must omit the values.
Test both modes with synthetic inputs and verify a local deployment receives
only an unauthenticated GET. These rules apply only to the examples.

The examples accept `lookup_code [CODE [RELEASE]]` and
`search_and_traverse [QUERY [RELEASE]]`. Omitted arguments default to
`1A00` or `cholera` and MMS release `2024-01`. Reject blank, non-Unicode
or surplus arguments and the release segments `.` and `..` before any
request. Pass the chosen release to both bare-code and cluster lookups
and to MMS search. Print the requested release alongside the result.
The server determines which release names exist.

For one-level Foundation traversal, select the first search hit with a
numeric ID. Extract the final ASCII decimal path segment after dropping
query, fragment, trailing slashes and an optional residual suffix
(`/other` or `/unspecified`). Preserve leading zeros. Apply the same rule
to each parent reference, skipping unusable IDs. Only the MMS search
uses the release ID. Never follow a returned URI directly.

### Hosted authentication

- Token endpoint: `POST https://icdaccessmanagement.who.int/connect/token`
- Body (`application/x-www-form-urlencoded`): `grant_type=client_credentials`,
  `scope=icdapi_access`, `client_id=...`, `client_secret=...`
- Response JSON: `access_token`, `token_type` (`"Bearer"`), `expires_in`
  (seconds, observed ~3600). The client reads `access_token` and
  `expires_in` only; `token_type` is not modeled — the Bearer scheme is
  what WHO issues, and the client sends it unconditionally.
- Every API request thereafter carries `Authorization: Bearer <access_token>`.

### Required headers on every API request

- `Authorization: Bearer <token>` (hosted only)
- `Accept: application/json` (WHO also accepts `application/ld+json`; this
  crate always sends `application/json`)
- `API-Version: v2`
- `Accept-Language: <lang>` (e.g. `en`; configurable, defaults to `en`)

### Endpoints implemented (path : purpose)

| Path | Purpose |
|---|---|
| `GET /icd/entity/{id}` | ICD-11 Foundation entity by its numeric foundation ID |
| `GET /icd/entity/search?q=...` | Foundation-wide search |
| `GET /icd/release/11/{releaseId}/{linearizationname}/{id}` | ICD-11 linearization entity (e.g. `releaseId="2024-01"` or `"latest"`, `linearizationname="mms"`) |
| `GET /icd/release/11/{releaseId}/{linearizationname}/{id}/{residual}` | A residual category, `other` (`.Y`) or `unspecified` (`.Z`), of the entity `id` |
| `GET /icd/release/11/{releaseId}/{linearizationname}/search?q=...` | Search within a linearization |
| `GET /icd/release/11/{releaseId}/{linearizationname}/codeinfo/{code}` | Resolve a classification **code** (not a URI) to its entity, including postcoordination axis breakdown (`stemCode`, plus axis arrays like `laterality`/`specificAnatomy` for cluster codes) — the natural pairing with this workspace's `Icd11Code`/`Cluster` types |
| `GET /icd/release/10/{releaseId}/{code}` | ICD-10 category by code, with its children |

`releaseId`/`linearizationname`/`code`/`id`/query strings are passed
through as plain strings this crate does not further validate — WHO
controls what values are valid, and hardcoding assumptions here (e.g.
which releases exist) would drift. Callers may pass `Icd10Code`/`Icd11Code`
values via `.as_str()`, or raw strings for foundation-only lookups that
don't have a corresponding local type. Note `entity()` takes the bare
numeric foundation ID, **not** the full `http://id.who.int/icd/entity/…`
URI that appears in response `id` fields — extract the trailing segment
first. The crate does percent-encode every path segment and query value
it interpolates (hand-rolled, unit-tested encoders; the base URLs are
trailing-slash-normalized), so a full URI passed by mistake produces a
well-formed request for a nonexistent entity, typically surfacing as
`IcdApiError::Status` with a 404.

**API-5. Path segments.** Encoding cannot make an empty, `.` or `..` segment
safe: URL parsing resolves dot segments, encoded or not, so the request would
reach a different endpoint. Such an argument fails with `InvalidPathSegment`
before anything is sent, including a token request.

Endpoints present in the spec but **not implemented** in this crate
(document as future extension, don't stub): `/icd/entity/autocode`,
`/icd/release/11/{releaseId}/{linearizationname}/autocode`,
`/icd/release/11/{releaseId}/{linearizationname}/describe`,
`/icd/release/11/{releaseId}/{linearizationname}/lookup`,
`/icd/release/11/{releaseId}/codedit`, `/icd/release/11/{releaseId}/doris`,
the bare `/icd/release/11/{linearizationname}` (no releaseId) variants, and
`POST` search (only `GET` search is implemented; the WHO docs note `POST`
exists only as a workaround for URLs longer than the 2KB `GET` limit).

### Response shapes

Checked against the [WHO OpenAPI v2 schemas](https://id.who.int/swagger/v2/swagger.json)
on 2026-12-15. The client decodes a subset of the fields and ignores
unknown properties. Missing and null lists of children, parents, search
hits or suggestions produce empty vectors. Invalid list members fail
decoding. Response types implement `Deserialize` only.

- `Entity` (FoundationEntity or LinearizationEntity) requires the JSON-LD
  `@id` URI and `title`. `definition`, `browserUrl` and `code` are optional.
  `title` and `definition` use `LangString` (`@language`, `@value`). WHO marks
  `@value` as nullable: null and absent both read as an empty string (API-6).
  `parent` and `child` are lists of URI strings.
- `Icd10Entity` (ICD10Entity) is a separate type. Its `parent` is
  `Option<String>`, a single URI or absent/null. Its `@id` is optional.
  Other modeled fields match `Entity`.
- `CodeInfo` requires the resolved `code`; a null `code` fails decoding. The
  JSON-LD `@id` is optional, as are `stemId`, `stemCode`, `simplifiedCode` and
  `simplifiedStemCode`. An array with a member that is not a string fails
  decoding. Additional arrays of strings outside JSON-LD metadata are axes
  (`HashMap<String, Vec<String>>`). Null axes are absent. A caller can
  pass a formatted `Cluster` to `code_info` for a named MMS release.
  Offline validation would require that release's stem-to-axis bindings,
  allowed value sets, cardinalities and combination rules.
- `SearchResults` (ISearchResult) retains `error` (absent means false) and
  optional `errorMessage`. The search example reports in-band errors before
  counting hits. `words` is a `Vec<GuessWord>` with optional `label` and
  boolean `dontChangeResult` (absent means false).
  `destinationEntities` is a `Vec<SearchResultEntity>` (ISimpleEntity)
  with optional `id` (alias `@id`), `title`, `score`, `stemId`, `chapter` and
  `the_code` (WHO's `theCode`, the classification code of the hit).
  Score is a finite, unitless JSON number decoded to nearest `f64`,
  absent/null when unknown. Invalid or overflowing scores fail decoding.

## Design

### `IcdApiClient`

```rust
pub struct IcdApiClient { /* ... */ }

impl IcdApiClient {
    pub fn local(api_base_url: impl Into<String>) -> IcdApiClientBuilder;
    pub fn builder(client_id: impl Into<String>, client_secret: impl Into<String>)
        -> IcdApiClientBuilder;

    pub async fn entity(&self, foundation_id: &str) -> Result<Entity, IcdApiError>;
    pub async fn entity_search(&self, query: &str) -> Result<SearchResults, IcdApiError>;
    pub async fn linearization_entity(&self, release_id: &str, linearization: &str, id: &str)
        -> Result<Entity, IcdApiError>;
    pub async fn linearization_residual_entity(
        &self,
        release_id: &str,
        linearization: &str,
        id: &str,
        residual: Residual,
    ) -> Result<Entity, IcdApiError>;
    pub async fn code_info(&self, release_id: &str, linearization: &str, code: &str)
        -> Result<CodeInfo, IcdApiError>;
    pub async fn code_info_typed(&self, release_id: &str, linearization: &str, code: &Icd11Code)
        -> Result<CodeInfo, IcdApiError>;
    pub async fn code_info_cluster(
        &self,
        release_id: &str,
        linearization: &str,
        cluster: &Cluster,
    ) -> Result<CodeInfo, IcdApiError>;
    pub async fn search(&self, release_id: &str, linearization: &str, query: &str)
        -> Result<SearchResults, IcdApiError>;
    pub async fn icd10_category(&self, release_id: &str, code: &str)
        -> Result<Icd10Entity, IcdApiError>;
    pub async fn icd10_category_typed(&self, release_id: &str, code: &Icd10Code)
        -> Result<Icd10Entity, IcdApiError>;
}
```

(`entity_search` — foundation-wide search — is in the endpoint table above
but was missing from an earlier draft of this method list; the
`*_typed` methods are the "Typed-code convenience" described below, listed
here too for a complete signature reference.)

`Residual` is `#[non_exhaustive]` with `Other` and `Unspecified`; `as_str()`
gives WHO's path segment, `"other"` or `"unspecified"`.

`IcdApiClientBuilder` (marked `#[must_use]`) configures, via methods of the same names:
`client_id`/`client_secret` (required, taken by `builder()`),
`.language(...)` (default `"en"`), `.token_url(...)` and
`.api_base_url(...)` (default the real WHO URLs; overridable — this is
the hook that makes the crate testable without live WHO credentials, by
pointing at a local mock server), an optional pre-built
`.http_client(reqwest::Client)` (so callers can share a connection pool /
configure proxies / TLS), `.connect_timeout(Duration)`, `.timeout(Duration)`
and `.build()`.

**API-2. Timeouts.** Opening a connection may take 10 seconds and a whole
request, from connecting to the last byte of the body, 60 seconds. Both limits
apply to API and token requests, can be changed on the builder, and fail as
`Http` or, for the token request, `Auth`. They are resource limits, not values
from WHO. A client supplied through `http_client` keeps its own settings, and
the two builder methods then have no effect.

Both `IcdApiClient` and `IcdApiClientBuilder` implement custom
`std::fmt::Debug` that redacts `client_id`, `client_secret`, any cached
`access_token`, and any userinfo, query, or fragment component of
`api_base_url` and `token_url`.

**Base URL validation.** `api_base_url` and `token_url` must use `http://` or
`https://` with a non-empty host and no embedded credentials (`@` in
authority), query (`?`), fragment (`#`), backslashes, whitespace or controls.
Parse the endpoint with the HTTP client's URL parser before dispatch, including
host and port validation. Omit malformed endpoints from debug output.
Invalid `api_base_url` fails with
`IcdApiError::InvalidBaseUrl` before any token or API request is sent; invalid
`token_url` fails with `IcdApiError::Auth` before sending a token request.

`.build()` without `http_client` installs the `rustls` `aws-lc-rs` crypto
provider (if no process-wide provider is installed yet) and builds
its own `reqwest` clients: one for the API and one, which follows no
redirects, for the token endpoint. If `reqwest` cannot build a client, `build`
panics immediately without retrying with default settings. Test this with
a builder that rejects an invalid header. TLS 1.3 then prefers the post-quantum hybrid
`X25519MLKEM768`; see "Cryptography" in [architecture.md](architecture.md).
The crate never links `ring`.

This crate has no `[features]` table — `serde` is a required dependency
(the client cannot function without deserializing WHO's JSON), unlike the
optional-`serde` convention elsewhere in the workspace.

No blocking/sync API — async only, via `reqwest`, matching modern Rust
HTTP client conventions. The crate does not bundle a Tokio runtime; callers
supply their own (standard practice for async libraries).

### Bounded responses (API-1) and requests (API-7)

The client buffers up to 8 MiB for each API response (including errors)
and 64 KiB for each successful token response. These are client resource
limits. Count actual bytes as chunks arrive, independent of Content-Length.
The count is exact from zero through the inclusive limit (`usize` buffer
length). Overflow or excess fails with `ResponseTooLarge { limit }` for
API responses and `Auth` for token responses. A failed reservation returns
`ResponseAllocation` or `Auth`. No truncation or fallback. Discard failed
token responses without reading the body. Error `Display` and `Debug`
omit bodies, URLs and decoder input. The caller can inspect a bounded
`Status.body` or the original `Decode` source explicitly.

**API-7. Bounded requests.** Encoded API request URLs are bounded to 8 KiB
(`8,192` bytes) and OAuth2 token form bodies to 16 KiB (`16,384` bytes). Exact
encoded byte lengths are computed with checked arithmetic before reserving the
output buffer (`String::try_reserve_exact`). Exceeding the URL limit fails
with `RequestTooLarge { limit }` (and reservation failure with
`RequestAllocation`) before any token or API request is sent; exceeding the
token body limit or failing to reserve that buffer returns `Auth` with a distinct reason. The same 8 KiB limit applies to endpoint
strings after removing trailing slashes and to the serialized URL including
any percent-encoding of a deployment prefix. An oversized token URL fails
with `Auth`. Check a typed cluster's canonical byte length against the URL
limit before allocating its formatted string. These are exact `usize` byte
counts with no rounding, truncation or fallback (RCA-DECL-1, RCA-LEN-4).

### Token management

The client caches its OAuth2 access token in memory behind a
`tokio::sync::Mutex` held *across* the refresh fetch — so concurrent
requests never each fetch a fresh token, at the accepted cost that all
requests briefly serialize behind an in-flight refresh — and
transparently refetches once expired (tracking `expires_in` against the
start of the token request, refreshing 60 seconds before actual expiry). Token
lifetimes are required whole seconds (`u64`). A lifetime below the
60-second margin has zero usable cache duration because refresh is already
due. Malformed values and unrepresentable expiry instants fail with
`Auth`, without rounding or replacing the value. Token fetch failures surface as `IcdApiError::Auth` — including non-2xx
*token-endpoint* responses and malformed token JSON, which map to `Auth`,
not `Status`/`Decode` (those two describe API-endpoint responses only).

**API-3. Token redirects.** The token request carries the client secret, and a
307 or 308 redirect would send it on to another address. The crate's own client
follows no redirect there, so a 3xx response is `Auth`. The crate cannot change
the redirect policy of a client supplied through `http_client`; the rustdoc
tells hosted callers to set `redirect::Policy::none()` on it.

**API-4. Rejected token.** WHO can reject a token before it expires. In hosted
mode a 401 from the API discards the token that was sent, fetches a new one and
repeats the request once. A second 401 also discards the rejected token before
reading the response body and returns `Status` without a third request. The cached
token is discarded only if it is still the rejected one, so concurrent
rejections share one refresh. Local mode never repeats a request.

### `IcdApiError`

`#[non_exhaustive]`, `std::error::Error + Display + Debug`. Variants at
minimum: `Auth(String)` (token fetch/refresh failed — carries a
description, see the token-endpoint carve-out above), `Http`
(transport-level `reqwest::Error` with its URL removed, so the search text
is not reachable through `source()`), `Status { status: u16, body: String }`
(a non-2xx *API* response), `Decode` (an API response body didn't parse
as the expected JSON shape), `ResponseTooLarge { limit }`, `ResponseAllocation`
(API-1), `InvalidPathSegment` (API-5), `InvalidBaseUrl`, `RequestTooLarge { limit }`,
and `RequestAllocation` (API-7). `IcdApiError::status(&self) -> Option<u16>`
returns `Some(status)` for `IcdApiError::Status { status, .. }` and
`None` for all other variants.

### Typed-code convenience

Thin wrapper methods/impls so callers with a `who_fic_icd::icd11::Icd11Code`,
`who_fic_icd::icd11::Cluster`, or `who_fic_icd::icd10::Icd10Code` don't have
to call `.as_str()` or `.to_string()` themselves (`code_info_typed`,
`code_info_cluster`, `icd10_category_typed`).

## Testing

No live WHO credentials are available to this workspace, so the test
suite must not depend on network access to the real WHO API. Use
`wiremock` (a dev-dependency) to run a local mock HTTP server implementing
just enough of the token endpoint and one or two API endpoints to exercise:
token fetch, token caching (second call doesn't re-fetch), concurrent
token-fetch coalescing, token refresh
after simulated expiry, a successful `entity`/`code_info` call parsing a
hand-written fixture response JSON (shaped per the "Response shapes"
section above — do not vendor a real WHO response, WHO's response bodies
are also part of the classification content), a non-2xx response mapping
to `IcdApiError::Status`, and a malformed-JSON response mapping to
`IcdApiError::Decode`. Also cover a silent server on both endpoints, token
redirects, a token rejected once, always and concurrently, and each unusable
path segment on each method that takes one.

## Non-goals

- Foundation-wide graph traversal / recursive descendant fetching.
- Any caching beyond the OAuth2 token itself (no response cache — that's
  a reasonable future extension, not in scope now).
- Rate-limit backoff/retry logic; API-4 is the only retry (WHO's rate limits are account-tier
  specific and not documented precisely enough to hardcode a policy;
  callers needing this should wrap calls themselves for now).
