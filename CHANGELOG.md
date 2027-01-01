# Changelog

All notable changes to the WHO-FIC-Rust crates are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).
The five crates `who-fic`, `who-fic-core`, `who-fic-icd`, `who-fic-icf` and
`who-fic-ichi` version together. The other five crates version independently.

## [Unreleased]

### Added

- Windows Chocolatey (`choco`) packaging and publishing for `who-fic` (`x64` and `arm64`, SHA-256 verified via `Install-ChocolateyZipPackage`): generator `bin/choco-package`, offline source and `.nupkg` verifier `bin/verify-choco`, non-clobbering GitHub release + Chocolatey Community Repository publisher `bin/publish-choco`, automated `choco` pack/install/uninstall/publish job on `windows-latest` in `.github/workflows/release.yml`, and offline regression tests in `bin/test-release-scripts`.
- Windows Scoop packaging and publishing for `who-fic` (`64bit` and `arm64`, SHA-256 verified): in-repo Scoop bucket manifest `bucket/who-fic.json` (pointing at `0.6.0`), generator `bin/update-scoop`, offline verifier `bin/verify-scoop` (also run in `bin/ci-local`), non-clobbering GitHub release + optional external Scoop bucket publisher `bin/publish-scoop`, automated `scoop` job on `windows-latest` in `.github/workflows/release.yml`, `bucket/*` classification in `bin/ci-changes`, and offline regression tests in `bin/test-release-scripts` and `bin/test-ci-local`.

### Fixed

- `.githooks/pre-push` checks the pushed commit, not the working tree, when there are uncommitted or untracked files. (A51.)
- `bin/update-scoop` writes LF line endings on Windows too, and `bin/publish-scoop` accepts the CRLF manifest already attached to the 0.6.0 release. (A50.)
- Release workflow checkouts no longer keep the write token on disk. (A53.)
- `bin/ci-local --full` fails when a required tool is missing; `CI_ALLOW_MISSING_TOOLS=1` allows it. (A56.)
- The public site's crate versions are current, and the install pages say that the PowerShell installer does not verify checksums. `bin/check-doc-claims` checks both. (A49, A54.)
- The APT repository is signed for 0.6.0. While it is behind a release, install pages say which version it serves, and `bin/check-doc-claims` requires it. (A52.)
- Release binaries, from the next release on, carry signed build provenance, checked with `gh attestation verify`. (A14.)
- The architecture spec no longer says that every public item has a rustdoc example. (A45.)

## who-fic-cli [0.6.1] - 2027-01-01

### Fixed

- `who-fic` with no arguments prints the help and exits 0, instead of printing usage and exiting 2. winget's validation runs it that way.
- `who-fic --help` no longer shows a Rust code example from the library documentation.

## who-fic-icd-api [0.8.1] - 2027-01-01

### Fixed

- `IcdApiError::Http` no longer carries the request URL, so printing the error chain does not reveal search text. A caller that read the URL from the `reqwest::Error` source now gets none. (Audit A55.)

## who-fic* [0.10.0], who-fic-linearization [0.6.0], who-fic-claml [0.7.0], who-fic-icd-api [0.8.0], who-fic-fake [0.5.0], and who-fic-cli [0.6.0] - 2026-12-29

### Changed (breaking)

- Minimum supported Rust version (MSRV) raised from `1.98` to `1.99` (N-2 of stable `1.101.0`); `rust-toolchain.toml` pinned to `1.101.0`.

### Added

- The `inspect_compact` example in `who-fic-icd` counts possible compact ICD-10 subcategories and matching direct parent links in a caller-supplied ClaML file.
- Both ICD-API examples accept an optional MMS release after the code or query. The default remains `2024-01`. Search traversal skips references without numeric Foundation IDs.
- Debian and Ubuntu (`.deb`) packages for `who-fic` (`amd64` and `arm64`, statically linked with musl) and a locally GPG-signed APT repository (`82BF111F447042D14B08AF68D2724C1A0E3153FD`) published at `https://who-fic-rust.github.io/who-fic-rust/apt` (`stable main`).
- Reproducible APT tooling (`bin/build-deb`, `bin/build-apt-repo`, `bin/verify-apt-repo`, `bin/update-apt`, `bin/assemble-apt-pages`, `bin/test-deb`), release `.deb` + `.deb.sha256` attachment on Linux musl targets in `.github/workflows/release.yml`, and verified `/apt` assembly in `.github/workflows/pages.yml`.
- `cargo-dist` (`0.33.1`) configuration (`dist-workspace.toml`, `[profile.dist]`), deterministic generator and non-clobbering publisher (`bin/update-dist`, `bin/publish-dist`), shell installer (`who-fic-cli-installer.sh`, SHA-256 verified), PowerShell installer (`who-fic-cli-installer.ps1`), `sha256.sum`, and `dist-manifest.json` (enabling `cargo binstall who-fic-cli`), wired into `.github/workflows/release.yml` and tested in `.github/workflows/ci.yml`.

### Fixed

- `bin/verify-unix-archive`, `bin/verify-windows-archive`, and `bin/prepare-deb` reject unsafe archive paths (absolute paths, drives, `..` traversal) and symlinks or other unsupported member types. `bin/test-release-scripts` bounds its `gpg-agent` probe with a short timeout so sandboxed runs fall back to the test shim instead of hanging.
- `who-fic-icd-api` example configuration (`examples/common/mod.rs`) rejects WHATWG-repaired base URLs (`http:///...`, `http://@...`, backslashes, whitespace/control characters) and URLs exceeding 8,192 serialized bytes before building a client, matching `IcdApiClient`.
- Debian packaging and APT signing reject executables built for the wrong CPU. APT verification checks each package's ELF header when the pool is present.
- `who-fic-claml` checks XML declaration fields and rejects missing versions, malformed values, duplicate fields and incorrect ordering.
- `who-fic-claml` rejects forbidden XML 1.0 characters, malformed text references and literal `]]>` in character data, including in skipped elements.
- Linux and macOS release jobs, Debian package preparation and Homebrew generation reject archives with the wrong executable format or CPU. The cargo-dist publisher checks all six archived executables before contacting GitHub.
- Binary releases check the tag against Cargo's CLI package version. Windows jobs verify the ZIP architecture before upload and compare each new archive's executable with the tested build.
- Homebrew packaging rejects empty executables even when archive checksums match. Debian installation tests check the requested container architecture and the installed package and CLI versions.
- The winget and cargo-dist generators check each Windows executable's architecture against the requested target. Offline installer checks detect swapped archive checksums, incorrect platform choices and stale download URLs.
- Manual binary release runs can use current packaging tools with older tags. Linux jobs check both pairs before uploading and rebuild missing Debian packages from the published executable. Installer regeneration preserves the original build environment and Cargo version in an existing manifest.
- `bin/publish-dist` checks all existing release files before uploading missing ones. `bin/verify-dist` checks staged archives, manifests and installer references offline. Homebrew generation rejects checksums naming a different archive.
- Scheduled fuzzing uses nightly Rust's host target. CI checks the scheduled parser list, compiler target and run limits. MSRV checks fail if workspace discovery fails, and compiler-wrapper tests run independently of host test runners.
- `who-fic-claml` rejects declarations inside the root, repeated doctypes and invalid XML element and attribute names, including in skipped elements.
- `who-fic-icd-api` validates hosts and ports before authentication, redacts malformed endpoints, and includes serialized path prefixes and token URLs in its URL limit. Typed clusters are size-checked before formatting.
- `who-fic-cli` 0.6.0 restores integer overflow checks for `cargo install`. The release tests check the normalized manifest inside the standalone crate.
- Resolved the remaining 2026-12-26 audit P1 and P2 findings (`A35–A37`, `A39`, `A41`, `A42–A48`):
  - `bin/make-ci-minimum-supported-rust-version` now invokes `rustup run <toolchain>` and checks resolved `rustc -V`, `cargo -V`, and `RUSTC` (`A35`).
  - `.githooks/pre-push` now caches only clean working trees or isolated commit trees and checks pushed commits that differ from `HEAD` in a temporary detached worktree (`A36`).
  - `who-fic-claml` now validates attribute whitespace separation, rejects literal `<` in any attribute value, normalizes and checks every attribute across modeled and skipped tags, validates XML 1.0 processing instruction targets, and rejects mid-document XML declarations (`A37`).
  - `who-fic-icd-api` token mock tests now match `Content-Type: application/x-www-form-urlencoded` and exact decoded form fields including spaces and reserved characters (`A39`).
  - Added an in-memory TLS 1.3 handshake test verifying negotiated `X25519MLKEM768` on both client and server and added `bin/check-crypto-inventory` enforcing the documented cryptographic/TLS/PRNG inventory and pure-crate isolation (`A41`).
  - Enabled `serde_json/float_roundtrip` in `who-fic-icd-api` with a bit-exact regression test for `0.12345678901234561` (`A42`).
  - `who-fic-cli::run` now validates `kind` and `count` before reading stdin or writing any seed notice or output, returning `CliError::UnknownKind` or `CliError::InvalidCount` (`A43`).
  - Clarified `who-fic-icd-api` `search_and_traverse` docs to describe one-level `parent` traversal (`A44`).
  - Added `no_run` rustdoc examples to all ten `IcdApiClient` async methods, chapter invariant checks in the `icd10`/`icd11` fuzz targets, pre-loop outcome assertions in `who-fic/benches/parse.rs`, and explicit broken-quote generators in the linearization proptest (`A45`).
  - `bin/ci-local` now exports empty `CARGO_BUILD_RUSTC_WRAPPER` and `CARGO_BUILD_RUSTC_WORKSPACE_WRAPPER` in clean-room mode to bypass Cargo config `rustc-wrapper` defaults (`A46`).
  - `who-fic-icd-api` now rejects invalid `api_base_url` (`IcdApiError::InvalidBaseUrl`) and `token_url` (`IcdApiError::Auth`) containing credentials, query, or fragment components, redacts those components in `Debug` output (`A47`), and enforces exact pre-counted byte limits (`8,192` bytes for request URLs via `IcdApiError::RequestTooLarge`/`RequestAllocation`, `16,384` bytes for OAuth2 form bodies) using checked arithmetic and `try_reserve_exact` (`A48`).

## who-fic* [0.9.0], who-fic-claml [0.6.0], who-fic-icd-api [0.7.0], who-fic-fake [0.4.0], and who-fic-cli [0.5.0] - 2026-12-27

### Changed (breaking)

- `ClamlError::Xml` now exposes `quick_xml::Error` from quick-xml 0.43. Upgrade the classification crates together to 0.9 and use matching API, fake and CLI crates when sharing public types. `who-fic-linearization` remains at 0.5.2.
- Updated the workspace and fuzz lockfiles, including cc, proc-macro2, rustix, thiserror and the wasm-bindgen family.

- Raised declared minimum dependency versions to match `Cargo.lock`: `rand` `0.10.5` (`who-fic-fake`), `tokio` `1.55.0` (`who-fic-icd-api`), and `clap` `4.6.10` (`who-fic-cli`).

### Fixed

- Release reruns now verify archive/checksum pairs and stop on incomplete or conflicting uploads. Homebrew packaging checks that the command is executable before building or reusing a bottle.
- `who-fic-icd-api` now stops on the first HTTP client construction failure, preserving the documented timeout and redirect policies.
- CI now checks serde forwarding independently for each of the four classification adapters.
- The `who-fic-icd-api` examples now reject mixed hosted credentials and local deployment URLs before sending any request. Unset both credential variables when running an example locally.
- `who-fic-claml` now treats a self-closing `<Title/>` identically to `<Title></Title>` (`Some("")`) instead of leaving `title()` unset or stale.
- `bin/ci-changes` reads workspace metadata offline, and `bin/test-ci-local` isolates throwaway repositories from host Git configuration and verifies static closure parity across all ten crates.

## who-fic* [0.8.0], who-fic-linearization [0.5.2], who-fic-claml [0.5.1], who-fic-icd-api [0.6.0], who-fic-fake [0.3.0], and who-fic-cli [0.4.0] - 2026-12-25

### Changed (breaking)

- `who-fic::cli` now includes `check`. Pass stdin to `run` and handle future `Command` variants with a wildcard arm when migrating from `who-fic` 0.7.1.
- `who-fic-icd-api` and `who-fic-fake` now use 0.8 classification types in their public APIs. `who-fic-cli` exposes the updated `FakeError`.

### Added

- Homebrew tap [who-fic-rust/homebrew-tap](https://github.com/who-fic-rust/homebrew-tap): `brew install who-fic-rust/tap/who-fic` installs the command. The tap in this repository keeps working.

### Fixed

- ClaML rejects duplicate attributes even after all requested attributes have been read.
- The TSV reader bounds field storage by the layout and checks surplus fields for quoting errors.
- ICD-11 cluster errors count characters from the start of the complete input.
- The API client discards a token rejected on the retry before the next call.
- The CLI treats a broken pipe as success only on stdout. Library callers receive `CliError::Input` for stdin failures and `CliError::SeedNotice` for failed seed notices.
- The release scripts compare existing bottles with their platform binaries and reject malformed winget checksum files.
- Local documentation checks propagate JSON failures. The pre-push hook distinguishes different mirror ranges.

## who-fic-cli [0.3.0] - 2026-12-24

### Added

- `who-fic check` checks the syntax of codes, from arguments or stdin, and prints their canonical form as TSV or JSON.

### Fixed

- `Formula/who-fic.rb` has bottles, so Homebrew installs `who-fic` on a Mac whose Command Line Tools are out of date.

### Changed (breaking)

- `who-fic-cli` library: `run` takes stdin, and `Command` is `#[non_exhaustive]`.

## who-fic [0.7.1], who-fic-core [0.7.1], and who-fic-icd [0.7.1] - 2026-12-24

Released to keep the lockstep group on one version. They have no change of their own.

## who-fic-linearization [0.5.1], who-fic-icf [0.7.1], and who-fic-ichi [0.7.1] - 2026-12-23

Results and public APIs do not change.

### Changed

- `who-fic-linearization` reads an export with about half the instructions: a field is copied only when it is stored.
- `IcfCode::is_ancestor_of` and `is_descendant_of` no longer allocate, and parsing an `IchiCode` takes about a third fewer instructions.
- Refreshed the lockfiles: `libc` `0.2.192`, `smallvec` `1.16.7`, `tokio` `1.55.0`.

### Fixed

- The TSV and ICD-11 index benchmarks timed a rejected sample, because its header lacked four columns. Benchmarks now stop if a sample does not parse.

## who-fic* [0.7.0], who-fic-linearization [0.5.0], who-fic-claml [0.5.0], who-fic-icd-api [0.5.0], who-fic-fake [0.2.0], and who-fic-cli [0.2.0] - 2026-12-23

Public types from the two parsers appear in `who-fic-icd`, and its types appear in the rest, so the minor bump carries through. `who-fic-core`, `who-fic-fake` and `who-fic-cli` have no other change.

### Changed (breaking)

- `who-fic-claml` rejects a document whose root element is not `ClaML` with the new `ClamlError::UnexpectedRoot`, and input without a root with `UnexpectedEof`. Both used to give an empty document.
- `who-fic-claml` puts a space between adjacent text blocks in labels and titles, such as two `Para` elements. Their text used to run together.
- `who-fic-claml` reports a `SuperClass` or `SubClass` without a `code` as `MissingAttribute`, as it already did for `ModifiedBy`. They used to be skipped.

### Changed

- `who-fic-linearization` ends iteration after `UnterminatedQuotedField`. The lines after it are usually pieces of a broken field, and could be read as rows.
- `who-fic-linearization` accepts lines up to 1 MiB and reports a longer one with the new `LinearizationError::LineTooLong`, without buffering the rest.
- `who-fic-icd-api` requests time out: 10 seconds to connect and 60 seconds in total, unless you supply the HTTP client.
- `Icd11LinearizationIndex::from_rows_checked` reports a valid extension code as the new `IndexIssue::ExtensionCode` instead of `InvalidCode`.

### Added

- `Icd10ClamlIndex::from_document_checked` reports skipped and duplicate classes as `Icd10ClamlIssue`.
- `who-fic-icd-api`: `IcdApiClientBuilder::connect_timeout` and `timeout`; `IcdApiClient::linearization_residual_entity` with `Residual`; `CodeInfo::simplified_code` and `simplified_stem_code`; `SearchResultEntity::the_code`.
- CI: a coverage floor of 99% of lines, a build of `fuzz/`, and weekly advisory checks and fuzzing. Actions are pinned to commits, and the release workflow tests the tag first. The `who-fic` command is also tested on Windows.
- `Formula/who-fic.rb`: Homebrew formula installing prebuilt `who-fic` binaries (macOS and Linux, arm64 and x86_64); this repository is its own tap.
- Release workflow attaching those binaries to the GitHub release, and `bin/update-formula`.
- Prebuilt Windows binaries (x64 and arm64) of `who-fic`, and `bin/winget-manifests` to write their winget manifests. The release workflow no longer replaces archives that are already attached.
- Install directions for the `who-fic` command with Homebrew, winget and Cargo in the READMEs, `TUTORIAL.md`, the website, `llms.txt`, `llms.json` and the user skill.

### Fixed

- `who-fic-icd-api` no longer follows redirects on the token request, which could send the client secret to another address.
- `who-fic-icd-api` replaces a token that the API rejects and repeats the request once, instead of failing until the token expires.
- `who-fic-icd-api` rejects empty, `.` and `..` path arguments with the new `IcdApiError::InvalidPathSegment`. They used to reach a different endpoint.
- `who-fic-icd-api` reads a null `@value` as empty text instead of failing.
- `bin/ci-changes` sets `fuzz=true` when a crate that `fuzz/` builds changes.
- `bin/make-ci-minimum-supported-rust-version` no longer reports an installed toolchain as missing now and then.
- `bin/test-ci-local` passes when the user's commit signing key is locked.
- `bin/ci-local --changed` and `bin/ci-changes` now fail when the base ref does not resolve, instead of reporting no changes and passing. Renames scope both the old and the new path.
- The `changed` pre-push mode runs `--smoke` when the remote commit is unknown locally or several refs are pushed, instead of checking nothing or only the first ref.

## who-fic* [0.6.1], who-fic-core [0.6.1], who-fic-fake [0.1.0], and who-fic-cli [0.1.0] - 2026-12-23

### Changed

- `who-fic` is now a thin wrapper. `Classification`, `FicError` and `ParseClassificationError` moved to `who-fic-core` and are re-exported, so `who_fic::` paths are unchanged.

### Added

- `who-fic-core`: the logic shared across classifications.
- `who-fic` features `icd-api`, `fake`, `cli` and `full`; `claml` and `linearization` now also re-export the parser crates.
- `who-fic-fake` 0.1.0: seeded fake data — syntactically valid ICD-10, ICD-11, ICF and ICHI codes with invented titles.
- `who-fic-cli` 0.1.0: the `who-fic` command, built on `clap`, with `who-fic fake` (TSV or JSON).

## who-fic-claml [0.4.1] - 2026-12-22

### Fixed

- `who-fic-claml` reads `\r\n` and lone `\r` in titles and labels as `\n`, as XML 1.0 requires. Earlier versions kept the carriage returns.

## who-fic* [0.6.0], who-fic-linearization [0.4.1], who-fic-claml [0.4.0], and who-fic-icd-api [0.4.0] - 2026-12-20

### Added

- Local CI runner (`bin/ci-local` with `--smoke`, `--changed`, `--fast`, `--full`, `--list`, `--keep-going`, `CARGO_NEXTEST=0` fallback, and clean-room `kache`/wrapper sanitization unless `CI_KEEP_CACHE=1`), change classifier (`bin/ci-changes`), self-tests (`bin/test-ci-local`), 4-mirror `.githooks/pre-push` stamp deduplication with `bin/install-hooks`, `Makefile` targets (`smoke`, `test-changed`, `ci-fast`, `test-ci-local`, `install-hooks`), `[profile.smoke]` and explicit `retries = 0` in `.config/nextest.toml`, and specification in `spec/tests/optimizations/index.md`.
- Schema.org JSON-LD `SoftwareSourceCode` and `FAQPage` markup plus matching visible FAQ section, meta description, and canonical URL in `docs/index.html`, validated automatically by `bin/ci-local`'s doc check.
- `[package.metadata.docs.rs]` (`all-features = true`, `rustdoc-args = ["--cfg", "docsrs"]`) and `#![cfg_attr(docsrs, feature(doc_cfg))]` on `who-fic-linearization` and `who-fic-claml`, matching the other crates with optional features.
- Strengthened post-quantum TLS policy enforcement: `deny.toml` now also bans `native-tls`, `rustls-post-quantum`, `oqs`, `oqs-sys`, `ml-kem`, and `ml-dsa`, and `who-fic-icd-api` tests verify the installed process-wide `CryptoProvider` prefers `X25519MLKEM768` first while retaining classical `X25519` and `secp256r1` fallback groups.

### Changed (breaking)

- `who-fic-claml` bumped `quick-xml` from `0.41.0` to `0.42.0`. Because `quick_xml::Error` is exposed publicly via `ClamlError::Xml`, this is a pre-1.0 breaking bump (`who-fic-claml` `0.3.0` → `0.4.0`), cascading to the lockstep group (`who-fic`, `who-fic-icd`, `who-fic-icf`, `who-fic-ichi` `0.5.1` → `0.6.0`) and `who-fic-icd-api` (`0.3.0` → `0.4.0`).

### Changed

- Refreshed dependencies under the two-day minimum publish age: `serde` `1.0.230`, `serde_json` `1.0.157`, `rustls` `0.23.49` (with `aws-lc-rs` `1.20.0`), `tokio` `1.54.2`, plus lockfile refreshes in root and `fuzz/`.
- Upgraded `actions/checkout` from `@v5` to `@v7` in `.github/workflows/ci.yml` and `.github/workflows/pages.yml`.
- Updated `README.md` install snippets, `TUTORIAL.md`, `FAQ.md`, `specs/architecture.md`, `specs/who-fic-linearization.md` (fixed `tests/main/proptest.rs` path), `CONTRIBUTING.md`, `AGENTS/testing.md`, `AGENTS/release.md`, `llms.txt`, `llms.json`, `skills/*/SKILL.md`, and `.github/` templates to match the new versions and workflows.
- Added `/mutants.out` and `/mutants.out.old` to `.gitignore`.

## who-fic* [0.5.1] and who-fic-icd-api [0.3.0] - 2026-12-16

### Added

- ICD-11, ICF and ICHI indexes offer `from_rows_checked`. Its callback
  receives the row and an `IndexIssue` for missing, invalid or duplicate
  codes. Both constructors keep the last entry for each canonical code.
- `IcdApiClient::local(base_url)` builds a client for a local WHO deployment
  without OAuth2. The lookup example accepts multi-stem clusters.
- The ICD-10 index accepts a title language via `from_document_in_language`.
  The default remains English. Missing translations yield an empty title.
- `Section::HealthRelatedBehaviours` represents ICHI chapter 28.
- `Cluster` and `ClusterStem` implement canonical-string `Serialize` and
  `Deserialize` under `who-fic-icd`'s optional `serde` feature (matching
  `Display`).
- `Icd10ClamlIndex` and `Icd11LinearizationIndex` derive `Default`, and
  `IcfLinearizationIndex` and `IchiLinearizationIndex` derive `PartialEq` and
  `Eq`, giving all four `*Index` types a uniform `Clone + Debug + Default +
  PartialEq + Eq` trait set.
- `StructureNature` and `StructureLocation` (`who-fic-icf`) implement `FromStr`
  and `TryFrom<&str>`, matching `Qualifier` and `Component`.
- `Entity` and `CodeInfo` (`who-fic-icd-api`) derive `Eq`.
- `AsRef<str>` on every classification code type (`Icd10Code`, `Icd11Code`,
  `ExtensionCode`, `IcfCode`, `QualifiedIcfCode`, `IchiCode`, `Target`,
  `Action`, `Means`) and `AsRef<str>` + `TryFrom<&str>` on `Classification`.
- `IcdApiClient::code_info_cluster` for direct lookup of parsed
  postcoordination `Cluster` values, `#[must_use]` on
  `IcdApiClientBuilder`, and redacted `fmt::Debug` implementations on both
  `IcdApiClient` and `IcdApiClientBuilder` that omit `client_id`,
  `client_secret`, and any cached `access_token`.
- `[package.metadata.docs.rs]` and `doc_cfg` feature gating on `who-fic`,
  `who-fic-icd`, `who-fic-icf`, and `who-fic-ichi` so docs.rs builds all
  features with portability badges.
- Per-feature umbrella serde/forwarding integration tests verified with
  `cargo hack check -p who-fic --feature-powerset --all-targets`,
  expanded ICD-11 cluster / ICF qualified-code property tests, and
  structural invariants across the `fuzz/` code targets.
- `BodyStructureQualifiers`, `ActivitiesQualifiers`, `EnvironmentalQualifier`,
  and `QualifierPayload` (`who-fic-icf`) implement `Serialize`/`Deserialize`
  under the optional `serde` feature while rejecting non-front-filled
  qualifier gaps at deserialization time.
- Uniform `contains(&code)` membership check on all four data-loading `*Index`
  types (`Icd10ClamlIndex`, `Icd11LinearizationIndex`,
  `IcfLinearizationIndex`, `IchiLinearizationIndex`).
- `ExtensionCode::chapter()`, `From<Icd11Code> for Cluster`, and
  `IntoIterator for &Cluster` in `who-fic-icd`.
- `WHO_ICD_API_BASE_URL` local-deployment support in `lookup_code` and
  `search_and_traverse` examples (with residual MMS URI handling), complete
  runnable doctests across the five unpublished crates, CI enforcement of
  `#![warn(missing_docs)]` across all library crates, tightened `deny.toml`
  (`all-features = true`, `openssl`/`openssl-sys` bans, unknown registry/git
  denial), and index/serde benchmarks in `who-fic/benches/parse.rs`.
- `Icd10Chapter` and `Icd11Chapter` implement `as_str()`, `AsRef<str>`, and
  `Display`; `Cluster` implements owned `IntoIterator`.
- All four data-loading `*Index` types (`Icd10ClamlIndex`,
  `Icd11LinearizationIndex`, `IcfLinearizationIndex`,
  `IchiLinearizationIndex`) implement owned `IntoIterator`.
- `IcfCode::ancestors()` iterates strict ancestors from immediate parent to
  chapter.
- `Section` and `Axis` derive `PartialOrd` and `Ord`, `Axis` implements
  `as_str()` and `AsRef<str>`, and `IchiParseError::axis()` returns
  `Option<Axis>`.
- `IcdApiError::status()` returns `Option<u16>`.
- CI `audit` job uses `cargo audit --deny warnings` (clearing the Node.js 20
  deprecation warning), and `.github/workflows/pages.yml` builds the `docs/`
  landing page and workspace rustdoc for GitHub Pages.

### Fixed

- Replaced remaining ICF and ICHI adapter fixture titles in tests and
  rustdoc with synthetic labels.
- `who-fic-icd-api` uses amortized `Vec::try_reserve` when buffering chunked
  responses and enforces finite `SearchResultEntity::score` values during
  deserialization (`RCA-FLT-2`).
- `Cluster::from_str` rejects empty `&`-separated stem or extension segments
  with `Icd11ParseError::InvalidStructure` instead of `Empty`.

### Changed (breaking)

- `BodyStructureQualifiers::nature()` and `location()` now return
  `Option<StructureNature>` and `Option<StructureLocation>`. Match the
  new variants or call `as_digit()`. Extent still uses `Qualifier`.
  Qualified ICF codes keep their canonical string representation.
- `Icd10Entity` is now its own struct with optional `id` and `parent`.
  `SearchResults::words` contains `GuessWord` objects. Read `label` and
  `dont_change_result` from each suggestion. `SearchResultEntity::id` and
  `CodeInfo::id` are now optional. Nullable collections decode as empty.
- The API client stops buffering API responses above 8 MiB and token
  responses above 64 KiB. Formatted errors omit bodies. Inspect
  `Status.body` explicitly when required.
- Code parsers avoid unchecked offsets and reject overlong ICD input
  before allocating canonical strings.

### Changed (breaking, who-fic-icd 0.5.1)

- ICD-11 grammars now follow WHO's ICD-11 Reference Guide (1.2.4.1, 2.10.2):
  - `Icd11Code` requires a digit in the third position, so `1AA0` fails
    with `InvalidCharacter { position: 2 }`.
  - `ExtensionCode` uses its own flat grammar, `X letter digit` plus 1–3
    base-34 characters (4–6 characters, no `.`), so `XA9HN5` and WHO's
    cluster `2C25.Z&XK8G&XA9HN5` parse. Dotted extension strings such as
    `XA00.6` are now rejected.
  - `ExtensionCode::stem()` and `subdivision()` are deprecated: `stem()`
    returns the whole code and `subdivision()` returns `None`. Use
    `as_str()`.
  - Both types check the `X` prefix before the shape, so a wrong-prefix
    error is always `InvalidStructure`.

## who-fic-linearization [0.4.0] and who-fic-claml [0.3.0] - 2026-12-15

### Added

- ClaML exposes root modifiers, modifier-class links and class references.
- `IndexIssue` describes missing, invalid and duplicate codes for TSV adapters.

### Changed (breaking)

- ClaML rejects additional roots and malformed trailing content.
  Preferred label lookup searches all preferred rubrics in document order.
- The TSV reader returns `InvalidHeader` and stops on an unsupported
  column layout, including reordered headers.
- TSV I/O errors report the line being read. Line counts and XML nesting
  depth use checked increments.

## who-fic-linearization [0.3.2] and who-fic-claml [0.2.2] - 2026-12-10

- Removed WHO classification content from tests, fixtures, examples,
  rustdoc, READMEs and specs: titles, rubric labels, real export rows and
  their entity IDs are replaced with invented text in the same format, and
  the `Icd10Chapter`/`Icd11Chapter` docs no longer list WHO chapter titles.
  `who-fic-linearization` 0.3.2 and `who-fic-claml` 0.2.2 replace 0.3.1 and
  0.2.1, which shipped such content. No API changes.

## 2026-12-10 — partial release

Only `who-fic-linearization` 0.3.1 and `who-fic-claml` 0.2.1 were published
in the initial round. The classification crates and umbrella 0.5.1 and
API client 0.2.2 were staged. The earlier 0.5.0 and API 0.2.1 tags did
not reach crates.io.

### Changed

- `who-fic-icd-api`: TLS uses the `rustls` `aws-lc-rs` provider with
  `prefer-post-quantum`, so TLS 1.3 connections prefer the hybrid
  `X25519MLKEM768` key exchange (spec/post-quantum-cryptography). This
  reverses the 0.2.1 move to `ring`, which has no post-quantum group;
  `deny.toml` now bans `ring`. Building needs a C compiler (`aws-lc-sys`).
- Dependencies refreshed under a two-day minimum publish age: `serde`
  requirement 1.0.228 (1.0.229 was yanked), `serde_json` 1.0.157,
  `rustls` 0.23.48.
- License option `CC-BY-NC-SA-4.0` replaced by `CC-BY-SA-4.0` (Attribution-ShareAlike 4.0 International). The other six licenses are unchanged.

## who-fic* [0.5.0], who-fic-linearization [0.3.0], who-fic-icd-api [0.2.1] - 2026-11-24

Behaviour change (who-fic-linearization 0.3.0, spec LIN-1): an empty
linearization column now means absent, with documented defaults, instead of
an empty value. Because `who-fic-icd`, `who-fic-icf` and `who-fic-ichi`
re-export the linearization types, they move to 0.5.0 together with `who-fic`
(lockstep). `who-fic-icd-api` 0.2.1: installs the `ring` TLS provider for the
default client and computes token expiry with checked arithmetic and a
declared fallback. Lockfile: `url` 2.5.9 (RUSTSEC-2026-0592). `who-fic-claml`
is unchanged at 0.2.0.

## All crates [0.4.0 / 0.2.0] - 2026-11-17

Breaking (minimum supported Rust version raised): MSRV is now 1.98
(was 1.85). Dependencies refreshed (`cargo update`); fixed a clippy
`collapsible_if` in `who-fic-icd-api`. `who-fic`, `who-fic-icd`,
`who-fic-icf`, `who-fic-ichi` 0.4.0; `who-fic-linearization`,
`who-fic-claml`, `who-fic-icd-api` 0.2.0. No API changes.

## who-fic-icd-api [0.1.5] - 2026-11-16

Maintenance release: `tokio` requirement raised to 1.54.1 (`cargo update`), no API changes. The other crates are
unchanged and stay at their published versions.

## All crates [0.3.3 / 0.1.3 / 0.1.4] - 2026-10-16

Maintenance release: dependencies refreshed (`cargo update`), no API
changes. `who-fic`, `who-fic-icd`, `who-fic-icf`, `who-fic-ichi` 0.3.3;
`who-fic-linearization` 0.1.3; `who-fic-claml` and `who-fic-icd-api` 0.1.4.

## who-fic / who-fic-icd / who-fic-icf / who-fic-ichi / who-fic-claml / who-fic-icd-api [0.3.2 / 0.1.3] - 2026-08-06

Non-breaking fixes for the three defects found by the Phase 16
workspace audit (`who-fic-linearization` was not affected and stays at
0.1.2).

### Fixed

- `who-fic-icd`/`who-fic-icf`/`who-fic-ichi`: the `serde` feature now
  weakly forwards to the optional parser dependencies
  (`who-fic-linearization?/serde`, and `who-fic-claml?/serde` on
  `who-fic-icd`), so enabling `serde` together with
  `linearization`/`claml` — directly or through the `who-fic` umbrella —
  makes `LinearizationRow`/`ClamlDocument` serializable, as the
  umbrella's README already claimed. Regression-tested in
  `who-fic/tests/serde_forwarding.rs`.
- `who-fic-claml`: `SuperClass`/`SubClass` elements written as start/end
  tag pairs (`<SuperClass code="..."></SuperClass>`) are now parsed like
  the equivalent self-closing form instead of being silently dropped.
- `who-fic-icd-api`: `examples/search_and_traverse.rs` extracted the
  foundation ID for its second `entity()` call but passed the full URI to
  its first, which made that call 404 against the live API; both now
  extract the ID.
- `who-fic`: republished for the lockstep bump; its own change is the new
  regression-test file and two parser-crate dev-dependencies.

## who-fic / who-fic-icd / who-fic-icf / who-fic-ichi / who-fic-linearization / who-fic-claml / who-fic-icd-api [0.3.1 / 0.1.2] - 2026-08-04

Non-breaking: each of the six non-umbrella crates gained a second
runnable example (beyond the existing README mirror) and a fuller README
(install snippet where missing, examples pointer); `who-fic`'s own README
change was limited to fixing its install snippet's stale `"0.2"` pin. No
source/API changes in any crate.

### Added

- `who-fic-icd`: `examples/postcoordination_cluster.rs`
- `who-fic-icf`: `examples/hierarchy_walk.rs`
- `who-fic-ichi`: `examples/axis_composition.rs`
- `who-fic-linearization`: `examples/stream_and_filter.rs`
- `who-fic-claml`: `examples/walk_hierarchy.rs`
- `who-fic-icd-api`: `examples/search_and_traverse.rs`

## who-fic / who-fic-icd / who-fic-icf / who-fic-ichi [0.3.0] - 2026-08-04

### Changed

- **Breaking** (`who-fic-icf`, `who-fic-ichi`): `IcfLinearizationIndex`/
  `IchiLinearizationIndex`'s `iter()` and `impl IntoIterator for &Index`
  now yield `&ClassEntry` (which carries its own new `code()` accessor)
  instead of `(&Code, &ClassEntry)` tuples — harmonizing with
  `who-fic-icd`'s two data-loading indexes, which already had this shape.
  See `specs/architecture.md`'s "Data-loading index conventions".
- All four data-loading `*Index` types are now `BTreeMap`-backed (were a
  mix of `HashMap`/`BTreeMap`), giving deterministic ascending-code-order
  iteration everywhere. `who-fic-icd`'s two indexes additionally gained
  `impl IntoIterator for &Index` (previously only `who-fic-icf` had it).

## who-fic-linearization / who-fic-claml [0.1.1] - 2026-08-04

Non-breaking: fixes an example-target-name collision when built alongside
sibling crates in the workspace; no public API changes.

## who-fic-icd-api [0.1.1] - 2026-08-04

Non-breaking: adds `examples/lookup_code.rs`, a runnable example chaining
this crate with `who-fic-icd`; no public API changes.

## who-fic-icd-api [0.1.0] - 2026-08-04

Initial release: an async client for the live WHO ICD-API (`id.who.int`),
the one crate in this workspace that makes network calls and requires
user-supplied credentials. Endpoints and the OAuth2 flow verified directly
against WHO's own OpenAPI spec.

### Added

- `IcdApiClient` / `IcdApiClientBuilder`: OAuth2 client-credentials
  authentication with automatic token caching and refresh; configurable
  token/API base URLs for testing against a local mock server.
- `entity` / `entity_search` (ICD-11 Foundation), `linearization_entity` /
  `search` (a specific linearization such as MMS), `code_info` /
  `code_info_typed` (resolve a code to its entity and postcoordination
  axis breakdown), `icd10_category` / `icd10_category_typed`.
- `Entity`, `CodeInfo`, `SearchResults`, `Icd10Entity` response types with
  permissive deserialization.
- `IcdApiError` (`#[non_exhaustive]`).

## who-fic / who-fic-icd / who-fic-icf / who-fic-ichi [0.2.0] - 2026-08-03

### Added

- `who-fic-icd`: optional `claml` feature (`icd10::claml` module,
  `Icd10ClamlIndex`) and optional `linearization` feature
  (`icd11::linearization` module, `Icd11LinearizationIndex`) — build a
  code → title lookup from a user-supplied WHO export, via the new
  `who-fic-claml` / `who-fic-linearization` crates.
- `who-fic-icf`, `who-fic-ichi`: optional `linearization` feature
  (`linearization` module, `IcfLinearizationIndex` /
  `IchiLinearizationIndex`), same principle.
- `who-fic`: `claml` and `linearization` features forwarding to the above.

## who-fic-linearization / who-fic-claml [0.1.0] - 2026-08-03

Initial release of two new general-purpose format-parser crates, split out
because ICD-11 (MMS), ICF, and ICHI all export from WHO's platform in one
shared tab-separated "Simplified Linearization Output" shape, while ICD-10
uses the separate ClaML XML format.

### Added

- `who-fic-linearization`: `LinearizationRow` / `LinearizationReader` for
  WHO's Simplified Linearization Output TSV format.
- `who-fic-claml`: `ClamlDocument` / `Class` / `Rubric` / `Label` /
  `ModifierClass` / `Modifier` for ClaML (ISO 13120) XML.
- Optional `serde` feature on both.

## who-fic / who-fic-icd / who-fic-icf / who-fic-ichi [0.1.0] - 2026-08-03

Initial release.

### Added

- `who-fic-icd`: `Icd10Code` and `Icd11Code` types with parsing,
  validation, formatting, chapter lookup, and ICD-11 extension codes and
  postcoordination cluster syntax.
- `who-fic-icf`: `Component`, `IcfCode` (with hierarchy level and parent
  navigation), `Qualifier`, and component-aware `QualifiedIcfCode`
  (including the ICF environmental barrier/facilitator distinction).
- `who-fic-ichi`: `Target`/`Action`/`Means` axis types, composed
  `IchiCode`, and `Section` classification.
- `who-fic`: umbrella crate re-exporting each classification behind a
  same-named feature (`icd`, `icf`, `ichi`, all default), plus the shared
  `Classification` enum and `FicError` type.
- Optional `serde` feature on every crate (codes serialize as their
  canonical string).
