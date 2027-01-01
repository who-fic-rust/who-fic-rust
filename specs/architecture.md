# Spec: Architecture and conventions

Workspace-wide decisions that every crate in this repository follows.

## Workspace

The repository root is a virtual Cargo workspace (no root package):

```toml
[workspace]
resolver = "3"
members = [
    "who-fic", "who-fic-core", "who-fic-icd", "who-fic-icf", "who-fic-ichi",
    "who-fic-linearization", "who-fic-claml", "who-fic-icd-api",
    "who-fic-fake", "who-fic-cli",
]
```

Shared metadata lives in `[workspace.package]` (version, edition, license,
repository, authors, rust-version) and each crate inherits it with
`field.workspace = true`. Intra-workspace dependencies are declared once
in `[workspace.dependencies]` (path + version, so published crates
resolve on crates.io) and referenced with `workspace = true`.

Two version tracks:

- **Lockstep**: `who-fic`, `who-fic-core`, `who-fic-icd`, `who-fic-icf`, `who-fic-ichi`
  version together — they shipped together in Phase 0-1, gained new
  features together in Phase 7, and took a breaking change together in
  Phase 11/12, so they bump together. The current value is
  `[workspace.package].version` in the root `Cargo.toml`; this file
  deliberately does not repeat the number (it went stale twice when it
  did).
- **Independent**: `who-fic-linearization`, `who-fic-claml`,
  `who-fic-icd-api` — added later (Phases 7-8), each versions on its own
  schedule since they have their own release cadence. The current values
  are in each crate's own `Cargo.toml` (mirrored in the root
  `[workspace.dependencies]` pins for the two that other workspace crates
  depend on).

`who-fic-fake` and `who-fic-cli` also version independently.

`who-fic` holds no logic: it re-exports `who-fic-core` and, behind
features, every other crate. Shared logic goes in `who-fic-core`.

- Edition: 2024
- License: `MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only OR OGL-UK-3.0 OR CC-BY-SA-4.0` (code only; see "Licensing" below)
- MSRV: 1.99, pinned via `rust-version` in `[workspace.package]` (N-2 of stable) —
  every crate inherits it, and CI's `msrv` job runs
  `cargo +1.99 check --workspace --all-targets --all-features --locked` (a
  compile check only — it does not run tests on 1.99).

New subcrates are added as workspace members named with their parent
crate's name as prefix — e.g. `who-fic-icd-api` (the WHO ICD-API client,
prefixed under `who-fic-icd` since it's that classification's live-data
companion). See `tasks.md`'s "Backlog" section for what's queued but not
yet started.

## Code-type conventions

Every classification code type in every crate (`Icd10Code`, `Icd11Code`,
`ExtensionCode`, `IcfCode`, `QualifiedIcfCode`, `IchiCode`, and the ICHI
axis types `Target`/`Action`/`Means`):

(`who-fic-icd`'s `Cluster`/`ClusterStem` are *not* code types in this
sense and are deliberately outside this convention: `Cluster` implements
`FromStr`/`TryFrom`/`Display`/`Hash` but has no `as_str()` and no
ordering, and `ClusterStem` is a read-only component of a parsed
`Cluster`, constructible only through `Cluster` parsing — see
`specs/who-fic-icd.md`.)

1. Is an owned, immutable value type wrapping validated content; construction
   only via parsing/`TryFrom` — no public constructor that skips validation.
2. Implements `FromStr` (the canonical parser), `TryFrom<&str>`,
   `Display` (the canonical formatter), `AsRef<str>`, `Debug`, `Clone`,
   `PartialEq`, `Eq`, `Hash`, `PartialOrd`, `Ord`.
3. Provides `as_str(&self) -> &str` returning the canonical string form
   (with `AsRef<str>` delegating to `as_str`; `Borrow<str>` is
   intentionally omitted so collection lookups cannot mix structural
   ordering or uncanonicalized inputs with canonical keys).
4. Round-trips: `T::from_str(s).unwrap().to_string()` equals the canonical
   form of `s`, and parsing the canonical form is identity.
5. Parsing is case-insensitive on input where the classification prints
   uppercase (ICD, ICHI) — canonical form is uppercase. ICF component letters
   are lowercase by convention and canonicalized to lowercase.
6. Whitespace is not trimmed by parsers; callers trim. (Keeps parsers exact
   and composable.)

**Validation depth:** parsers validate *syntax and structure* (allowed
characters, lengths, axis/qualifier structure, chapter ranges). They do not
validate *existence* (whether WHO has assigned the code) — that requires WHO
data and belongs to the data-loading features and `who-fic-icd-api` (see
"Licensing constraint" below).

## Data-loading index conventions

`who-fic-icd` (`icd10::claml`, `icd11::linearization`), `who-fic-icf`
(`linearization`), and `who-fic-ichi` (`linearization`) each expose an
optional-feature-gated `*Index` type (`Icd10ClamlIndex`,
`Icd11LinearizationIndex`, `IcfLinearizationIndex`,
`IchiLinearizationIndex`) that adapts parsed rows/classes from
`who-fic-linearization`/`who-fic-claml` into a lookup keyed by that
classification's typed code. All four follow one shared shape:

- Backed by a `BTreeMap` (not `HashMap`) — every code type already
  implements `Ord`, and a deterministic, sorted iteration order is more
  useful than an unspecified one for a "browse everything" use case, at
  no extra cost.
- The paired `*ClassEntry` type (`Icd10ClassEntry`, `Icd11ClassEntry`,
  `IcfClassEntry`, `IchiClassEntry`) always carries its own `code()`
  accessor, in addition to `title()` and a raw class-kind string (plus
  classification-specific extras, e.g. `Icd11ClassEntry`'s
  `is_residual()`/`chapter_no()`/`groupings()`). One naming divergence
  survived the Phase 11 harmonization: `Icd10ClassEntry` calls the
  accessor `kind()` (ClaML's attribute name), the other three call it
  `class_kind()` (the linearization column name). Renaming either way is
  a breaking change and has not been judged worth it.
- `Index::iter(&self) -> impl Iterator<Item = &ClassEntry>`,
  `impl<'a> IntoIterator for &'a Index` (same `Item`), and
  `impl IntoIterator for Index` (`Item = ClassEntry`, yielding owned entries
  via `BTreeMap::into_values`) all yield entries only, in ascending code
  order — not `(code, entry)` tuples, since the entry is already
  self-describing via `.code()`.
- `Index::contains(&self, code) -> bool`,
  `Index::title(&self, code) -> Option<&str>`,
  `Index::get(&self, code) -> Option<&ClassEntry>`,
  `Index::len(&self) -> usize`, `Index::is_empty(&self) -> bool`.
- All four `*Index` types implement `Clone`, `Debug`, `Default` (an empty
  index), `PartialEq`, and `Eq`.
- Construction (`from_document`/`from_rows`) is lenient about individual
  rows/classes that don't parse as that classification's code type (e.g.
  a ClaML chapter/block class, an ICHI proposed entry with a placeholder
  target) — those are silently skipped, not treated as a build failure.
  For the three linearization indexes, a malformed *source file* (the
  underlying reader erroring mid-stream) *is* a build failure, propagated
  through that crate's own `*Error` type via `From`.
  `Icd10ClamlIndex::from_document` is the asymmetric fourth: it takes an
  already-parsed `&ClamlDocument`, so file-level parse errors surface
  earlier, from `who-fic-claml` itself, and `Icd10ClamlError` neither
  wraps `ClamlError` nor is in practice ever returned (its own rustdoc
  says so; the `Result` signature matches the other three indexes).

All three TSV indexes also provide `from_rows_checked(rows, report)`.
The iterator type and result match `from_rows`. The second argument is
`impl FnMut(IndexIssue, &LinearizationRow)`. Each adapter re-exports
`who_fic_linearization::IndexIssue`. In input order the callback receives
`MissingCode` for skipped uncoded rows (including chapters and blocks),
`InvalidCode` for skipped malformed codes, and `DuplicateCode` with the
new row when a canonical key repeats. The last valid row wins in both
constructors. Reader failures abort both builds. Reports already delivered
describe the rows encountered before the failure. The ICD-11 index holds stem
codes only and reports a valid extension code as `ExtensionCode`.

`Icd10ClamlIndex::from_document_checked(doc, lang, report)` does the same for
ClaML, with `impl FnMut(Icd10ClamlIssue, &Class)`. It has its own issue type
because the `claml` feature does not depend on `who-fic-linearization`. A ClaML
class always has a code, so the variants are `InvalidCode`, which includes
chapters and blocks, and `DuplicateCode`.

This shape was harmonized across all four in Phase 11 — the four
were originally built independently and drifted (mixed `HashMap`/`BTreeMap`,
mixed tuple-vs-entry `iter()`, inconsistent `IntoIterator` presence) since
no single agent saw all four at once. If you add a fifth data-loading
index, match this shape.

## Errors

- `who-fic-core` defines `FicError`, the shared parse-error enum
  (see [who-fic-core.md](who-fic-core.md)); `who-fic` re-exports it.
- Subcrates each define their own error type (e.g. `Icd10ParseError`) so they
  stay independent of the umbrella crate; variants follow the same shape
  (empty input / invalid length / invalid character with position / invalid
  structure with reason).
- All error types implement `std::error::Error + Display + Debug + Clone +
  PartialEq` and are `#[non_exhaustive]`, with two exceptions:
  `who-fic-core`'s `ParseClassificationError` (a struct, shipped without
  `#[non_exhaustive]`; its one field is private, so the attribute would
  change nothing for downstream code anyway) and `who-fic-claml`'s
  `ClamlError` (no `PartialEq`, because it wraps `quick_xml::Error`,
  which has none).
- `who-fic-linearization`, `who-fic-claml`, and `who-fic-icd-api` are not
  WHO-FIC *code* crates, so their error types (`LinearizationError`,
  `ClamlError`, `IcdApiError`) don't need to match this shape
  variant-for-variant, but still follow the same spirit: `#[non_exhaustive]`,
  `std::error::Error + Display + Debug`. The three linearization-backed
  `*Index` error types wrap `LinearizationError` via `From`;
  `Icd10ClamlError` does not wrap `ClamlError` (see the construction
  asymmetry under "Data-loading index conventions" above).

## Features

Per subcrate:

- `serde` — adds `Serialize`/`Deserialize` to the crate's public data
  types. Codes serialize as their canonical string (via
  `Display`/`FromStr`), not as structs; enums (`Component`, `Qualifier`,
  `Section`, chapters, …) and `*ClassEntry` types use plain derives
  (variant/field names, not canonical strings).
  `who-fic-linearization`'s `LinearizationRow` and `who-fic-claml`'s
  document types are plain data structs — no single canonical string to
  round-trip through — so they derive directly too. `who-fic-icd`'s
  `Cluster`/`ClusterStem` serialize and deserialize as canonical strings
  too, leaving only error types (and `who-fic-core`'s `Classification`,
  re-exported by `who-fic`) without `serde` impls.
  `who-fic-icd-api` is the odd one out: it has no `[features]` table —
  `serde` is a required dependency there and its response types are
  `Deserialize`-only.
- `claml`/`linearization` — the data-loading features described above,
  each gated on the matching format-parser crate as an optional
  dependency.
- `std` is not a feature: crates target `std` for now. `no_std` (with
  `alloc`) is a possible later addition; avoid gratuitous `std`-only
  dependencies in core code to keep the door open.

Umbrella crate `who-fic`:

- `icd`, `icf`, `ichi` — each pulls in and re-exports the matching subcrate
  and enables `who-fic-core`'s matching conversion feature
  (`who-fic-core/icd`, etc.). All three are default features.
- `serde` — forwards to every enabled classification, parser, and fake
  subcrate (`who-fic-icd?/serde`, `who-fic-icf?/serde`,
  `who-fic-ichi?/serde`, `who-fic-claml?/serde`,
  `who-fic-linearization?/serde`, `who-fic-fake?/serde`). The
  classification crates' own `serde` features also weakly forward to their
  optional parser deps, so `serde` + `linearization`/`claml` composes
  either way (fixed in 0.3.2). `who-fic-core`'s `Classification` and
  `FicError` types have no serde impls.
- `claml`, `linearization` — pull in and re-export the matching parser
  crate and enable data loading on each enabled classification subcrate.
- `icd-api`, `fake`, `cli` — pull in and re-export `who-fic-icd-api`,
  `who-fic-fake`, and `who-fic-cli`'s library respectively.
- `full` — enables all of the above.

## Dependencies

- Core crates (`who-fic-core`, `who-fic-icd`, `who-fic-icf`,
  `who-fic-ichi`, `who-fic-linearization`): zero required dependencies
  (`who-fic` itself holds no logic and requires only `who-fic-core`).
  `serde` (with `derive`) optional on the classification and linearization
  crates.
- No `regex` dependency for code parsing — the grammars are small and fixed;
  hand-written matchers are faster to compile, dependency-free, and give
  better error positions. `who-fic-linearization`'s tab/quote-aware field
  scanner follows the same principle for its (also small, fixed) format.
- Dev-dependencies may include `proptest` for property tests,
  `serde_json` for serde round-trip tests, `criterion` (in `who-fic` only,
  for `benches/parse.rs`, run by `make test-benchmarks`), and (in `who-fic-icd-api`
  only) `wiremock` plus `tokio` with `rt-multi-thread`/`macros` for the
  mock-server tests.
- Heavier dependencies only in the two crates whose entire purpose requires
  them — documented here so they don't look like drift from the
  zero-dependency norm elsewhere:
  - `who-fic-claml` depends on `quick-xml`, because general XML parsing is
    not a good fit for a hand-written matcher the way the small
    fixed-grammar codes elsewhere in this workspace are.
  - `who-fic-icd-api` depends on `who-fic-icd` (non-optional, for the
    typed-code convenience methods), `reqwest` (`default-features =
    false`, features `json` + `rustls`; the `rustls` backend links no
    OpenSSL, and its certificate verifier `rustls-platform-verifier` uses
    the operating system's trust store), `rustls` (directly, only to
    enable the `aws_lc_rs` provider's `prefer-post-quantum` feature —
    see "Cryptography" below), `serde`/`serde_json`, and `tokio`
    (the `sync` feature only, for the token cache's `Mutex`; it does not
    bundle a runtime — callers supply their own; `rt-multi-thread`/`macros`
    are dev-dependency-only, for tests and examples), because it is the
    one crate in the workspace whose job is making real HTTP calls to
    WHO's live API. No other crate needs, or should reach for, these
    dependencies.
- Two tool crates take dependencies their jobs require:
  - `who-fic-fake` depends on the classification crates, whose code types it
    generates, and on `rand`, because the checked-arithmetic policy
    requires a vetted random generator (RCA-EXC-3, RCA-ENF-6).
  - `who-fic-cli` depends on the classification crates (for `who-fic
    check`) and `who-fic-fake`, `clap` for argument parsing, and
    `serde`/`serde_json` for JSON output.
- Dependency versions are checked to be current (`cargo update
  --dry-run`) and audited (`cargo audit`, `cargo deny check` against
  `deny.toml`) — see "CI" below.

## Cryptography

Follows [`spec/post-quantum-cryptography`](../spec/post-quantum-cryptography/index.md).
The workspace implements no cryptography of its own. Inventory (rule 11 —
`bin/check-crypto-inventory` fails if an unlisted cryptographic/TLS/PRNG
dependency enters the resolved graph or a pure crate, and `cargo deny check`
fails if a banned provider returns):

| Use | Where | Library | Algorithm | At risk |
|---|---|---|---|---|
| HTTPS to the token endpoint and hosted or local ICD-API | `who-fic-icd-api` (`IcdApiClientBuilder::build`) | `reqwest` 0.13 → `rustls` 0.23 with the `aws-lc-rs` provider | TLS 1.3 key exchange: hybrid `X25519MLKEM768` preferred, classical groups kept for old peers; TLS 1.2 allowed | Key exchange: mitigated by the hybrid |
| Server certificate verification | same | `rustls-platform-verifier` | Whatever the WHO server's certificate uses (RSA/ECDSA) | Later; owned by WHO |
| OAuth2 client secret and bearer token | same | sent inside the TLS connection; not hashed or stored on disk | — | Only via the TLS connection |

Rules this workspace enforces:

- **`ring`, `openssl`, `openssl-sys`, `native-tls`, `rustls-post-quantum`, `oqs`, `oqs-sys`, `ml-kem`, and `ml-dsa` are banned** in `deny.toml` (audited
  with `all-features = true`, and unknown registries/git sources denied):
  `ring` has no post-quantum group, and TLS across this workspace uses
  `rustls` with `aws-lc-rs` rather than OpenSSL or `native-tls`, and avoids
  obsolete or unaudited post-quantum crates.
- `who-fic-icd-api` enables `rustls`'s `aws_lc_rs` + `prefer-post-quantum`
  features and installs the `aws-lc-rs` provider in
  `IcdApiClientBuilder::build` (an existing process-wide provider wins).
  Tests assert the installed process-wide provider's first key-exchange
  group is `X25519MLKEM768` while retaining classical fallback groups
  (`X25519` and `secp256r1`), and complete an in-memory TLS 1.3 handshake
  against that provider verifying both client and server observe
  `NamedGroup::X25519MLKEM768` (`reqwest` 0.13 pools connections and does
  not expose per-response `negotiated_key_exchange_group()`).
- `bin/check-crypto-inventory` checks the feature-resolved workspace
  dependency tree (`cargo tree`) against the documented inventory
  allowlist (TLS/HTTPS & OS trust-store crates: `aws-lc-rs`, `aws-lc-sys`,
  `hyper-rustls`, `openssl-probe`, `rustls`, `rustls-native-certs`,
  `rustls-pki-types`, `rustls-platform-verifier`,
  `rustls-platform-verifier-android`, `rustls-webpki`, `schannel`,
  `security-framework`, `security-framework-sys`, `subtle`, `tokio-rustls`,
  `untrusted`, `webpki-root-certs`, `zeroize`; fake-data PRNG crates:
  `chacha20`, `cpufeatures`, `getrandom`, `rand`, `rand_core`) and verifies
  pure crates (`who-fic-core`, `who-fic-icd`, `who-fic-icf`, `who-fic-ichi`,
  `who-fic-linearization`, `who-fic-claml`) reach none of them.
- No group or curve list is pinned in code. A caller who supplies their own
  `reqwest::Client` via `IcdApiClientBuilder::http_client` owns its TLS
  configuration.
- No document here claims the crates are "quantum-safe". The negotiated
  group with WHO's live servers has not been measured from this workspace
  (no credentials); `openssl s_client -connect id.who.int:443 -tls1_3
  -groups X25519MLKEM768` checks the server side.
- The other crates do no networking and no cryptography (`who-fic` does only
  by re-exporting `who-fic-icd-api` under its `icd-api` feature).
  `who-fic-fake` uses a ChaCha generator for repeatable fake data, not for
  any security purpose.

## Testing

- Unit tests per module: accept-lists of known-good codes, reject-lists of
  known-bad codes (with the expected error variant).
- Property tests: parse→format→parse round trip; arbitrary strings never
  panic the parser.
- Doc tests: every public item is documented, which `missing_docs` enforces.
  The main types, parsers, constructors and client methods have rustdoc
  examples; plain accessors and constants may be described in prose alone,
  and nothing checks that an item has an example. Examples that exist are
  compiled. In `who-fic-icd-api`, the async network methods and top-level
  client example require a server, so they are marked `no_run`; the others
  run as doctests.
- `who-fic-icd-api`'s test suite runs entirely against a local `wiremock`
  mock server — no live WHO credentials or network access required.
- Umbrella crate and core: build under the feature power set (`cargo hack`,
  see "CI").
- `#![warn(missing_docs)]` is set in every crate's `lib.rs` (verified across
  all `who-fic*/src/lib.rs` by CI's `clippy` job); combined with clippy's
  `-D warnings` in CI, an undocumented public item fails the build.

## Checked arithmetic

All members inherit the [checked arithmetic policy](../spec/rust-checked-arithmetic/index.md)
through workspace lints. Clippy checks production paths and examples.
Unit tests can use assertions, indexing and unwraps (RCA-EXC-5).
The release profile checks overflow. The CLI repeats `overflow-checks = true`
in its own release profile for standalone `cargo install` builds. Cargo warns
that it ignores the member profile in workspace builds.
CI also scans library sources for
wrapping, saturating and overflowing operations (RCA-ENF-5).
The streaming example counts categories, residual categories and
chapter/block rows as exact `u64` counts, starting at zero. A failed
increment stops the example with the count named and no fallback.

## Parser fuzzing

The unpublished `fuzz/` workspace runs on nightly with `cargo-fuzz` and
`libfuzzer-sys`. It has its own lockfile and enables overflow checks in
release builds. The four code targets (`icd10`, `icd11`, `icf`, `ichi`) verify `FromStr`,
`TryFrom<&str>`, `AsRef<str>`, canonical round-trips, case-folding, and
per-classification structural invariants (`chapter`, singleton `Cluster` vs
`Icd11Code`, `IcfCode` parent/ancestor consistency, `IchiCode::from_parts`). The `claml` and `linearization` targets exercise whole inputs, synthetic
wrappers so that malformed inputs reach the element and row parsers, and
the typed classification `*Index` adapters (`Icd10ClamlIndex`,
`Icd11LinearizationIndex`, `IcfLinearizationIndex`,
`IchiLinearizationIndex`). For UTF-8 inputs without a literal `<`, the
`claml` target also checks that a label and a skipped element agree on
whether the same character data is valid. Keep generated corpora and artifacts local.
Reduce any panic to a synthetic regression test in the appropriate crate
(RCA-TEST-6).

## CI

GitHub Actions (`.github/workflows/ci.yml`) on push/PR, one job per
concern: `fmt` (`cargo fmt --all --check`, `bin/test-ci-local` and `bin/test-release-scripts` including `cargo-dist` checks for `dist-workspace.toml`), `clippy` (`cargo clippy
--workspace --all-targets --all-features -- -D warnings`), `test` (matrix
over `--all-features` / `--no-default-features` / default features),
`test-windows` (`cargo test -p who-fic-cli -p who-fic-fake --all-features
--locked` on Windows, where the `who-fic` command ships),
`feature-powerset` (the three cargo-hack commands and isolated serde checks below), `coverage`
(`bin/test-coverage --check`: at least 99% of lines, all features, without
doctests; unreachable lines count as uncovered rather than being excluded),
`fuzz` (`cargo check --manifest-path fuzz/Cargo.toml --locked` and
`bin/test-scheduled-fuzz`),
`doc` (`cargo doc --workspace --all-features --no-deps` with
`RUSTDOCFLAGS="-D warnings"`), `msrv` (`cargo +1.99 check --workspace
--all-targets --all-features --locked`), `audit`
(`cargo audit --deny warnings`), `deny` (`EmbarkStudios/cargo-deny-action`
against `deny.toml`). For fast local verification, use `bin/ci-local`
(`--smoke`, `--changed`, `--fast`, `--full`; see
[`spec/tests/optimizations/index.md`](../spec/tests/optimizations/index.md)).

```sh
cargo hack check -p who-fic --feature-powerset --exclude-features full --group-features icd-api,fake,cli --all-targets
cargo hack check -p who-fic --each-feature --all-targets
cargo hack check -p who-fic-core --feature-powerset --all-targets
bin/test-serde-forwarding
```

`.github/workflows/scheduled.yml` runs `audit` and `deny` every week, to find
advisories published since the last push, and each fuzz target for two minutes. Pass the nightly compiler's host
triple explicitly to cargo-fuzz so a prebuilt tool's target cannot select a
different standard library. `bin/test-scheduled-fuzz` checks that the matrix
covers every fuzz binary exactly once and runs the workflow command with
stand-ins for nightly Rust and Cargo to verify the host, target and limits.
`.github/workflows/release.yml` tests the tagged commit before it creates a
release or attaches binaries. Every workflow declares its permissions and pins
actions to commit hashes, with the version in a comment.

`.github/workflows/pages.yml` builds `docs/` together with
`cargo doc --workspace --all-features --no-deps` (under `docs/api/`),
assembles and verifies the signed APT repository under `/apt`
(`bin/assemble-apt-pages docs/apt _site/apt`), and
deploys the combined static documentation site to GitHub Pages on pushes to
`main`.

Pull requests also run `semver`. Compare all workspace crates with
all features enabled against the pull request's base commit using
`cargo semver-checks check-release --workspace --all-features --baseline-rev <base-sha>`.
A compatible result still needs manual review of behavior, serialization
and changes to public field types.

CI was not actually verified to pass on GitHub for the first several
commits of this repository's history — it silently failed on every push
until Phase 9 hardening caught and fixed the underlying bugs (an
unguarded example under `--no-default-features`, and output-filename
collisions across crates' identically-named examples). Lesson: `cargo
build -p <crate> --no-default-features` (lib only) is not the same check
as `cargo test --workspace --no-default-features` (also compiles
examples/tests) — verify the exact command CI runs, not an approximation
of it.

Standing rule from the collision fix: any crate whose `examples/` file
would produce a target name already used by another crate (every crate's
`readme.rs`) declares an explicit unique `[[example]] name =
"who-fic-<crate>-readme"` in its `Cargo.toml`. `who-fic-icd-api` needs no
alias — its example filenames are already unique.

## Licensing constraint (important)

WHO owns the copyright on classification *content* (code titles,
descriptions, inclusion/exclusion notes, the complete tabular lists).
This repository must not vendor or embed that content. What ships here:

- Code **syntax** rules (formats, alphabets, lengths, separators)
- **Structural** facts (components, axes, qualifier scales, chapter ranges
  and their leading characters)
- Small numbers of individual codes in tests and docs as factual examples
  (a code, or a WHO entity ID passed to the live API, is a fact; its title
  is content)

Tests, fixtures, examples, rustdoc and READMEs use **invented** titles,
labels, notes and entity IDs ("Example category", "Example block",
`900000003`) in the exact shape of WHO's formats. No row, rubric or
chapter title is copied from a WHO export or publication, including
chapter-title lists in enum docs (those carry numerals, code ranges and
leading characters only). Before publishing, grep the files that
`cargo package --list -p <crate>` lists for WHO titles.

Anything requiring the full classification data (titles, existence checks,
search) is out of scope for the core crates and is delegated to:

- The format-parser crates (`who-fic-linearization`, `who-fic-claml`) and
  each classification crate's optional data-loading feature (see
  `specs/who-fic-icd.md`, `specs/who-fic-icf.md`, `specs/who-fic-ichi.md`,
  and "Data-loading index conventions" above) — the *user* supplies a WHO
  export file they obtained themselves; these crates parse it, they do
  not fetch or embed it.
- `who-fic-icd-api` (see `specs/who-fic-icd-api.md`) — the user supplies
  hosted credentials or a local deployment URL. This crate wraps
  WHO's live REST API, it does not cache or bundle response content
  beyond a process-lifetime in-memory OAuth2 token.

## Related documents

For AI coding agents working in this repository: `AGENTS.md` is the
operational entry point — build/test
commands, the spec-driven-development workflow, and pointers into
`AGENTS/*.md` for deeper topics (release process, this file's conventions
restated more tersely). This file (`specs/architecture.md`) is the
authoritative *specification*; `AGENTS.md` is a *guide* to working in the
repository that references it.
