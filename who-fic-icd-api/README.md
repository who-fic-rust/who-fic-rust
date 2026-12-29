# who-fic-icd-api

[![crates.io](https://img.shields.io/crates/v/who-fic-icd-api.svg)](https://crates.io/crates/who-fic-icd-api)
[![docs.rs](https://img.shields.io/docsrs/who-fic-icd-api)](https://docs.rs/who-fic-icd-api)
[![CI](https://github.com/who-fic-rust/who-fic-rust/actions/workflows/ci.yml/badge.svg)](https://github.com/who-fic-rust/who-fic-rust/actions/workflows/ci.yml)
[![license](https://img.shields.io/crates/l/who-fic-icd-api.svg)](#license)

An async client for the World Health Organization (WHO)
[ICD-API](https://icd.who.int/icdapi) (`id.who.int`) — the live web
service WHO runs for looking up and searching ICD-10 and ICD-11 entities.

Part of the [WHO-FIC-Rust](https://github.com/who-fic-rust/who-fic-rust)
workspace. Unlike every other crate in that workspace, this one makes
network calls: it's the live-data companion to
[`who-fic-icd`](https://crates.io/crates/who-fic-icd), for when you need
an entity's actual title or want to resolve a postcoordinated code's axes
— information that requires asking WHO, not something this crate (or any
crate in this workspace) bundles or vendors.

For hosted access, supply your own WHO ICD-API credentials, registered at
<https://icd.who.int/icdapi>, subject to WHO's own terms and rate limits.

Endpoint paths, headers, and the OAuth2 flow are verified directly against
WHO's own OpenAPI spec (`https://id.who.int/swagger/v2/swagger.json`); see
`specs/who-fic-icd-api.md` in the repository for the full reference.

## Install

```toml
[dependencies]
who-fic-icd-api = "0.8"
who-fic-icd = "0.10"   # for typed codes, e.g. Icd11Code
```

## Example

```rust
use who_fic_icd_api::IcdApiClient;

async fn example() -> Result<(), Box<dyn std::error::Error>> {
    let client = IcdApiClient::builder("my-client-id", "my-client-secret").build();

    // Look up a Foundation entity by its numeric ID.
    let entity = client.entity("257068234").await?;
    println!("{}", entity.title.value);

    // Resolve an ICD-11 MMS code to its entity and postcoordination axes.
    let info = client.code_info("2024-01", "mms", "1A00").await?;
    println!("{:?}", info.id);
    Ok(())
}
```

(This example needs real WHO ICD-API credentials and network access, so
it isn't run as part of this README's tests.)

For a runnable version chaining this crate with `who-fic-icd` — parse a
code offline, then resolve it live — see
[`examples/lookup_code.rs`](examples/lookup_code.rs) (or pass
`WHO_ICD_API_BASE_URL=http://localhost:8080` for an unauthenticated local
deployment). Both runnable examples require exactly one mode. Unset the
base URL for hosted access. For local access, unset both credential variables
and use an HTTP or HTTPS base URL without credentials, query or fragment.
Empty settings count as errors.

```sh
WHO_ICD_API_CLIENT_ID=... WHO_ICD_API_CLIENT_SECRET=... \
    cargo run --example lookup_code -p who-fic-icd-api -- 1A00
WHO_ICD_API_BASE_URL=http://localhost:8080 \
    cargo run --example lookup_code -p who-fic-icd-api -- 1A00
```

To check a cluster against a specific MMS release, quote the cluster
and pass the release as the second argument. Use a release available
on your deployment. The example shows the locally parsed stems, then
the code and axes returned by the API.

```sh
WHO_ICD_API_BASE_URL=http://localhost:8080 \
    cargo run --example lookup_code -p who-fic-icd-api -- 'DD51&XK8G/ME24.2&XT5R' 2025-01
```

[`examples/search_and_traverse.rs`](examples/search_and_traverse.rs) covers
free-text search and one level of parents for the first hit with a numeric
Foundation ID. Both examples default to MMS `2024-01` when the release is
omitted. Quote a multiword query so it occupies one argument.

```sh
WHO_ICD_API_BASE_URL=http://localhost:8080 \
    cargo run --example search_and_traverse -p who-fic-icd-api -- 'example query' 2025-01
```

## What this crate implements

- OAuth2 client-credentials authentication, with automatic token caching
  and refresh, including when WHO rejects a token early.
- `entity` / `entity_search` — WHO's ICD-11 Foundation.
- `linearization_entity` / `search` — a specific linearization (e.g. MMS).
- `linearization_residual_entity` — its "other specified" and "unspecified"
  categories.
- `code_info` / `code_info_typed` / `code_info_cluster` — resolve a
  classification code (accepting `&str`, `Icd11Code`, or `Cluster`) to its
  entity and postcoordination axis breakdown.
- `icd10_category` / `icd10_category_typed` — ICD-10 category lookup by
  code.

See `specs/who-fic-icd-api.md` for what's deliberately out of scope so far
(autocode, describe, lookup, POST search, and a few other endpoints WHO's
API exposes).

## Local deployments

For a [local WHO deployment](https://icd.who.int/docs/icd-api/ICDAPI-LocalDeployment/),
use `IcdApiClient::local("http://localhost:8080").language("fr").build()`.
The base URL precedes `/icd`. The client skips OAuth2 and retains the
canonical WHO identifiers in responses. Changing the hosted builder's
`api_base_url` alone keeps OAuth2 enabled.

## Timeouts and custom clients

Connecting may take 10 seconds and a whole request 60 seconds. Change this
with `IcdApiClientBuilder::connect_timeout` and `::timeout`. A client that you
pass to `::http_client` keeps its own settings. For hosted access, build it with
`reqwest::redirect::Policy::none()`: a redirected token request would send your
client secret to another address.

## Response limits

API responses are limited to 8 MiB and successful token responses to
64 KiB. Error formatting omits response bodies. Treat the raw
`IcdApiError::Status` body and decoder source as potentially sensitive.

## Testing without WHO credentials

`IcdApiClientBuilder::token_url` / `::api_base_url` let you point the
client at a local mock server instead of the real WHO endpoints — this
crate's own test suite uses that with `wiremock`, with no live network
access or credentials required.

## License

Licensed under any one of the following, at your option: `MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only OR OGL-UK-3.0 OR CC-BY-SA-4.0`. See [LICENSE-MIT](LICENSE-MIT), [LICENSE-APACHE](LICENSE-APACHE), and the [repository LICENSE.md](https://github.com/who-fic-rust/who-fic-rust/blob/main/LICENSE.md).
