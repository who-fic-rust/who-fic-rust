# Plan: WHO-FIC-Rust

Rust workspace implementing the World Health Organization (WHO) Family of
International Classifications (FIC) as strongly-typed, well-tested crates.

## Goal

Publishable Rust crates that let health-informatics developers parse,
validate, format, and navigate WHO-FIC classification codes:

- `who-fic` — umbrella crate with feature-gated re-exports.
- `who-fic-core` — shared classification and error types.
- `who-fic-fake` — seeded fake codes and invented titles.
- `who-fic-cli` — the `who-fic check` and `who-fic fake` commands.
- `who-fic-icd` — International Classification of Diseases (ICD-10 and ICD-11).
- `who-fic-icf` — International Classification of Functioning, Disability and
  Health (ICF).
- `who-fic-ichi` — International Classification of Health Interventions (ICHI).
- `who-fic-linearization` — parser for WHO's shared "Simplified
  Linearization Output" TSV format (feeds optional data-loading features in
  `who-fic-icd`'s `icd11` module, `who-fic-icf`, and `who-fic-ichi`).
- `who-fic-claml` — parser for ClaML (ISO 13120), the XML format WHO
  distributes ICD-10 in (feeds `who-fic-icd`'s `icd10` module).
- `who-fic-icd-api` — async client for the live WHO ICD-API (`id.who.int`):
  OAuth2 client-credentials auth, entity lookup, code resolution, search.
  The only crate making network calls. Hosted access uses credentials.
  Local deployments can run without OAuth2.

Further subcrates are created as needed using the parent crate's name as a
prefix. All ten crates have releases on crates.io. The Phase 21 and
December 27 crate releases are complete. Subsequent fixes are listed
under [Unreleased](CHANGELOG.md#unreleased). Version numbers live in
the root `Cargo.toml` for the lockstep group and each independent
crate's manifest. See [tasks.md](tasks.md) for publication status and
the checklist for each phase.

## Background

WHO-FIC is a suite of classifications for recording health information in a
standardized, internationally comparable way. The three reference
classifications are:

| Classification | Answers | Example code |
|---|---|---|
| ICD | What diseases/conditions? | `8B20` (ICD-11), `I63.9` (ICD-10) |
| ICF | What functioning/disability? | `b280.2` |
| ICHI | What health interventions? | `KAB.DB.AD` |

Each classification has its own code syntax, hierarchy, and semantics, which
is why each gets its own crate. What they share — the notion of a code that
can be parsed, validated, displayed, and situated in a hierarchy — lives in
`who-fic`.

## Design principles

1. **Type safety first.** Each classification defines its own code types
   (newtypes/structs, not bare `String`s). Invalid codes are unrepresentable
   after construction: "parse, don't validate."
2. **Structure without data.** WHO classification *content* (titles,
   definitions, the full entity catalogs) is copyrighted by WHO and licensed
   separately. The crates implement code **syntax, structure, and semantics**
   (formats, axes, qualifiers, chapter ranges) and provide loaders/APIs so
   users can bring their own licensed data. We do not vendor WHO content.
3. **Standard Rust conventions.** `FromStr`/`Display`/`TryFrom` for codes,
   `std::error::Error` for errors, `#[non_exhaustive]` where WHO may extend,
   optional `serde` on classification and parser crates.
4. **Minimal dependency footprint.** Core crates aim for zero required
   dependencies; `serde` is optional. Heavier concerns (HTTP clients for the
   WHO ICD-API, file-format loaders) go into future subcrates so the core
   stays lean.
5. **Umbrella with features.** `who-fic` re-exports each subcrate behind a
   same-named feature (`icd`, `icf`, `ichi`), all enabled by default, so users
   can depend on one crate and trim what they don't need.

## Architecture

Cargo workspace at the repository root:

```
who-fic-rust/                  (workspace root, virtual manifest)
├── Cargo.toml                 [workspace] members, shared package metadata
├── plan.md  tasks.md          this plan and its task breakdown
├── specs/                     detailed specifications (specs/index.md is the map)
├── who-fic/                   thin wrapper: feature-gated re-exports only
├── who-fic-core/              shared logic (Classification, FicError)
├── who-fic-icd/               ICD crate (modules: icd10, icd11)
├── who-fic-icf/               ICF crate (components b/s/d/e, qualifiers)
├── who-fic-ichi/              ICHI crate (Target–Action–Means axis codes)
├── who-fic-linearization/     WHO linearization TSV format parser
├── who-fic-claml/             ClaML XML format parser
├── who-fic-icd-api/           async client for the live WHO ICD-API
├── who-fic-fake/              fake data with invented titles
└── who-fic-cli/               the `who-fic` command
```

Dependency graph (arrows = "depends on"):

```
who-fic ──(always)───────▶ who-fic-core
        ──(one feature each)▶ every other crate
who-fic-core ──(features icd/icf/ichi)▶ who-fic-icd, who-fic-icf, who-fic-ichi

who-fic-icd  ──(feature claml)──────▶ who-fic-claml           (icd10 module)
             ──(feature linearization)▶ who-fic-linearization (icd11 module)
who-fic-icf  ──(feature linearization)▶ who-fic-linearization
who-fic-ichi ──(feature linearization)▶ who-fic-linearization

who-fic-icd-api ──(non-optional)────▶ who-fic-icd   (typed-code convenience)
who-fic-fake ──▶ who-fic-icd, who-fic-icf, who-fic-ichi
who-fic-cli  ──▶ who-fic-fake, who-fic-icd, who-fic-icf, who-fic-ichi
```

The classification crates stay independent of each other. Shared error
conversions live in `who-fic-core`, which the umbrella re-exports.
`who-fic-linearization` and `who-fic-claml` are themselves independent,
general-purpose format parsers with no WHO-FIC-specific knowledge; each
classification crate's optional feature adapts their generic output into
that classification's typed codes (see `specs/who-fic-icd.md`,
`specs/who-fic-icf.md`, `specs/who-fic-ichi.md`).

## Phases

### Phase 0 — Workspace scaffolding
Workspace `Cargo.toml`, the four crates with placeholder `lib.rs`, shared
`[workspace.package]` metadata, `.gitignore`, `cargo build` green.

### Phase 1 — Common core (`who-fic`)
`FicError` (shared parse-error type), `Classification` enum, code-behavior
conventions, feature wiring (`icd`/`icf`/`ichi`/`serde`), crate-level docs.

### Phase 2 — ICD (`who-fic-icd`)
ICD-10 and ICD-11 code types: parse/validate/format, chapter enums and
chapter-of-code lookup, ICD-11 stem-code vs. extension-code distinction,
groundwork for ICD-11 postcoordination clusters (`/`, `&`).

### Phase 3 — ICF (`who-fic-icf`)
Component enum (`b`/`s`/`d`/`e`), hierarchical code levels (chapter through
fourth level), qualifier parsing per component (including environmental
barrier `.n` vs. facilitator `+n`), generic qualifier scale.

### Phase 4 — ICHI (`who-fic-ichi`)
Axis types Target/Action/Means, full `XXX.AA.MM` intervention codes,
section classification, extension-code groundwork.

### Phase 5 — Integration & polish
`who-fic` re-export surface verified under every feature combination
(`cargo hack` or explicit matrix), `serde` round-trip tests everywhere,
property tests for parsers, rustdoc examples on all public items.

### Phase 6 — Release readiness
CI (fmt, clippy, test, feature matrix, MSRV check), CHANGELOG, crate
metadata (description, keywords, categories), README per crate,
`cargo publish --dry-run` for all four crates in dependency order.

### Phase 7 — Data loading (`who-fic-linearization`, `who-fic-claml`)
Two new general-purpose format-parser crates, verified against real WHO
exports researched from `icd.who.int/dev11/downloads` (ICD-11 MMS, ICF,
ICHI all share one TSV "Simplified Linearization Output" shape) and the
public ClaML DTD (ICD-10's XML export format). Then thin, optional,
feature-gated adapter modules in the existing three classification crates
that map the generic parsed rows/classes into that classification's typed
codes plus title lookup. Supersedes the original, less-informed
`who-fic-icf-data`/`who-fic-ichi-data` idea below — the discovery that
ICD-11/ICF/ICHI share one export format made two shared parser crates a
better fit than N per-classification data crates.

### Phase 8 — `who-fic-icd-api`
Async client for the live WHO ICD-API, verified against WHO's own OpenAPI
spec (`id.who.int/swagger/v2/swagger.json`): OAuth2 client-credentials auth
with token caching/refresh, Foundation and linearization entity lookup,
code resolution (including postcoordination axis breakdown via
`codeinfo`), search, ICD-10 category lookup. The one crate in the
workspace with network calls, user-supplied credentials, and a
non-dependency-free dependency set (`reqwest`, `tokio`) — all documented
exceptions to the workspace norms in specs/architecture.md.

### Phase 9 — Hardening
Discovered and fixed CI, which had been silently failing on every push
since the first commit (`who-fic/examples/readme.rs` broke under
`cargo test --workspace --no-default-features`, which nobody had actually
run against CI before this phase). Also fixed an example-target-name
collision warning across all six crates' identically-named
`examples/readme.rs`, closed a `#![warn(missing_docs)]` enforcement gap on
three of seven crates, added crates.io/docs.rs/CI/license badges to every
README, and rewrote the root README from a 7-line stub into a workspace
index.

### Phase 10 — Dependency auditing, repo hygiene, dogfooding example
`cargo audit` (0 vulnerabilities) and `cargo deny` (license allow-list
matched to what's actually in the dependency tree) wired into CI as
permanent jobs. `CONTRIBUTING.md`, `CODE_OF_CONDUCT.md`, GitHub issue/PR
templates. `who-fic-icd-api/examples/lookup_code.rs`, a runnable example
chaining offline code parsing (`who-fic-icd`) with a live lookup
(`who-fic-icd-api`).

### Phase 11 — Cross-crate harmonization, agent docs, tutorial
Audited the four data-loading `*Index` types (built independently by
separate agents across Phases 7–8) side by side and found real drift:
mixed `HashMap`/`BTreeMap`, inconsistent `iter()`/`IntoIterator` shapes.
Harmonized all four and documented the shared shape once in
`specs/architecture.md` instead of four times. Full `specs/*.md`
reconciliation pass (`architecture.md` had drifted significantly). Added
`AGENTS.md`/`CLAUDE.md`/`AGENTS/*.md` for AI coding agents working in this
repository, and `TUTORIAL.md`, a guided walkthrough of all seven crates
with every snippet verified to actually compile.

### Phase 12 — Version bump and republish
Phase 11's `Index` harmonization was a breaking change to the
already-published 0.2.0 (`iter()`'s item type changed on two crates).
Pre-1.0 semver: breaking change bumps minor. Bumped the lockstep group to
0.3.0 and the three independent crates to 0.1.1 (non-breaking additions
only), republished all seven.

### Phase 13 — Accuracy pass on plan/tasks/spec/agent docs
Swept the narrative docs for claims that had drifted from reality: two
genuinely broken install snippets still pinning `"0.2"`, stale version
claims, three files misattributing the Index harmonization to the wrong
phase, and one fabricated testing claim in `AGENTS/testing.md` (asserted,
checked, found false, removed). Validated the 0.3.0 bump decision with
`cargo-semver-checks` against the 0.2.0 baseline. Added the missing
`## Install` sections to the six individual crate READMEs.

### Phase 14 — More examples, FAQ, tutorial expansion
A second, distinct runnable example for each of the six non-umbrella
crates (postcoordination clusters, ICF hierarchy walking, ICHI axis
composition, linearization streaming, ClaML tree walking, live
search-and-traverse). `FAQ.md` answering the which-crate/licensing/
validation-depth questions the READMEs kept half-answering. Replaced
`TUTORIAL.md`'s hand-wavy "download it yourself" with verified, concrete
WHO download steps.

### Phase 15 — Patch republish for Phase 13/14 content
Packaged content (READMEs, examples) changed in every crate but no `src/`
file did — verified per crate before choosing the bump. Patch bump across
the board: lockstep group 0.3.0 → 0.3.1, independent crates 0.1.1 →
0.1.2, published in dependency order.

### Phase 16 — Comprehensive audit and doc reconciliation
Workspace-wide audit comparing every `specs/*.md` claim against the
implementation, and `plan.md`/`tasks.md` against the git history and
crates.io state. Fixed the doc drift it found (see tasks.md Phase 16) in
a docs-only pass — the workspace verified green throughout (fmt, clippy,
full test suite, CI). The handful of code-level findings (an example bug,
a serde feature-forwarding gap, a ClaML parser limitation) were deferred
to tasks.md's "Audit follow-ups" backlog rather than folded in, since
each wants its own verify-and-republish cycle.

### Phase 17 — Fix the three audit defects, republish
The example-URI bug in `who-fic-icd-api`, the serde feature-forwarding
gap (fixed with weak `?/serde` forwarding in the classification crates,
plus a regression test through the umbrella), and `who-fic-claml`'s
silently-dropped start/end-pair `SuperClass`/`SubClass` form. Each fix
makes behavior match what the docs already promised — patch bumps:
lockstep 0.3.1 → 0.3.2, `who-fic-claml`/`who-fic-icd-api` 0.1.2 → 0.1.3
(`who-fic-linearization` untouched at 0.1.2), validated with
`cargo-semver-checks` and republished in dependency order.

### Phase 18 — Maintenance and release

Updated dependencies and TLS configuration, added benchmarks and verified
the MSRV job. The parser crates were published after replacing classification
content with synthetic fixtures. All seven crates reached crates.io in the
0.5.1 / 0.4.0 / 0.3.0 release.

### Phase 19 — Local CI, dependency/PQC refresh, Schema.org FAQ, and 0.6.0 / 0.4.1 / 0.4.0

Added fast local CI (`bin/ci-local`, `bin/ci-changes`, `.githooks/pre-push`,
`spec/tests/optimizations/index.md`), upgraded `quick-xml` to `0.42.0`
(cascading pre-1.0 minor bumps to `who-fic-claml 0.4.0`, lockstep
`who-fic* 0.6.0`, and `who-fic-icd-api 0.4.0`; `who-fic-linearization 0.4.1`),
refreshed dependencies and `actions/checkout@v7`, brought `docs.rs` `doc_cfg`
metadata to both parser crates, strengthened `deny.toml` and installed-provider
post-quantum TLS assertions, and added Schema.org JSON-LD entity/FAQ markup
(validated by `bin/ci-local`) to `docs/index.html`.

### Phase 20 — Fake data and command line

Added `who-fic-fake` (seeded fake codes with invented titles, no WHO content)
and `who-fic-cli`, whose `who-fic` command uses `clap` and offers
`who-fic fake`. Fixed local CI checks that passed without checking anything,
and ClaML line-ending normalization. Published on 2026-12-23, with prebuilt
binaries for macOS, Linux and Windows. `who-fic check` followed in
`who-fic-cli` 0.3.0.

### Phase 21 — Audit follow-ups

Acts on the [2026-12-22 audit](docs/audits/2026-12-22.md), which found the code
parsers sound and the network client, import diagnostics and CI coverage
wanting. In order: make `who-fic-icd-api` time out, keep its secret on the
token host and recover from a rejected token; hold line coverage at 99% and
build the fuzz targets in CI; report what the imports drop; then change
`who-fic-claml` output in one minor release. Input limits and supply-chain
settings follow. Requirements: [spec/audit-follow-ups](spec/audit-follow-ups/index.md).
Tasks: [tasks.md](tasks.md), Phase 21. Published on
2026-12-23 as 0.7.0 / 0.5.0 / 0.2.0. The benchmark-driven
optimizations followed in 0.7.1 / 0.5.1.

### Phase 22 — API examples, regression review and distribution

The December 27 release separated hosted credentials from local deployments,
fixed release asset checks and tested serde forwarding in isolation. Debian
packages, signed APT metadata and cargo-dist installers followed. The
[December 26 audit](docs/audits/2026-12-26.md) also led to checks on compiler
selection, import syntax, HTTP request limits and TLS configuration.
[Phase 22 tasks](tasks.md#phase-22--api-examples-and-regression-review-2026-12-27)
track the remaining winget submission.

## Audit and FerroTERM follow-ups

The local deployment builder, language-selecting ICD-10 index,
canonical-string `Cluster`/`ClusterStem` `serde` support, uniform
`*Index` (`Default`/`PartialEq`/`Eq`) and ICF/API traits, and named MMS
cluster example are implemented. The audit and hardening work also covers
ICF qualifier scales, API response shapes and limits, ClaML modifiers and
document boundaries, ICHI sections, checked arithmetic, import
diagnostics, expanded Criterion benchmarks (`who-fic/benches/parse.rs`),
coverage (`make test-coverage`), and mutation testing (`.cargo/mutants.toml`).

Checked TSV indexes report missing, invalid and duplicate codes.
Pull requests check public API compatibility against the base commit.
The [nightly fuzz suite](fuzz/README.md) covers all six offline parsers
and the four `*Index` adapters.

The [compact ICD-10 inspection example](who-fic-icd/examples/inspect_compact.rs)
counts candidate spellings in a caller-supplied export. Confirmation from
a supported edition is still needed.
Offline cluster validation needs a release-matched source for axis rules.
[FerroTERM assessment](spec/lessons/ferrohealth/index.md) · [Backlog](tasks.md#ferroterm-follow-ups)

## Future subcrates (create when needed, not up front)

- `who-fic-icd-10` / `who-fic-icd-11` — split out only if the revisions grow
  enough (data loaders, per-revision tooling) to justify separate crates;
  until then they are modules `icd10`/`icd11` inside `who-fic-icd`.

## Risks and open questions

- **WHO licensing.** Redistribution of classification content requires WHO
  permission; mitigated by principle 2 (structure without data).
- **ICHI stability.** The parser targets ICHI Beta-3. Its code
  structure is stable but details may shift. Mark ICHI types
  `#[non_exhaustive]` where practical and document the beta status.
- **ICD-11 postcoordination** is the most complex syntax in the family
  (clusters combining stem and extension codes). Phase 2 delivers stem and
  extension codes plus cluster *parsing*; full semantic validation of
  clusters (which extensions are allowed on which stems) requires WHO data
  and is deferred to a data-aware subcrate.
- **Validation depth.** Syntactic validation (format) is decidable without
  WHO data; existence validation (is `1A95.3` an assigned code?) is not.
  The core crates do syntax; existence checks belong to data/API subcrates.

## Definition of done

- `cargo build`, `cargo test`, `cargo clippy -- -D warnings`, `cargo fmt
  --check`, and `cargo doc` all pass for every crate and feature combination.
- Every public type has rustdoc with at least one tested example.
- The specs in `specs/` match the implemented behavior.
- `tasks.md` fully checked off, excluding its explicitly-unscheduled
  "Backlog / future subcrates" section.

Post-release hardening (Rounds 1–5, shipped in 0.5.1 / 0.3.0) brought `*Index` traits (with
`contains`) and ICF qualifier parsers/`serde` into uniform spec alignment,
enforced checked allocation and finite-score checks in `who-fic-icd-api`,
added `docs.rs` `doc_cfg` metadata, `AsRef<str>`, `IcdApiClient::code_info_cluster`,
redacted client `Debug`, concurrent token-fetch tests, `ExtensionCode::chapter`,
`From<Icd11Code> for Cluster` / `IntoIterator for &Cluster`, complete runnable
rustdoc examples, per-feature umbrella serde tests (`--all-targets`), index/serde
benchmarks, structural parser fuzzing invariants, and tightened `deny.toml` /
CI `missing_docs` policies while leaving published `who-fic-linearization` and
`who-fic-claml` untouched. Round 5 added GitHub Pages (`docs/` + `pages.yml`),
cleared CI's Node.js 20 warning, and rounded out chapter/axis/error/index/ancestor ergonomics.
