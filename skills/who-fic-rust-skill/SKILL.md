---
name: who-fic-rust-skill
description: Help someone use who-fic-rust, Rust crates for the WHO Family of International Classifications (ICD-10, ICD-11, ICF, ICHI) - validated code types, parsers for WHO's TSV (linearization) and ClaML XML exports, and an async client for the live WHO ICD-API. Use when a task involves parsing or validating ICD/ICF/ICHI codes in Rust, loading a WHO export file the user obtained, or calling the ICD-API. Not for changing this repository - see who-fic-rust-maintainer-skill.
---

# who-fic-rust-skill - using the WHO-FIC crates

One workspace of crates. They implement code **syntax, structure and validation** only. WHO owns the
copyright on classification content (titles, definitions, full tabular lists); these crates never bundle it. You
supply your own WHO export file or ICD-API credentials. Small codes like `A00`, `8B20`, `b280`, `KAB.DB.AD`
are fine as examples. Maintaining the repo is the sibling `who-fic-rust-maintainer-skill`.

| Crate | Purpose |
| --- | --- |
| `who-fic` | Thin wrapper: features `icd` `icf` `ichi` (default) plus `serde`, `claml`, `linearization`, `icd-api`, `fake`, `cli`, `full` |
| `who-fic-core` | Shared `Classification`/`FicError` (re-exported by `who-fic`) |
| `who-fic-fake` | Fake codes with invented titles |
| `who-fic-cli` | The `who-fic` command: `who-fic check` (code syntax), `who-fic fake` |
| `who-fic-icd` | `icd10::Icd10Code`, `icd11::Icd11Code` (+ `ExtensionCode`, `Cluster`) |
| `who-fic-icf` | `IcfCode` (`ancestors()`), `QualifiedIcfCode` |
| `who-fic-ichi` | `IchiCode`, `Target`/`Action`/`Means` |
| `who-fic-linearization` | Parser for WHO's shared TSV export (ICD-11, ICF, ICHI) |
| `who-fic-claml` | Parser for ClaML (ISO 13120) XML, used by ICD-10 |
| `who-fic-icd-api` | Async client for hosted (OAuth2 client id and secret from <https://icd.who.int/icdapi>) or local WHO ICD-API deployments; the only crate that uses the network |

The lockstep crates (`who-fic`, `-core`, `-icd`, `-icf`, `-ichi`) use 0.10.x.
`-linearization` uses 0.6.x, `-claml` 0.7.x, `-icd-api` 0.8.x, `-fake` 0.5.x and `-cli` 0.6.x.
MSRV 1.99, edition 2024.

```toml
[dependencies]
who-fic-icd = "0.10"       # or who-fic-icf / who-fic-ichi; or `who-fic = "0.10"` for all three
# optional features on the classification crates: serde, claml, linearization
# independent crates: who-fic-linearization = "0.6", who-fic-claml = "0.7", who-fic-icd-api = "0.8"
```

The `who-fic` command: `brew install who-fic-rust/tap/who-fic`
(macOS, Linux), Debian/Ubuntu APT repository `https://who-fic-rust.github.io/who-fic-rust/apt`
(`stable main`, `amd64`/`arm64`, GPG key `82BF111F447042D14B08AF68D2724C1A0E3153FD` at `who-fic.asc`;
the APT repository currently serves who-fic 0.5.0),
`winget install who-fic` (Windows; not in Microsoft's repository yet, so use the zip from
<https://github.com/who-fic-rust/who-fic-rust/releases> until it is),
`choco install who-fic` (Windows `x64`/`arm64`; not in Chocolatey's community repository yet, so use the `.nupkg` or zip from the releases page until it is),
Scoop (`scoop bucket add who-fic-rust https://github.com/who-fic-rust/who-fic-rust` then `scoop install who-fic-rust/who-fic`, Windows `x64`/`arm64`, SHA-256 verified),
the `cargo-dist` shell installer (`curl --proto '=https' --tlsv1.2 -LsSf https://github.com/who-fic-rust/who-fic-rust/releases/latest/download/who-fic-cli-installer.sh | sh`, SHA-256 verified),
PowerShell installer (`powershell -ExecutionPolicy Bypass -c "irm https://github.com/who-fic-rust/who-fic-rust/releases/latest/download/who-fic-cli-installer.ps1 | iex"`; this script does not verify checksums),
`cargo binstall who-fic-cli`, or `cargo install who-fic-cli`.

## Core idiom: parse, don't construct

Codes are built only through `FromStr` / `TryFrom<&str>`, so an existing code value is guaranteed syntactically valid.
Input is case-insensitive; output is canonical.

```rust
use std::str::FromStr;
use who_fic_icd::icd11::Icd11Code;
let code = Icd11Code::from_str("8b20")?;      // Ok
assert_eq!(code.as_str(), "8B20");
let err = Icd11Code::from_str("8I20");        // Err: 'I' never appears in ICD-11 (typed error, no panic)
```

Every code type has `FromStr`, `Display`, `TryFrom`, `AsRef<str>`, `as_str`, and total ordering. Syntax validity is not existence:
a well-formed code may not be assigned in a given edition. To check existence or get titles, load a WHO export you hold
(feature-gated `*Index` types such as `Icd10ClamlIndex` with `from_document_in_language` and `Icd11LinearizationIndex` with `from_rows_checked`, behind `claml` / `linearization`: `BTreeMap`-backed with `contains`/`title`/`get` and ascending iteration) or ask the API (`code_info_typed` / `code_info_cluster`).

## Live ICD-API

```rust,no_run
use who_fic_icd_api::IcdApiClient;
let client = IcdApiClient::builder("my-client-id", "my-client-secret").build();
let entity = client.entity("257068234").await?;
let info = client.code_info("2024-01", "mms", "1A00").await?;   // release, linearization, code

// Or for an unauthenticated local WHO ICD-API deployment:
let local = IcdApiClient::local("http://localhost:8080").build();
```

Hosted access needs your own credentials and respects WHO's terms and rate limits. Examples: `who-fic-icd-api/examples/lookup_code.rs`,
`search_and_traverse.rs`; `who-fic-linearization/examples/stream_and_filter.rs`. Run with
`cargo run --example <name> -p <crate> --all-features`.

## Where the docs are

`README.md`, `TUTORIAL.md` (guided tour of the library crates), `FAQ.md` ("does this validate a code exists?", async?, semver),
`specs/<crate>.md` (authoritative per-crate behavior), `specs/architecture.md`, per-crate READMEs, `CHANGELOG.md`,
<https://who-fic-rust.github.io/who-fic-rust/> (GitHub Pages docs site), and <https://docs.rs/who-fic>. Note: a per-crate README install snippet can lag the workspace version; trust `Cargo.toml`.

## Troubleshooting

- Parse error on a code you believe valid: check the right classification and edition (ICD-10 vs ICD-11 differ in alphabet and shape).
- No titles or descriptions: by design; load your own WHO file or use the API.
- ICD-API 401: wrong or expired OAuth credentials; keep them out of source control.
- Feature not found: `claml` / `linearization` / `serde` are opt-in features.
- `--no-default-features` builds only what you enable; enable at least one classification on the umbrella crate.
