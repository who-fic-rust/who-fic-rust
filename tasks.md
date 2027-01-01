# Tasks: WHO-FIC-Rust

Task breakdown for [plan.md](plan.md). Specs live in [specs/](specs/index.md).

## Phase 0 — Workspace scaffolding

- [x] Root `Cargo.toml` virtual workspace with `members` and shared
      `[workspace.package]` metadata (version, edition, license, repository)
- [x] `.gitignore` (`/target`, `Cargo.lock` kept for now — workspace of libs,
      revisit before publish)
- [x] Crate `who-fic` with placeholder `src/lib.rs` and features
      `icd` / `icf` / `ichi` (all default)
- [x] Crate `who-fic-icd` with placeholder `src/lib.rs`
- [x] Crate `who-fic-icf` with placeholder `src/lib.rs`
- [x] Crate `who-fic-ichi` with placeholder `src/lib.rs`
- [x] `cargo build` and `cargo test` green across the workspace
- [x] Fix copy-paste error in `who-fic-icf/spec/index.md` (named the wrong
      crate and URL)

## Phase 1 — Common core (`who-fic`)

- [x] `FicError` parse-error type (`std::error::Error + Display`), covering
      empty input, bad length, bad character, bad structure
- [x] `Classification` enum (`Icd10`, `Icd11`, `Icf`, `Ichi`),
      `#[non_exhaustive]`
- [x] Document the code-type conventions every subcrate follows
      (`FromStr`, `Display`, `TryFrom<&str>`, `as_str`, ordering, hashing) —
      see [specs/architecture.md](specs/architecture.md)
- [x] `serde` feature that forwards to each enabled subcrate's `serde` feature
- [x] Crate-level rustdoc with a worked example per classification
- [x] Unit tests: feature-gated re-exports resolve (`who_fic::icd::...`, etc.)
- [x] `From<SubcrateError> for FicError` conversions (all four), with tests

## Phase 2 — ICD (`who-fic-icd`)

See [specs/who-fic-icd.md](specs/who-fic-icd.md).

- [x] Module `icd10`: `Icd10Code` — parse/validate `A00`–`Z99` categories with
      optional subdivision (`I63.9`), `category()` / `subdivision()` accessors
- [x] Module `icd10`: `Icd10Chapter` enum (I–XXII) and code→chapter mapping
      (`chapter()` returns `Option<Icd10Chapter>` — WHO reserves some
      numeric sub-ranges within assigned letters)
- [x] Module `icd11`: `Icd11Code` — 4-character stem codes with optional
      subdivisions (`8B20`, `CA40.0`), excluded letters `I`/`O` enforced
- [x] Module `icd11`: extension codes (`X…` prefix) as a distinct type
      (`ExtensionCode`)
- [x] Module `icd11`: `Icd11Chapter` enum (01–26, V, X) and code→chapter
      mapping from the leading character (`Option<Icd11Chapter>`, same
      reasoning as ICD-10)
- [x] Module `icd11`: residual-category detection (`.Y` other-specified,
      `.Z` unspecified)
- [x] Module `icd11`: postcoordination `Cluster`/`ClusterStem` parsing (`/`
      for multiple stems, `&` for stem+extension) — syntax only
- [x] `serde` feature: transparent string serialization, round-trip tests
- [x] Property tests: parse-format round trip; rejection of malformed input
- [x] Rustdoc examples on all public items

## Phase 3 — ICF (`who-fic-icf`)

See [specs/who-fic-icf.md](specs/who-fic-icf.md).

- [x] `Component` enum: BodyFunctions (`b`), BodyStructures (`s`),
      ActivitiesAndParticipation (`d`), EnvironmentalFactors (`e`)
- [x] `IcfCode` — component letter + 1–5 digits; `level()` accessor
      (Chapter / Second / Third / Fourth) and `parent()` navigation
- [x] `Qualifier` — generic scale 0–4, 8 (not specified), 9 (not applicable)
- [x] `QualifiedIcfCode` with component-tagged `QualifierPayload`: component-
      specific qualifier counts and meanings (b: 1; s: up to 3; d: up to 4,
      performance + capacity standard; e: barrier `.n` or facilitator `+n`
      via `EnvironmentalQualifier`)
- [x] `serde` feature + round-trip tests
- [x] Property tests and rustdoc examples

## Phase 4 — ICHI (`who-fic-ichi`)

See [specs/who-fic-ichi.md](specs/who-fic-ichi.md).

- [x] Axis types: `Target` (3 chars), `Action` (2 chars), `Means` (2 chars)
- [x] `IchiCode` — `TTT.AA.MM` parse/format, accessors per axis
- [x] `Section` enum (body systems & functions / activities & participation /
      environment); `section()` returns `Option<Section>` and currently
      always yields `None` — no verifiable Beta-3 leading-character table
      was found (see spec)
- [x] Extension-code groundwork (documentation-only `extension` module)
- [x] `serde` feature + round-trip tests
- [x] Property tests and rustdoc examples
- [x] Document ICHI beta status in crate docs

## Phase 5 — Integration & polish

- [x] Feature-combination build matrix (`cargo hack --feature-powerset`)
      for `who-fic` — the full powerset of its then-four features
      (`icd`/`icf`/`ichi`/`serde`) passed; the powerset has since grown
      with `claml`/`linearization` (64 combinations today) and CI runs it
      on every push
- [x] `serde` round-trip integration tests through the umbrella crate
- [x] Doc tests pass for every crate; intra-doc links resolve
- [x] Verify specs/*.md match implemented behavior; update where they diverge
      (ICD `Option<Chapter>`, `ExtensionCode`/`Cluster`/`ClusterStem` shape,
      `QualifiedIcfCode` representation, ICHI `Section` fallback, ICHI error
      `axis` field)

## Phase 6 — Release readiness

- [x] CI workflow: fmt, clippy `-D warnings`, test, doc, feature matrix, MSRV
- [x] Decide and pin MSRV (`rust-version` in `[workspace.package]`) — 1.99 today
      (N-2 policy)
- [x] Per-crate README + crates.io metadata (description, keywords,
      categories, docs.rs config)
- [x] CHANGELOG.md
- [x] `cargo publish --dry-run` in dependency order (subcrates, then umbrella)

## Published (0.1.0)

- [x] `who-fic-icd` 0.1.0 — https://crates.io/crates/who-fic-icd
- [x] `who-fic-icf` 0.1.0 — https://crates.io/crates/who-fic-icf
- [x] `who-fic-ichi` 0.1.0 — https://crates.io/crates/who-fic-ichi
- [x] `who-fic` 0.1.0 — https://crates.io/crates/who-fic

## Phase 7 — Data loading (`who-fic-linearization`, `who-fic-claml`)

See [specs/who-fic-linearization.md](specs/who-fic-linearization.md) and
[specs/who-fic-claml.md](specs/who-fic-claml.md). Formats verified against
real WHO downloads on 2026-08-03 (see those specs' "verified" notes).

### `who-fic-linearization` (new crate)

- [x] `LinearizationRow` type with typed accessors for all 13 common
      columns plus the 5 MMS-only `Grouping` columns
- [x] `LinearizationReader<R: Read>` — streaming row iterator, BOM
      stripped, tolerant of short trailing-column lines and mixed
      quoted/bare fields
- [x] `LinearizationError` — `std::error::Error`, reports 1-based line
      number of malformed rows
- [x] `serde` feature
- [x] Tests against hand-written fixtures (not vendored WHO exports) per
      spec's test list

### `who-fic-claml` (new crate)

- [x] `ClamlDocument`/`Class`/`Rubric`/`Label`/`ModifierClass`/`Modifier`
      types per spec
- [x] Parser built on `quick-xml` (the one documented dependency exception
      in the workspace — see specs/architecture.md)
- [x] `Class::preferred_label(lang)` convenience accessor
- [x] `ClamlError` wrapping XML parse errors plus structural problems
      (e.g. `Class` missing `code`)
- [x] `serde` feature
- [x] Tests against a hand-written fixture (not a vendored WHO ICD-10
      export) per spec's test list

### Classification-crate adapters

- [x] `who-fic-icd`: `icd10::claml` module (feature `claml`, dep on
      `who-fic-claml`) — `Icd10ClamlIndex`
- [x] `who-fic-icd`: `icd11::linearization` module (feature
      `linearization`, dep on `who-fic-linearization`) —
      `Icd11LinearizationIndex`
- [x] `who-fic-icf`: `linearization` module (feature `linearization`) —
      `IcfLinearizationIndex`
- [x] `who-fic-ichi`: `linearization` module (feature `linearization`) —
      `IchiLinearizationIndex`
- [x] Each adapter: tests using small hand-written `LinearizationRow`/
      `ClamlDocument` fixtures built from real column/element shapes,
      mapped through to the classification's typed code

### Integration & release

- [x] Add both new crates to the workspace, `cargo build`/`test`/`clippy`/
      `fmt` clean across the whole workspace
- [x] Bump `who-fic-icd`, `who-fic-icf`, `who-fic-ichi`, `who-fic` to 0.2.0
      (new public API, backward compatible — semver minor)
- [x] Update CHANGELOG.md
- [x] `cargo publish --dry-run` for `who-fic-linearization` and
      `who-fic-claml`, then the four 0.2.0 bumps, in dependency order
- [x] Publish all six crates; push to git remotes

## Published (0.2.0 / 0.1.0)

- [x] `who-fic-linearization` 0.1.0 — https://crates.io/crates/who-fic-linearization
- [x] `who-fic-claml` 0.1.0 — https://crates.io/crates/who-fic-claml
- [x] `who-fic-icd` 0.2.0 — https://crates.io/crates/who-fic-icd
- [x] `who-fic-icf` 0.2.0 — https://crates.io/crates/who-fic-icf
- [x] `who-fic-ichi` 0.2.0 — https://crates.io/crates/who-fic-ichi
- [x] `who-fic` 0.2.0 — https://crates.io/crates/who-fic
- [x] `who-fic-icd-api` 0.1.0 — https://crates.io/crates/who-fic-icd-api
      (produced by Phase 8, below — listed here so all
      published-versions blocks stay complete)

## Phase 8 — `who-fic-icd-api`

See [specs/who-fic-icd-api.md](specs/who-fic-icd-api.md). Endpoints and
auth flow verified against WHO's own OpenAPI spec
(`https://id.who.int/swagger/v2/swagger.json`) on 2026-08-04.

- [x] `IcdApiClient`/`IcdApiClientBuilder` with configurable token/API base
      URLs (testability hook)
- [x] OAuth2 client-credentials token fetch + in-memory cache + refresh
- [x] `entity`, `entity_search`, `linearization_entity`, `code_info`,
      `search`, `icd10_category` methods
- [x] `Entity`/`CodeInfo`/`SearchResults`/`Icd10Entity` response types,
      permissive deserialization
- [x] `IcdApiError` (`#[non_exhaustive]`): `Auth`/`Http`/`Status`/`Decode`
- [x] Typed-code convenience for `Icd10Code`/`Icd11Code`
      (`code_info_typed`/`icd10_category_typed`)
- [x] Tests against a local `wiremock` server (no live WHO credentials
      available to this workspace)
- [x] README + rustdoc examples
- [x] `cargo publish --dry-run`, then publish; push to git remotes

## Phase 9 — Hardening (2026-08-04)

CI had never actually been verified to pass on GitHub since the first
commit — this phase found and fixed that, plus a few other rough edges.

- [x] **Fixed CI, which had been failing on every push since day one**:
      `who-fic/examples/readme.rs` referenced `who_fic::icd`/`icf`/`ichi`
      unconditionally, breaking `cargo test --workspace
      --no-default-features` (feature-gated the example body)
- [x] Fixed output-filename collisions across all six crates' identically
      named `examples/readme.rs` (Cargo warning, "may become a hard error
      in the future") by giving each an explicit unique `[[example]]` name
- [x] Bumped `actions/checkout@v4` → `v5` in CI, clearing Node.js 20
      deprecation warnings on every run
- [x] Added crates.io/docs.rs/CI/license badges to all seven crate
      READMEs; rewrote the previously-7-line root README into a proper
      workspace index
- [x] Closed a `#![warn(missing_docs)]` enforcement gap: `who-fic-icd`,
      `who-fic-ichi`, and `who-fic-linearization` lacked it (the other
      four crates had it); no items were actually undocumented, but future
      ones would have silently passed CI
- [x] Audited every `.unwrap()`/`.expect()`/`panic!()` in non-doctest
      library code workspace-wide: all are provably-safe internal
      invariants (e.g. guarded by a preceding `is_empty()`/`find()`
      check); none are latent panics on untrusted input
- [x] Checked for `TODO`/`FIXME`, `#[ignore]`d tests, and clippy
      `#[allow(...)]` suppressions: none found beyond one well-justified,
      already-commented exception
- [x] Confirmed the source files with no inline `#[test]` module (12 of
      them, recounted in the Phase 16 audit — this entry originally said
      7) are covered by rustdoc doctests instead (a deliberate,
      already-passing strategy), except
      `who-fic-ichi/src/extension.rs`, which is a documentation-only
      stub by design

## Phase 10 — Dependency auditing, repo hygiene, dogfooding example (2026-08-04)

- [x] `cargo audit`: 0 vulnerabilities across 213 dependencies
- [x] `cargo deny` (`deny.toml` added): populated the license allow-list
      (MIT, Apache-2.0, ISC, BSD-3-Clause, Unicode-3.0, CC0-1.0, MIT-0,
      Unlicense, CDLA-Permissive-2.0 — everything actually in the tree,
      nothing extra); advisories/bans/licenses/sources all pass clean
- [x] Wired both into CI as new `audit`/`deny` jobs so this runs on every
      push/PR, not just once locally
- [x] `CONTRIBUTING.md`, `CODE_OF_CONDUCT.md` (Contributor Covenant 2.1),
      GitHub issue templates (bug report, feature request), PR template
- [x] Dogfooding example: `who-fic-icd-api/examples/lookup_code.rs` chains
      `who-fic-icd` (offline parse + chapter lookup) with
      `who-fic-icd-api` (live WHO lookup) — the two crates' intended
      division of labor in one runnable example

## Phase 11 — Cross-crate harmonization, agent docs, tutorial (2026-08-04)

- [x] Audited all four data-loading `*Index` types side by side (they'd
      been built independently by different agents) and harmonized:
      `BTreeMap`-backed (was 3× `HashMap` + 1× `BTreeMap`), `ClassEntry`
      always carries `code()` (was missing on 2 of 4), `iter()`/
      `IntoIterator` yield entries in ascending code order everywhere
      (was inconsistent tuple-vs-entry, and `IntoIterator` missing on 3
      of 4) — documented once as a shared convention in
      `specs/architecture.md` instead of four times
- [x] Full `specs/*.md` reconciliation pass: `architecture.md` had drifted
      significantly (stale workspace member list, "Phase 6" framing for
      long-shipped work, no mention of the three newer crates,
      `missing_docs`, `deny.toml`, or the `audit`/`deny` CI jobs) and got
      a comprehensive rewrite; `who-fic-icd-api.md`'s method list was
      missing `entity_search`
- [x] Dependency versions checked current (`cargo update --dry-run`): all
      pinned versions already latest, nothing to bump
- [x] `AGENTS.md` (root, canonical) + `CLAUDE.md` (imports it via
      `@AGENTS.md`) + `AGENTS/release.md` / `AGENTS/testing.md` /
      `AGENTS/lessons.md` — operational guides for AI coding agents,
      capturing real incidents from this project's development (the
      silently-failing-CI gotcha, the publish dependency-ordering
      chicken-and-egg, the Index-type drift) rather than restating specs
- [x] `TUTORIAL.md` — guided walkthrough tying all seven crates together;
      every code snippet verified to actually compile against the real
      APIs (extracted into scratch examples, built, deleted) before
      being committed
- [x] `specs/index.md` and root `README.md` updated to cross-link the new
      docs

## Phase 12 — Version bump and republish for Phase 11's breaking change (2026-08-04)

Phase 11's `Index` harmonization changed `IcfLinearizationIndex`/
`IchiLinearizationIndex`'s `iter()`/`IntoIterator` item type — a breaking
change to the already-published 0.2.0. Pre-1.0 semver: breaking change
bumps the minor version.

- [x] Lockstep group (`who-fic`, `who-fic-icd`, `who-fic-icf`,
      `who-fic-ichi`): 0.2.0 → 0.3.0
- [x] `who-fic-linearization`, `who-fic-claml`, `who-fic-icd-api`: 0.1.0 →
      0.1.1 (non-breaking additions only — example-collision fix, a new
      example file)
- [x] CHANGELOG.md updated with the breaking-change note
- [x] Full workspace verification, publish in dependency order, push

## Published (0.3.0 / 0.1.1)

- [x] `who-fic-linearization` 0.1.1 — https://crates.io/crates/who-fic-linearization
- [x] `who-fic-claml` 0.1.1 — https://crates.io/crates/who-fic-claml
- [x] `who-fic-icd` 0.3.0 — https://crates.io/crates/who-fic-icd
- [x] `who-fic-icf` 0.3.0 — https://crates.io/crates/who-fic-icf
- [x] `who-fic-ichi` 0.3.0 — https://crates.io/crates/who-fic-ichi
- [x] `who-fic` 0.3.0 — https://crates.io/crates/who-fic
- [x] `who-fic-icd-api` 0.1.1 — https://crates.io/crates/who-fic-icd-api

## Phase 13 — Accuracy pass on plans/tasks/files/agent files (2026-08-04)

- [x] Fixed two genuinely broken install snippets (`TUTORIAL.md`,
      `who-fic/README.md` still pinned `"0.2"`, which can't resolve to
      0.3.0)
- [x] Fixed `specs/architecture.md`'s stale "currently 0.2.0" version
      claim, adding a pointer at `Cargo.toml` as source of truth — but
      kept a literal number alongside, which promptly went stale again
      after Phase 15's bump; the numbers were finally removed outright in
      Phase 16
- [x] Fixed three files (`specs/architecture.md`, `AGENTS.md`,
      `AGENTS/testing.md`) that misattributed the Index harmonization to
      "Phase 9" (actually Phase 11)
- [x] Found and corrected a fabricated claim in `AGENTS/testing.md`
      (asserted a specific bug was "caught during harmonization" — checked
      the actual test modules and found it false; all four adapters
      already had the relevant tests before harmonization)
- [x] `AGENTS/release.md` claimed "no breaking change shipped yet" — ran
      `cargo-semver-checks` (installed earlier, never used) against the
      0.2.0 baseline to validate the 0.3.0 bump decision with real tool
      output instead of an untested claim
- [x] `plan.md`'s status line and phase list stopped at "Phase 8 in
      progress"; added Phases 9–12 summaries
- [x] Added missing `## Install` sections to the six individual crate
      READMEs (previously only `TUTORIAL.md` had one under that name;
      `who-fic`'s README covers installation under its `## Usage`
      heading, which it keeps); verified all seven version requirements
      resolve against the live registry by building a throwaway project
      against them

## Phase 14 — More examples, FAQ, tutorial expansion (2026-08-04)

- [x] One new, distinct runnable example for each of the six non-umbrella
      crates (not a README mirror): `postcoordination_cluster.rs` (icd),
      `hierarchy_walk.rs` (icf), `axis_composition.rs` (ichi),
      `stream_and_filter.rs` (linearization), `walk_hierarchy.rs`
      (claml), `search_and_traverse.rs` (icd-api) — each built/run, and
      those six crates' READMEs link to their `examples/` directories
      (`who-fic` itself kept just its readme example and no link)
- [x] `FAQ.md`: which-crate-do-I-need, offline-vs-live title lookup, why
      no WHO content is bundled, syntax-vs-existence validation, explicit
      non-endorsement for clinical/billing/regulatory use, the
      linearization-crate vs. `*Index`-adapter distinction, `chapter()`
      returning `Option`, async scope, ICHI beta-status parsing
      surprises, `no_std` status, MSRV, pre-1.0 semver policy
- [x] `TUTORIAL.md`'s data-loading section: replaced "downloaded
      yourself" with the actual verified download steps (URL, filenames,
      ZIP contents) for ICD-11/ICF/ICHI; honest caveat that ICD-10 ClaML
      sourcing wasn't verified to the same precision
- [x] Rustdoc annotation audit (84 candidate items + full module-doc
      sweep): concluded existing coverage is already correctly weighted,
      no changes needed — verified against `LinearizationRow`'s
      type-level example and confirmed the one module needing a `//!` doc
      (a `pub mod`, not a private implementation detail) already had one

## Phase 15 — Republish for Phase 13/14 content (2026-08-04)

Every crate's packaged content changed since the 0.3.0/0.1.1 publish (new
`examples/*.rs`, updated `README.md`) but no `src/` files changed in any
crate — confirmed via `git diff --stat` per crate directory before
deciding the bump. Non-breaking: patch bump across the board.

- [x] Lockstep group: 0.3.0 → 0.3.1
- [x] Independent crates: 0.1.1 → 0.1.2
- [x] Full workspace verification, publish in dependency order, push

## Published (0.3.1 / 0.1.2)

- [x] `who-fic-linearization` 0.1.2 — https://crates.io/crates/who-fic-linearization
- [x] `who-fic-claml` 0.1.2 — https://crates.io/crates/who-fic-claml
- [x] `who-fic-icd` 0.3.1 — https://crates.io/crates/who-fic-icd
- [x] `who-fic-icf` 0.3.1 — https://crates.io/crates/who-fic-icf
- [x] `who-fic-ichi` 0.3.1 — https://crates.io/crates/who-fic-ichi
- [x] `who-fic` 0.3.1 — https://crates.io/crates/who-fic
- [x] `who-fic-icd-api` 0.1.2 — https://crates.io/crates/who-fic-icd-api

## Phase 16 — Comprehensive audit and doc reconciliation (2026-08-06)

Workspace-wide audit: every claim in `specs/*.md` compared against the
implementation (five parallel review passes), and `plan.md`/`tasks.md`
compared against git history, CI, and the crates.io state. Code health
re-verified first: fmt, clippy `-D warnings`, and the full test suite all
green; CI green on the latest push; no vendored WHO content anywhere
(fixture sweep re-confirmed).

- [x] `plan.md`: brought the status line current (it said "12 phases,
      0.3.0/0.1.1" — two releases and four phases behind), replaced
      embedded version numbers with pointers to `Cargo.toml`, added
      `who-fic-icd-api` to the architecture tree and dependency graph
      (its non-optional dep on `who-fic-icd` was missing), added Phase
      13–16 summaries, carved the backlog out of the definition of done
- [x] `tasks.md`: fixed wrong counts ("18 combinations" → the actual
      then-16/now-64 powerset; "7 source files" → 12; "6-line" README →
      7), corrected the Phase 13 entries that overstated what was done
      (the architecture.md version rewording that kept a stale number;
      the `## Install` claim about `who-fic`'s README), scoped Phase 14's
      "per crate" example claim to the six crates it actually covered
- [x] `specs/architecture.md`: removed the twice-stale version numbers;
      documented the real exceptions to the error conventions
      (`ParseClassificationError` not `#[non_exhaustive]`, `ClamlError`
      not `PartialEq`, `Icd10ClamlError` not wrapping `ClamlError`); made
      the CI job list match `ci.yml` exactly (incl. `msrv` being `cargo
      check`, not a build); scoped the serde-feature claim to what
      actually derives it; completed the `who-fic-icd-api` dependency
      list (`who-fic-icd`, reqwest `json` feature); recorded the
      `[[example]]` naming rule, the `kind()`/`class_kind()` naming
      split, and `Cluster`/`ClusterStem` being outside the code-type
      conventions
- [x] `specs/who-fic.md`: documented the serde-forwarding gap (see
      backlog), the real error-shape divergences the `From` impls paper
      over, `ParseClassificationError`, the all-hyphens `FromStr`
      leniency, and the single (not per-classification) crate-doc example
- [x] `specs/who-fic-icd.md`: corrected the module tree (was missing
      `ExtensionCode`, `ClusterStem`, and both adapter submodules), the
      "future `who-fic-icd-api`" reference, the `ClusterStem`-parses
      claim (only `Cluster` parses), and the serde claim (clusters and
      errors have no serde); noted the crate's inline-tests-only layout
- [x] `specs/who-fic-icf.md` / `specs/who-fic-ichi.md`: serde scope
      corrected (enums/entries use plain derives, not canonical strings);
      ICHI's test list corrected (synthetic accept-list, always-`None`
      section tests — the old text claimed "real Beta-3 codes" and
      "section boundary tests" that never existed); documented the
      `Reader`/`Read` error-variant naming split and entry accessors
- [x] `specs/who-fic-linearization.md`: documented the real short-line
      defaults (`false`/`0`, not `None`, for non-`Option` fields),
      positional (name-unvalidated) column reading, first-char quote
      detection, CSV-unescaped `BrowserLink`, the inherent-`from_str`
      shape, the full `LinearizationError` variant list, and the
      `browser_link()`/`primary_tabulation()` accessors the spec had
      skipped
- [x] `specs/who-fic-claml.md`: documented the self-closing-only
      `SuperClass`/`SubClass` limitation (see backlog), unvalidated root
      element, optional `kind`, `ModifierClass` rubrics, trait-`FromStr`
      shape, non-streaming `from_reader`, `ClamlError` variants, and
      `quick-xml` being semver-public via `ClamlError::Xml`
- [x] `specs/who-fic-icd-api.md`: documented `Auth(String)` and the
      token-endpoint error carve-out, the unread `token_type`, the
      `Icd10Entity = Entity` alias, the `SearchResults`/
      `SearchResultEntity`/`LangString` shapes, builder method names, the
      no-features/required-serde stance, percent-encoding, and the
      mutex-held-across-refresh tradeoff
- [x] `AGENTS.md`: fixed the version claim ("currently 0.2.0/0.1.0" —
      two releases stale) to point at `Cargo.toml` instead of a number
- [x] `CHANGELOG.md`: scoped the 0.3.1 entry's "every crate gained a
      second runnable example" to the six crates it actually covered

## Phase 17 — Fix the three audit defects, republish (2026-08-06)

The three code-level defects from Phase 16's audit, fixed with regression
tests and shipped. Patch bumps: each fix makes behavior match what the
docs already promised, adding no new API surface.

- [x] `who-fic-icd-api/examples/search_and_traverse.rs`: extract the
      trailing numeric foundation ID from the search hit's URI before
      calling `client.entity()` (the call previously sent the full
      percent-encoded URI and 404'd)
- [x] serde feature forwarding: `who-fic-icd`'s `serde` feature now
      weakly forwards to `who-fic-claml?/serde` and
      `who-fic-linearization?/serde` (likewise `who-fic-icf`/
      `who-fic-ichi` for linearization), so `serde` +
      `linearization`/`claml` through the umbrella — or through the
      classification crates directly — makes `LinearizationRow`/
      `ClamlDocument` serializable, as `who-fic`'s README always claimed.
      Regression test: `who-fic/tests/serde_forwarding.rs` (new dev-deps
      on the two parser crates to name their types)
- [x] `who-fic-claml`: `SuperClass`/`SubClass` in start/end-tag pair form
      (`<SuperClass code="..."></SuperClass>`) are now recognized, not
      silently dropped; new unit test covering both elements in both
      forms
- [x] Specs updated in the same change (`who-fic.md`, `architecture.md`,
      `who-fic-claml.md` — gap language replaced with the fixed behavior
      and version boundary)
- [x] Full workspace verification (fmt, clippy, three test matrices, doc,
      feature powerset), `cargo semver-checks` against the published
      baselines, publish in dependency order, push, CI verified green

## Published (0.3.2 / 0.1.3 / 0.1.2)

- [x] `who-fic-claml` 0.1.3 — https://crates.io/crates/who-fic-claml
- [x] `who-fic-icd` 0.3.2 — https://crates.io/crates/who-fic-icd
- [x] `who-fic-icf` 0.3.2 — https://crates.io/crates/who-fic-icf
- [x] `who-fic-ichi` 0.3.2 — https://crates.io/crates/who-fic-ichi
- [x] `who-fic` 0.3.2 — https://crates.io/crates/who-fic
- [x] `who-fic-icd-api` 0.1.3 — https://crates.io/crates/who-fic-icd-api
- [x] `who-fic-linearization` stays 0.1.2 — unchanged this round

## Phase 18 — Update pass, post-quantum TLS, release (2026-12-10)

- [x] `who-fic-icd-api`: rustls with `aws-lc-rs` + `prefer-post-quantum`
      (TLS 1.3 prefers `X25519MLKEM768`); `ring` banned in `deny.toml`;
      test asserts the preferred group; inventory in `specs/architecture.md`
      "Cryptography" (spec/post-quantum-cryptography)
- [x] Dependencies refreshed under the two-day minimum publish age
      (`serde` ≥ 1.0.228 since 1.0.229 was yanked; `serde_json` 1.0.157;
      `rustls` 0.23.48); toolchain 1.100.1; MSRV 1.98 = N-2
- [x] Two external audits assessed into "Audit follow-ups" below, then
      deleted from `docs/audits/`
- [x] `SECURITY.md`; CI `msrv` job checks all targets with `cargo +1.98`
- [x] Criterion benches (`who-fic/benches/parse.rs`); `llms.txt`/`llms.json`
- [x] README install snippets and TUTORIAL versions brought current
- [x] Gates: fmt, clippy, tests (all/no-default/default features), doc,
      feature powerset, audit, deny, `cargo check` on 1.98/1.99/1.100.1,
      `make ci-minimum-supported-rust-version`, `make test-coverage`
      (94.9% lines)
- Found: who-fic* 0.5.0 and who-fic-icd-api 0.2.1 were tagged but never
  published. The staged versions were 0.5.1 / 0.2.2 to avoid moving tags.
- [x] Published `who-fic-linearization` 0.3.1 and `who-fic-claml` 0.2.1
      (2026-12-10)
- [x] Published `who-fic-linearization` 0.3.2 and `who-fic-claml` 0.2.2
      (2026-12-10; P0 content removal; 0.3.1/0.2.1 still carry WHO titles)
- [x] Update manifests and install examples for the new parser and
      client APIs. The lockstep crates stay at 0.5.1 (published 0.4.0).
- [x] Published and tagged [who-fic-claml 0.3.0](https://crates.io/crates/who-fic-claml/0.3.0)
      and [who-fic-linearization 0.4.0](https://crates.io/crates/who-fic-linearization/0.4.0)
      on 2026-12-15. Both downloads match the registry checksums and
      identify commit `2986f0d`.
- [x] Published and tagged [who-fic-icd 0.5.1](https://crates.io/crates/who-fic-icd/0.5.1),
      [who-fic-icf 0.5.1](https://crates.io/crates/who-fic-icf/0.5.1), and
      [who-fic-ichi 0.5.1](https://crates.io/crates/who-fic-ichi/0.5.1)
      on 2026-12-16 (commit `f6b50e3`).
- [x] Published and tagged [who-fic 0.5.1](https://crates.io/crates/who-fic/0.5.1)
      and [who-fic-icd-api 0.3.0](https://crates.io/crates/who-fic-icd-api/0.3.0)
      on 2026-12-16 (commit `f6b50e3`), completing the Phase 18 release across all seven crates.

## Published (0.5.1 / 0.4.0 / 0.3.0)

- [x] `who-fic-linearization` 0.4.0 — https://crates.io/crates/who-fic-linearization
- [x] `who-fic-claml` 0.3.0 — https://crates.io/crates/who-fic-claml
- [x] `who-fic-icd` 0.5.1 — https://crates.io/crates/who-fic-icd
- [x] `who-fic-icf` 0.5.1 — https://crates.io/crates/who-fic-icf
- [x] `who-fic-ichi` 0.5.1 — https://crates.io/crates/who-fic-ichi
- [x] `who-fic` 0.5.1 — https://crates.io/crates/who-fic
- [x] `who-fic-icd-api` 0.3.0 — https://crates.io/crates/who-fic-icd-api

## Phase 19 — Local CI, dependency/PQC refresh, Schema.org FAQ, and release prep (2026-12-20)

- [x] Fast local CI runner (`bin/ci-local`, `bin/ci-changes`, `bin/test-ci-local`,
      `.githooks/pre-push`, `bin/install-hooks`, `[profile.smoke]`, and
      `spec/tests/optimizations/index.md`)
- [x] Upgraded `quick-xml` to `0.42.0`, `serde` to `1.0.230`, `serde_json`
      to `1.0.157`, `rustls` to `0.23.49` (`aws-lc-rs` `1.20.0`), `tokio` to
      `1.54.2`, refreshed root & `fuzz/` lockfiles, and upgraded
      `actions/checkout@v5` → `@v7` in `ci.yml` and `pages.yml`
- [x] Added `[package.metadata.docs.rs]` + `#![cfg_attr(docsrs, feature(doc_cfg))]`
      to `who-fic-linearization` and `who-fic-claml`
- [x] Expanded `deny.toml` crypto/TLS bans (`native-tls`, `rustls-post-quantum`,
      `oqs`, `oqs-sys`, `ml-kem`, `ml-dsa`) and strengthened installed-provider
      `X25519MLKEM768` + classical fallback assertions in `who-fic-icd-api/tests/main.rs`
- [x] Added Schema.org JSON-LD (`SoftwareSourceCode` + `FAQPage`) and matching
      visible FAQ section to `docs/index.html`, validated in `bin/ci-local`
- [x] Added `/mutants.out` and `/mutants.out.old` to `.gitignore`
- [x] Bumped versions (`who-fic*` `0.6.0`, `who-fic-linearization` `0.4.1`,
      `who-fic-claml` `0.4.0`, `who-fic-icd-api` `0.4.0`) and harmonized all
      specs, READMEs, `TUTORIAL.md`, `FAQ.md`, `CONTRIBUTING.md`, `AGENTS/*`,
      `llms.*`, `skills/*`, and `.github/` templates
- [x] Published all seven crates (`cargo publish --workspace --locked`, commit
      `222e386`) after green local gates, MSRV `1.98`/`1.99` tests, SemVer
      checks, `make test-benchmarks`, `make test-coverage` (99.08% lines), and
      GitHub Actions `CI`/`Pages`

## Published (0.6.0 / 0.4.1 / 0.4.0)

- [x] `who-fic-linearization` 0.4.1 — https://crates.io/crates/who-fic-linearization
- [x] `who-fic-claml` 0.4.0 — https://crates.io/crates/who-fic-claml
- [x] `who-fic-icd` 0.6.0 — https://crates.io/crates/who-fic-icd
- [x] `who-fic-icf` 0.6.0 — https://crates.io/crates/who-fic-icf
- [x] `who-fic-ichi` 0.6.0 — https://crates.io/crates/who-fic-ichi
- [x] `who-fic` 0.6.0 — https://crates.io/crates/who-fic
- [x] `who-fic-icd-api` 0.4.0 — https://crates.io/crates/who-fic-icd-api

## Historical handoff (2026-12-15)

- Review found more classification titles in ICF and ICHI adapter tests
  and rustdoc that the December 10 P0 pass missed. Replaced those labels
  with invented examples.
- Commit `2986f0d` completes P1-01, P1-03, P1-04, P2-01, P2-02, P2-04, P2-05 and
  P2-06, plus the local API, title-language and cluster client exercises.
  Tests use synthetic data and loopback HTTP.
- Local verification passed all three workspace test modes, the
  feature powerset, MSRV, rustdoc, lint and dependency checks, the new
  PR compatibility command against `HEAD` and six fuzz smoke tests.
  Compact ICD-10 normalization still needs evidence from a supported
  caller-supplied export.
- GitHub, GitLab and Codefloe accepted the release commit and both
  parser tags. On December 15 the Codeberg SSH remote reported
  `Cannot find repository` and the public repository API returned 404
  for the configured owner. Confirm the mirror address and access before
  retrying the branch and both tags.
- Post-`3fda4ac` review and backlog work in the unpublished crates
  (`who-fic-icd` / `who-fic` `0.5.1` and `who-fic-icd-api` `0.3.0`):
  switched `who-fic-icd-api`'s chunked response buffer to amortized
  `try_reserve`, enforced `RCA-FLT-2` finite-score validation with tests,
  fixed `Cluster::from_str` to return `InvalidStructure` on empty `&`
  segments, added canonical-string `serde` for `Cluster`/`ClusterStem`,
  extending CI's `RCA-ENF-5` grep, fixing broken/stale doc links
  (`CLAUDE.md`, `llms.*`, skills, `CONTRIBUTING.md`), harmonizing
  `*Index` (`Clone + Debug + Default + PartialEq + Eq`),
  `StructureNature`/`StructureLocation` (`FromStr`/`TryFrom<&str>`), and
  `Entity`/`CodeInfo` (`Eq`) traits, adding `.cargo/mutants.toml`, expanding
  Criterion benchmarks (`who-fic/benches/parse.rs`), and passing MSRV
  1.98/1.99 tests, `make test-coverage` (99.04% lines), and `cargo mutants`
  (0 missed across all 5 unpublished crates: 406 offline + 66 API mutants).
  `who-fic-linearization 0.4.0` and `who-fic-claml 0.3.0` were left
  untouched to preserve exact registry parity and the `2026-12-17 15:05:23 UTC`
  publish window.

- Optional: yank `who-fic-linearization` 0.3.1 and `who-fic-claml` 0.2.1
  (they contain WHO titles); maintainer's decision.

## Phase 20 — Review, fake data and command line (2026-12-21)

- [x] Fix `bin/ci-local --changed` and the `changed` pre-push mode passing
      with no checks when the base commit does not resolve; scope renames on
      both sides
- [x] Normalize line endings in ClaML titles and labels
- [x] `who-fic-fake` (specs/who-fic-fake.md)
- [x] `who-fic-cli` with `who-fic fake` (specs/who-fic-cli.md)
- [x] Homebrew formula (`Formula/who-fic.rb`)
- [x] Push tag `who-fic-cli-v0.1.0`, publish the website, publish
      `who-fic-claml` 0.4.1
- [x] Release build job; formula installs prebuilt binaries
- [x] Run `brew install who-fic-rust/tap/who-fic` and `brew test who-fic` on
      the maintainer's Mac. On December 29 Homebrew poured the released
      arm64 0.5.0 bottle from tap commit `d6f0c12` and the formula test
      passed. The test account owned an isolated prefix (Tier 3).
      The separate `/opt/homebrew` installation remains at 0.3.0.
- [x] Windows binaries in the release workflow; `bin/winget-manifests`
- [x] Build the Windows binaries of `who-fic-cli-v0.1.0`, then submit
      `who-fic-rust.who-fic` 0.1.0 to `microsoft/winget-pkgs`
      (https://github.com/microsoft/winget-pkgs/pull/515247). On 2026-12-31
      the newest open submission was 0.4.0
      (https://github.com/microsoft/winget-pkgs/pull/517201).
- [x] Tell the winget reviewers to run `who-fic.exe --version`
      (label `Validation-Executable-Error`)
- [ ] When that pull request is merged, remove the "not in Microsoft's
      repository yet" notes (`AGENTS/release.md`)
- [x] Published on 2026-12-23 in one command, commit `980a920`: `who-fic`,
      `who-fic-core`, `who-fic-icd`, `who-fic-icf`, `who-fic-ichi` 0.6.1,
      `who-fic-fake` and `who-fic-cli` 0.1.0

- [x] Move the shared logic to `who-fic-core`; make `who-fic` a thin wrapper
      over every crate (specs/who-fic.md, specs/who-fic-core.md)

Open items for the maintainer (checked 2026-12-21):

- Codeberg removed from the `origin` push URLs on 2026-12-23; its repository
  did not exist. Codefloe now uses its main address, `codefloe.com`.
- No git tags exist for the 0.6.0 / 0.4.1 / 0.4.0 release (commit `222e386`).

## Phase 21 — Audit follow-ups (2026-12-22)

From the [audit of 2026-12-22](docs/audits/2026-12-22.md). Requirements and
their tests: [spec/audit-follow-ups](spec/audit-follow-ups/index.md)
(AUD-1 to AUD-19). Update the crate spec and `CHANGELOG.md` with each change.

### P1 — `who-fic-icd-api`, before its next release

- [x] AUD-1: connect and total timeouts, with builder methods
- [x] AUD-2: refuse redirects on the token request; callers that supply
      `http_client` set its redirect policy themselves
- [x] AUD-3: refresh a rejected token and retry once
- [x] AUD-4: expose `simplifiedCode` and `simplifiedStemCode`
- [x] AUD-5: reject empty, `.` and `..` path segments
- [x] AUD-15 to AUD-17: residual categories, `theCode`, null text

### P2 — Guard later changes

- [x] AUD-12: test the error types in `who-fic-claml`, `who-fic-cli` and
      `who-fic-fake` (98.59% to about 99.3% of lines), then add the CI floor
- [x] AUD-18: tests for the behavior that no test protected; mutation testing
      of the five changed crates leaves no survivor
- [x] AUD-13: compile `fuzz/` in CI, run it on a schedule, and fix
      `bin/ci-changes`

### P2 — Import diagnostics

- [x] AUD-6: report ICD-11 extension codes separately from malformed codes
- [x] AUD-7: checked ICD-10 constructor; one rule for missing reference codes.
      Its report also answers the compact-code question under
      "FerroTERM follow-ups"
- [x] AUD-8: end TSV iteration after an unterminated quoted field

### P2 — `who-fic-claml` minor release (output changes)

- [x] AUD-9: separate adjacent text blocks with one space
- [x] AUD-10: reject a root other than `ClaML` and input without a root

### P3 — Hardening and upkeep

- [x] AUD-11: input limits for the TSV and ClaML readers
- [x] AUD-14: scheduled advisory checks, explicit workflow permissions, pinned
      actions, tests before release binaries
- [x] Dependabot alerts on; `main` on GitHub rejects force-pushes and deletion
- [x] Fix the `grep -q` race in `bin/make-ci-minimum-supported-rust-version`
      (audit A15)
- [x] Correct the documentation drift listed in audit A17
- [x] AUD-19: `bin/test-ci-local` passes with a locked signing key
- [x] Bump versions on the `import-diagnostics` branch: `who-fic-linearization`
      and `who-fic-claml` 0.5.0, the lockstep group 0.7.0, `who-fic-icd-api`
      0.5.0, `who-fic-fake` and `who-fic-cli` 0.2.0
- [x] Merge `import-diagnostics`
- [x] Published all ten crates on 2026-12-23 in one command, commit `c32065e`,
      then updated the install snippets
- [x] Benchmark the listed optimizations: TSV fields and
      `IcfCode::is_ancestor_of` no longer copy. Inline code storage declined:
      10,000 ICHI codes parse in under 1 ms
- [x] Published `who-fic-linearization` 0.5.1, `who-fic-icf` and `who-fic-ichi`
      0.7.1 on 2026-12-23, commit `a9ff362`
- [x] Published `who-fic`, `who-fic-core` and `who-fic-icd` 0.7.1 on 2026-12-24,
      commit `85ea15f`. The maintainer approved overriding the two-day minimum
      age for that one command, as the too-new dependencies were siblings
- [x] `who-fic check` in `who-fic-cli` 0.3.0 (pull request 2), and Homebrew
      bottles for `who-fic` 0.1.0
- [x] Released `who-fic-cli` 0.3.0 on 2026-12-24, commit `b1322f1`, tag
      `who-fic-cli-v0.3.0`, with binaries and bottles. The maintainer approved
      overriding the two-day minimum age. `who-fic` 0.7.1 kept using 0.2.0
- [x] Homebrew tap `who-fic-rust/homebrew-tap` on 2026-12-25, so that
      `brew install who-fic-rust/tap/who-fic` works
- [x] Fixed [audit findings A23–A31](docs/audits/2026-12-25.md) in `4329931`.
      The winget generator also accepts the Windows binary checksum marker
      (follow-up `a132408`).
- [x] Published all ten crates on 2026-12-25 from `dcd35cb`. The lockstep
      group is 0.8.0, `who-fic-linearization` 0.5.2, `who-fic-claml` 0.5.1,
      `who-fic-icd-api` 0.6.0, `who-fic-fake` 0.3.0 and `who-fic-cli` 0.4.0.
      The maintainer approved a minimum-age exception for this release.
      Only the registry comparisons and installation checks needed it.
- [x] Released [six binaries and four Homebrew bottles](https://github.com/who-fic-rust/who-fic-rust/releases/tag/who-fic-cli-v0.4.0)
      and submitted [winget 0.4.0](https://github.com/microsoft/winget-pkgs/pull/517201).

## Phase 22 — API examples and regression review (2026-12-27)

Priorities and reproductions follow the [December 26 audit](docs/audits/2026-12-26.md).
The P0 predates the Claude-coauthored changes reviewed below.

### P0 — Keep hosted credentials out of local deployments

- [x] A32 (`1e1d62a`) — Share configuration between `lookup_code` and
      `search_and_traverse`. Reject mixed, incomplete or invalid settings
      before any request. Verify local requests carry no bearer token.

### P1 — Regressions in Claude-coauthored changes

- [x] A33 (`7cf0071`) — Stop a release rerun on an asset listing error.
      Serialize uploads by tag and verify existing archive/checksum pairs
      without overwriting either file. Test partial and concurrent uploads.
- [x] A34 (`50d4bd9`) — Validate the executable before creating or reusing
      a Homebrew bottle. A correctly hashed non-executable input must fail
      without changing the formula or output directory.
- [x] A38 (`980a920`) — Preserve the configured HTTP timeouts and token
      redirect policy. A forced client construction failure now triggers
      the documented panic without retrying with defaults.
- [x] A40 (`9d798e7`) — Check all four adapters in isolation with
      `bin/test-serde-forwarding`. Removing each forwarding dependency in
      turn broke its check for both serialization and deserialization.

### Already fixed in `4329931`

The [December 25 audit](docs/audits/2026-12-25.md) records these failures.

- [x] A24 — Report a failed seed notice on stderr instead of silently
      returning success with no fake records.
- [x] A26 — Discard a rejected OAuth token even on the second 401.
- [x] A28 — Verify that a reused Homebrew bottle contains the same
      executable bytes as its platform archive.

### Release and handoff (2026-12-27)

- [x] Committed the fixes in `af45f16` and updated both lockfiles and
      `quick-xml` in `9bfb18f`. The maintainer authorized skipping the
      publish-age wait for this release. GitHub reported no open
      Dependabot alerts or pull requests in this repository.
- [x] Published nine crates from `fa5fdd2` after the locked dry run.
      The lockstep group is 0.9.0, `who-fic-claml` 0.6.0,
      `who-fic-icd-api` 0.7.0, `who-fic-fake` 0.4.0 and `who-fic-cli`
      0.5.0. The unchanged `who-fic-linearization` remains at 0.5.2.
      All nine crates.io index checksums matched the local packages.
- [x] Verified the nine tags on all three mirrors, [CI](https://github.com/who-fic-rust/who-fic-rust/actions/runs/52038535742),
      [Pages](https://who-fic-rust.github.io/who-fic-rust/) and the live API docs.
      Removed merged branches `cli-check` and `import-diagnostics` where
      present. Kept `apt-package` because it contains unpublished work.
- [x] Released [six binaries and four Homebrew bottles](https://github.com/who-fic-rust/who-fic-rust/releases/tag/who-fic-cli-v0.5.0).
      Verified the published bottles against the platform archives and
      updated the [tap](https://github.com/who-fic-rust/homebrew-tap/commit/d6f0c121fada492c00819d7fb5a448f590a584ab).
      A clean arm64 macOS installation poured 0.5.0 and passed `brew test`.
- [x] Pushed the [signed winget 0.5.0 manifests](https://github.com/joelparkerhenderson/winget-pkgs/commit/389cebdf51c8d6144491e387fb675c5e9738b58d).
      Verified all three schemas, both ZIP checksums and both PE
      architectures. The [binary workflow](https://github.com/who-fic-rust/who-fic-rust/actions/runs/52038833345)
      ran the command on Windows x64 and arm64.
- [x] Superseded by pull request 517201: [Submit winget 0.5.0 to Microsoft](https://github.com/microsoft/winget-pkgs/compare/master...joelparkerhenderson:winget-pkgs:who-fic-rust.who-fic-0.5.0?expand=1).
      GitHub denied `CreatePullRequest` for the maintainer account and
      returned HTTP 404 on the REST retry. No PR was created. Check
      permissions and submit the existing three-file branch once.
      Follow the validation results and verify `winget install --id
      who-fic-rust.who-fic --exact --version 0.5.0` on Windows after
      acceptance. The local release host was macOS. On December 29 the
      regenerated manifests matched all three files at `389cebd`. The
      GitHub API showed write access to the fork and read access to
      upstream. Only the 0.1.0 and 0.4.0 submissions were open.
- [x] Debian and Ubuntu APT packaging scripts (`bin/build-deb`,
      `bin/build-apt-repo`, `bin/verify-apt-repo`, `bin/update-apt`,
      `bin/assemble-apt-pages`, `bin/test-deb`), workflow updates
      (`release.yml`, `pages.yml`), offline verification tests, and specs
      (`specs/who-fic-cli.md`, `specs/architecture.md`).
- [x] Built, verified, and uploaded `who-fic_0.5.0_amd64.deb`,
      `who-fic_0.5.0_arm64.deb`, and their `.deb.sha256` checksums to
      [who-fic-cli-v0.5.0](https://github.com/who-fic-rust/who-fic-rust/releases/tag/who-fic-cli-v0.5.0),
      and verified byte-identical live reuse with `bin/update-apt --debs-only 0.5.0`.
- [x] Signed `docs/apt/` with GPG key `82BF111F447042D14B08AF68D2724C1A0E3153FD`
      via `bin/update-apt --non-interactive 0.5.0`, fixed `bin/verify-apt-repo`
      to read `VALIDSIG` hash algorithm from field 7 and extract `InRelease`
      cleartext via `gpg --verify --output`, and verified
      `bin/assemble-apt-pages`. (Local `apt-package` branch untouched.)
- [x] Added `cargo-dist 0.33.1` support (`dist-workspace.toml`,
      `[profile.dist]`, `bin/update-dist`, `bin/publish-dist`, `release.yml`
      `dist` job, `ci.yml` `cargo-dist@0.33.1` check, `bin/ci-changes`,
      offline tests in `bin/test-release-scripts`, and specs/docs).
- [x] Built and published all 16 `cargo-dist` artifacts (archives,
      `.sha256` files, `sha256.sum`, path-scrubbed `dist-manifest.json`,
      `who-fic-cli-installer.sh`, and `who-fic-cli-installer.ps1`) to
      [who-fic-cli-v0.5.0](https://github.com/who-fic-rust/who-fic-rust/releases/tag/who-fic-cli-v0.5.0).

### December 28 regression review

- [x] `437f6f0` addressed the remaining [December 26 findings](docs/audits/2026-12-26.md#minimal-fix-plan-and-red-first-checks).
      P1 covered compiler selection, hook reuse, ClaML, OAuth and TLS
      (A35–A37, A39, A41). P2 covered score precision, CLI validation,
      docs, tests, wrappers, URLs and allocation (A42–A48).
- [x] Reject nested declarations, duplicate doctypes and invalid XML
      attribute names. Check malformed endpoints and serialized prefix
      lengths before authentication, and bound typed cluster formatting.
- [x] Fail the MSRV check on workspace discovery errors, exercise untracked
      edits in the pre-push tests and isolate the wrapper fixture.
- [x] Keep `bin/ci-local --changed` free of Cargo calls for Markdown,
      script and CI changes. Check fuzz sources with their lockfile.
      Include untracked Rust examples in the arithmetic check and prevent
      Git's `status.showUntrackedFiles=no` from hiding edits from the hook.
- [x] Verify the current APT implementation on both arm64 and amd64 with
      `DOCKER=podman bin/test-deb`. Each clean Debian install ran
      `who-fic --version`, `check` and `fake`. The earlier `apt-package`
      branch stays parked.
- [x] Verify staged cargo-dist files offline and check every existing
      release artifact before uploading missing files. With a conflicting
      manifest, the mock store recorded 13 uploads before the fix and
      zero after it. Require Homebrew checksums to name the archive.
- [x] Support manual release runs for older tags without packaging scripts.
      Validate both Linux pairs before uploading and build missing Debian
      packages from the verified platform archives. In a local checkout
      of `who-fic-cli-v0.5.0`, both amd64 and arm64 rebuilds matched the
      published packages byte-for-byte.
- [x] Preserve the original Cargo version and build environment when
      reproducing an existing dist manifest. Verified all 16 staged
      cargo-dist files and both rebuilt packages against GitHub's
      0.5.0 asset sizes and SHA-256 digests.
- [x] Exercise the new package preparation path with `who-fic-cli` 0.6.0.
      Clean Debian arm64 and amd64 containers installed it from temporary
      signed repositories and ran `--version`, `check` and `fake`.
- [x] Select nightly's host triple explicitly after the [scheduled run](https://github.com/who-fic-rust/who-fic-rust/actions/runs/52314947817)
      tried to build the six fuzz targets for musl. All six completed
      10,000 local iterations each.
- [ ] Confirm the next hosted scheduled run executes all six fuzz targets.

### December 29 ClaML parser review

- [x] Validate the XML declaration independently of the ClaML version.
      Reject missing or malformed versions, invalid encoding names, bad
      standalone values, duplicates and out-of-order fields. Both reader
      entry points accept valid optional fields and a leading UTF-8 byte
      order mark. Compared 492 synthetic declarations with Expat through
      `inspect_compact`. All decisions matched and rejected inputs emitted
      no counts. The ClaML fuzz target completed another 200,000 runs with
      valid and malformed declarations in its seed corpus.
- [x] Reject forbidden XML 1.0 characters, invalid text references and
      literal `]]>` in character data. Check attributes and skipped content
      as well as titles and labels. Both reader entry points report the same
      byte offset for a bad reference following a multibyte character.
      Compared 378 synthetic literal, decimal and hexadecimal character
      cases in titles, class codes and skipped elements with Expat.
      All acceptance decisions matched.
- [x] Compare label and skipped-element parsing for text without a literal
      `<` in the ClaML fuzz target. Run 100,000 iterations with synthetic
      seeds. Confirm `inspect_compact` emits no counts or source text for
      malformed input and still counts a valid escaped period.

### December 29 release checks

- [x] Reproduce direct packaging and APT signing of an ARM64 executable
      labeled amd64. Check the ELF header during packaging, before signing
      and when verifying the pool. Verify the published 0.5.0 packages
      against the signed metadata. Rebuild both 0.6.0 packages and confirm
      byte-for-byte equality with the previous builds. Replace the second
      architecture's placeholder with a real cross-build in `bin/test-deb`.
      Clean Podman installs passed on amd64 and arm64.
- [x] Reproduce an ARM64 Linux executable packaged as amd64 despite
      a matching archive checksum. Verify ELF and Mach-O headers for
      releases, Debian package preparation, Homebrew and cargo-dist.
      Check all six published 0.5.0 cargo-dist archives and all four
      locally built 0.6.0 Unix platform archives. In local copies of the
      published release, swap each executable for the other CPU and update
      every digest. The verifier rejected all six swaps. Rebuilt Homebrew bottles
      and the formula matched the earlier 0.6.0 outputs byte-for-byte.
      Clean offline Debian amd64 and arm64 containers installed 0.6.0
      from the same temporary signed APT repository and passed
      `--version`, `check` and `fake`.
- [x] Check the release tag against the CLI package version from offline
      Cargo metadata. Reproduce and reject a tag matching only the Debian
      metadata version. Verify the 0.5.0 and 0.6.0 source trees separately.
- [x] Reject a Windows ZIP with the wrong CPU or a different executable
      before uploading its checksum. Validate existing ZIPs for both targets
      even if the fresh build differs. Exercise both paths with a local
      release store.
- [x] Reject zero-byte executables even with matching archive checksums.
      Build all four 0.6.0 Homebrew bottles locally with umasks 022 and
      077 and compare the bytes. Rehearse the macOS arm64 upgrade from
      0.5.0 using a temporary tap with local download URLs. Homebrew poured
      the bottle and `brew test who-fic` passed. Compare the installed
      binary with the build and run all four extracted executables on
      macOS and Debian. The published formula still selects 0.5.0.
- [x] Reject a cached amd64 container when the Debian test requests
      arm64. Verify architecture in both containers and match the package
      and command versions to the manifest. Both amd64 and arm64 passed
      clean APT installs of 0.6.0 with `DOCKER=podman bin/test-deb`.
- [x] Verify installer platform choices, archive-specific SHA-256 values
      and default release URLs offline. Reproduce swapped Unix checksums
      and an ARM64 installer selecting x64. Check that either mismatch
      stops the publisher before it contacts GitHub.
- [x] Check the Windows ZIPs, root executables and PE machine types in
      both the winget and cargo-dist generators. Confirm the published
      0.5.0 archives regenerate the three winget manifests and all 16
      cargo-dist files byte-for-byte.
- [x] Run all six parser targets locally on nightly's host triple with
      the scheduled job's two-minute budget per target. All completed
      without a failure across 29,176,952 iterations on Apple silicon.
- [x] Reproduce the missing musl target on GNU Linux x86-64 with the
      scheduled job's musl build of cargo-fuzz 0.13.2 and Rust nightly
      2026-12-28. Selecting nightly's GNU host target passed 10,000
      iterations per parser across all six targets. The hosted run
      remains open.
- [x] Check the scheduled fuzz matrix against the binaries in Cargo
      metadata on every push to main and pull request. Exercise the
      workflow command offline. Verify that the check rejects the
      original command, a hard-coded host, a duplicate target and a
      reduced run budget.

## Audit follow-ups (2026-12-10)

Assessed from two external audits, then removed from `docs/audits/`:
`gpt-6-2-astra-high.md` (a production-readiness audit of commit `0efbe2c`)
and `mistral-medium-3-5-high/` (a generic improvement list). The GPT
audit's code claims were spot-checked against `main` on 2026-12-10 and hold:
`BodyStructureQualifiers` uses the severity enum for nature and location,
the ICD-11 stem parser accepts a letter at index 2, `Entity::parent` and
`SearchResults::words` are `Vec<String>`, there is no `[lints]` table,
the ClaML depth counter is an unchecked `i32`, and `Section` has three
variants. In priority order (one pull request each, spec first):

### P0 — licensing (blocks the next minor release)

- [x] **Remove WHO content from packaged files (GPT P1-05).** Done
      2026-12-10: invented titles and entity IDs throughout; chapter enum
      docs keep numerals, ranges and leading characters only; a new
      English/French ClaML test covers multilingual labels; a subsequent package review
      found omissions in two adapters (see handoff). Original task: Replace
      source-derived titles, notes and complete export rows in
      `who-fic-linearization/tests/main/fixtures.rs`, examples (e.g.
      `who-fic-claml/examples/walk_hierarchy.rs`) and rustdoc with invented
      text; keep structural facts and individual codes. Done when the
      fixtures still cover quoting, residuals, hierarchy, short rows and
      multilingual labels, and `cargo package --list` for all seven crates
      has been reviewed. Do this first so later regression tests use
      distributable fixtures.

### P1 — correctness against WHO's published formats

- [x] **ICD-11 stem and extension grammars (GPT P1-02).** Done 2026-12-10
      from WHO's ICD-11 Reference Guide (1.2.4.1, 2.10.2) and ICD-API
      release notes: stem position 2 is a digit; extensions are flat
      `X letter digit 1*3base34`; dotted extensions rejected;
      `ExtensionCode::stem()`/`subdivision()` deprecated; WHO cluster
      examples round-trip. Follow-up resolved: chapters with more than 240
      blocks also use `F`/`G` as residuals (guide 1.2.4.1), and 4-character
      block residuals end in `Y`/`Z` without a dot; because `F` and `G` are
      also ordinary base-34 characters in non-residual categories (e.g.
      `1C1F`, `CA0F`), `is_residual_*` intentionally checks only `.Y`/`.Z`
      and documents `Icd11ClassEntry::is_residual()` for authoritative
      data-backed residual flags. Original task: Position 2 of a
      stem is a digit; extensions have their own rule; clusters like
      `2C25.Z&XK8G&XA9HN5` parse. Done when `1AA0` fails at index 2, the
      WHO cluster round-trips, `ExtensionCode::stem()`/`subdivision()` are
      rechecked, and the compatibility decision for previously accepted
      strings is recorded in `specs/who-fic-icd.md` and `CHANGELOG.md`.
- [x] **ICF body-structure qualifiers (GPT P1-01).** Distinct types for
      extent, nature and location; digits 5–7 accepted where WHO defines
      them. Done when `s730.357` round-trips, `b280.5` still fails, serde
      keeps canonical strings, and the accessor-type migration is documented.
- [x] **ICD-API response shapes (GPT P1-03).** ICD-10 `parent` is a nullable
      string; search `words` is a nullable list of `GuessWord` objects;
      explicit `null` collections decode. Correct the spec's claim that no
      schema is published (`https://id.who.int/swagger/v2/swagger.json`).
      Done when wiremock cases cover each shape and the search example
      surfaces WHO's in-band errors instead of "0 matches".
- [x] **ClaML modifiers (GPT P1-04).** Parse root-level `Modifier`, keep the
      `ModifierClass@modifier` link and `ModifiedBy` on classes. Done when
      a synthetic document exposes every relationship and the nested form
      still parses.

### P2 — hardening

- [x] **Checked arithmetic (GPT P2-02, spec RCA-ENF-1).** Add the workspace
      `[lints]` policy from `spec/rust-checked-arithmetic`, make the ClaML
      depth and TSV line counters checked, and fix the TSV I/O error that
      reports line 1 for a failure on line 2.
- [x] **Visible import data loss (GPT P2-01).** Validate the TSV header
      in column order. Each TSV index offers `from_rows_checked` to
      report missing, malformed and duplicate codes. Existing `from_rows`
      constructors still skip unusable codes and keep the last duplicate.
- [x] **Bounded API diagnostics (GPT P2-04).** Cap response-body size while
      reading; keep token-endpoint and API bodies out of `Display`/`Debug`.
- [x] **ClaML document and language handling (GPT P2-05).** Reject a second
      root or malformed trailer; `preferred_label` searches every preferred
      rubric (overlaps the FerroTERM ClaML language task below).
- [x] **ICHI sections (GPT P2-06).** Name the edition in the spec and add the
      fourth section, health-related behaviours (chapter 28).
- [x] **MSRV job proves its compiler (GPT P2-03).** CI now runs
      `cargo +1.98 check --workspace --all-targets --all-features --locked`
      after logging `rustc +1.98 -Vv`.

### P3 — project hygiene (accepted from the Mistral list)

- [x] `SECURITY.md` pointing to GitHub private vulnerability reporting
      (already enabled on the repository).
- [x] Criterion benchmarks for code parsing (`make test-benchmarks`).
- [x] Pull requests run `cargo semver-checks` for all seven crates and
      all features against the base commit.
- [x] Six nightly [fuzz targets](fuzz/README.md) for the four code
      parsers and two export formats in a separate workspace. Each
      completed 10,000 local iterations with overflow checks enabled.
- [x] Repository topics (`who`, `icd`, `icd-11`, `icf`, `ichi`,
      `health-informatics`, `rust`) — applied on GitHub.
- [x] Optional docs site (GitHub Pages) linking the crates' docs.rs pages,
      `TUTORIAL.md`, `FAQ.md`, and built workspace API docs (`docs/` +
      `.github/workflows/pages.yml`).

Already in place, so not added: MSRV and `--no-default-features` CI jobs,
committed `Cargo.lock`, `clippy.toml`, `cargo audit`/`cargo deny`,
`proptest` round trips, `Display` on every error, coverage
(`cargo-llvm-cov`), folded integration tests. Declined: social media,
newsletter, videos, talks, WHO outreach and other promotion (not
engineering work for this repository); real WHO export samples as fixtures
(violates the licensing constraint); `nom`/`lexgen` parsers (contradicts
the zero-dependency grammar policy); unchecked constructors; formal
verification and `loom` (no shared mutable state beyond one `Mutex`).

## Audit retest (2026-12-31)

Findings A1–A48 of the earlier audits, checked again against `050bc3b`. Two
were still partly open.

- [x] A14: the release workflow attests build provenance for the binaries it
      uploads. It had been left out of AUD-14.
- [x] A45: `specs/architecture.md` no longer says that every public item has a
      rustdoc example.
- [x] `gh attestation verify` passes on the six platform archives, both
      `.deb` packages, the shell installer and one `cargo-dist` archive of
      `who-fic-cli` 0.6.1.

## who-fic-icd-api 0.8.1 (2027-01-01)

- [x] Published `who-fic-icd-api` `0.8.1` from `a1294cd` (pull request 3):
      `IcdApiError::Http` no longer carries the request URL (audit A55). It
      waited for `who-fic-icd` `0.10.0` to pass the two-day minimum age, with
      no override. Tagged `who-fic-icd-api-v0.8.1` on all three remotes. The
      downloaded package matches the checksum in the crates.io index.

## who-fic-cli 0.6.1 (2027-01-01)

- [x] `who-fic` with no arguments prints the help and exits 0.
- [x] Published `who-fic-cli` `0.6.1` from `f564398` and tagged
      `who-fic-cli-v0.6.1`. The release run `53173856397` built the binaries,
      packages and installers with build provenance.
- [x] Homebrew formula and tap, signed APT metadata and the Scoop manifest
      point at 0.6.1. Pushed 0.6.1 to Chocolatey.
- [ ] Run `brew upgrade who-fic && brew test who-fic`; the release session
      could not write to `/opt/homebrew`.
- [ ] [winget pull request 517201](https://github.com/microsoft/winget-pkgs/pull/517201)
      now holds 0.6.1 and awaits Microsoft. Pull request 515247 is closed.

## Backlog / future subcrates (not scheduled)

- [ ] Semantic cluster validation for ICD-11 postcoordination (needs WHO data).
      The examples now accept a caller-selected MMS release. Offline
      validation still needs release-matched rules.
- [ ] Split `who-fic-icd` into `who-fic-icd-10` / `who-fic-icd-11` if the
      revisions grow enough to justify it. Reviewed December 28 and deferred.
      `cargo tree -e normal` shows no default dependencies, and each loader
      feature pulls in only its own parser. The CLI, fake generator and API
      client all use both revisions.

### Code follow-ups surfaced by the Phase 16 audit (not scheduled)

The three concrete defects the audit found shipped in Phase 17.
The follow-ups below cover optional API and documentation improvements.

- [x] Canonical-string serde impls for `Cluster`/`ClusterStem` —
      implemented under `who-fic-icd`'s optional `serde` feature (and
      tested through the `who-fic` umbrella).
- [x] Runnable rustdoc examples for all six `Icd11ClassEntry` accessors.

### FerroTERM follow-ups

Unscheduled, in recommended order. [Research and rationale](spec/lessons/ferrohealth/index.md)

- [x] Specify an explicit local-deployment constructor in `specs/who-fic-icd-api.md`
      and update the client boundary in `specs/architecture.md`. Verify a local
      lookup preserves the canonical WHO ID, sends the version and language
      headers, and makes zero OAuth2 requests. Exercise hosted token reuse too.
- [x] Search all preferred ClaML rubrics for the requested language and add a
      language-selecting ICD-10 index constructor. Specify the missing-title
      policy and test split rubrics, a French-only class, an absent language
      and the existing English default.
- [x] Add [`inspect_compact`](who-fic-icd/examples/inspect_compact.rs)
      to count compact candidates and direct category links offline.
      Synthetic cases include a forward reference, an unrelated morphology
      class, duplicate links, a cycle and a missing category.
- [ ] Check a supported, caller-supplied ICD-10 export for compact subcategories.
      Record the edition and outcome. If present, specify and test ancestry-based
      conversion using synthetic classes, including an unrelated morphology
      code, a malformed parent graph and a collision with a dotted code.
- [x] Exercise the existing ICD-11 cluster backlog item with a parsed multi-stem
      cluster and a named MMS release. Verify encoded separators, decoded axes
      and an API rejection with wiremock. Record which release data an offline
      validator would need before proposing one.
- [x] Allow an explicit MMS release in both ICD-API examples. Verify
      lookup by bare code, single stem with extensions and multi-stem
      cluster. Follow numeric Foundation IDs only, including residual
      references, and stop after one level of parents.
- [x] Round 3 polish & verification: enable `docs.rs` `doc_cfg` metadata across
      `who-fic`/`who-fic-icd`/`who-fic-icf`/`who-fic-ichi`, implement
      `AsRef<str>` across code types plus `Classification::try_from`/`AsRef<str>`,
      add `IcdApiClient::code_info_cluster` / `#[must_use]` / redacted `Debug`
      + concurrent token-fetch coalescing test, gate umbrella serde integration
      tests per feature (`cargo hack check -p who-fic --feature-powerset --all-targets`),
      expand ICD-11/ICF proptests, strengthen `fuzz/` structural invariants, and
      refresh `.github/` templates.
- [x] Round 4 polish & verification: invariant-preserving `serde` on ICF
      qualifier payloads, uniform `*Index::contains`, `ExtensionCode::chapter` /
      `From<Icd11Code> for Cluster` / `IntoIterator for &Cluster`, runnable
      rustdoc doctests across all public items, `WHO_ICD_API_BASE_URL` local-mode
      & residual-URI support in API CLI examples, CI `#![warn(missing_docs)]` check,
      tightened `deny.toml` (`all-features = true`, `openssl` bans, unknown
      sources denied), and `index`/`serde` benchmarks.
- [x] Round 5 polish & CI/docs improvements:
      applied GitHub repository topics, added
      `docs/` + `.github/workflows/pages.yml` GitHub Pages site, replaced
      `rustsec/audit-check@v2` with `taiki-e/install-action@cargo-audit` +
      `cargo audit --deny warnings` to clear the Node.js 20 warning, added
      owned `IntoIterator` on all four `*Index` types and `Cluster`,
      `as_str()`/`AsRef<str>`/`Display` on `Icd10Chapter` and
      `Icd11Chapter`, `IcfCode::ancestors()`, `Section`/`Axis` `Ord` +
      `Axis::as_str`/`AsRef<str>` + `IchiParseError::axis()`, and
      `IcdApiError::status()`.

## Handoff from Claude (2026-12-28)

- [x] Prepare `who-fic-cli` 0.6.0 for the release-profile fix (`9b46f5e`)
      and the public `CliError` additions since 0.5.0. Verify the packaged
      manifest and run a locked local install with `--version`, `check` and `fake`.
- [x] On December 29, `cargo publish --locked --dry-run -p who-fic-cli`
      passed in a temporary copy after `who-fic-fake` 0.4.0 reached the
      two-day minimum age. Confirmed the archive's registry lockfile,
      sources, licenses and release profile. All 28 tests and doctests
      passed from the unpacked crate. An offline locked install compiled
      with overflow checks and passed version, validation and fake-data checks.
- [x] Repeat the locked CLI publish dry run on clean commit `28de2ec`.
      Cargo verified the package and the archive recorded that Git revision.
- [x] Publish `who-fic-cli` 0.6.0 and distribute the binaries following
      [the release process](AGENTS/release.md). Repeat the locked dry run
      on the clean release commit before publishing.
- [x] Investigate scheduled run `52314947817` (`503ad04`). The [December 28
      review](#december-28-regression-review) records the host-target fix
      and the pending hosted check.
- [x] Keep `apt-package` parked. Its unique commit `b29c2f2` predates
      the verified APT implementation on `main`.

## Handoff from Codex (2026-12-29)

Local `main` includes the CLI 0.6.0 release preparation, Unix archive
and Debian CPU checks, and the [ClaML fixes](#december-29-claml-parser-review).
No push, tag or publication occurred. The [release checks](#december-29-release-checks)
include clean amd64 and arm64 APT installs and rejection of a mislabeled
package with valid test signatures and checksums.

All three workspace test configurations passed (714 all features, 552
without defaults, 562 default). Line coverage was 99.39%. Clippy, rustdoc,
feature combinations, Serde forwarding, semver checks, dependency checks
and the locked fuzz build passed.

### Next steps

1. ~~Investigate intermittent Nextest `LEAK` warnings with
   `cargo nextest run --profile smoke --workspace --lib --status-level pass`.~~
   **Resolved (2026-12-29):** The cause was the interactive shell exporting
   `CARGO_TARGET_AARCH64_APPLE_DARWIN_RUNNER="kache test-runner"` when
   running `cargo nextest` directly outside `bin/ci-local` (which unsets
   `kache` runners in clean-room mode). Nextest launches `who-fic-claml`
   first (`1/248`..`25/248`), wrapping each of the 248 unit tests in
   `kache test-runner` (~150–240 ms/test vs ~10 ms/test direct); under
   parallel cold-start contention `kache test-runner`'s background helper
   can hold inherited stdio pipes past nextest's 100 ms `leak-timeout`.
   `who-fic-claml` tests are purely synchronous in-memory checks with no
   subprocesses or threads. Run via `bin/ci-local` or unset
   `CARGO_TARGET_*_RUNNER` for clean-room nextest runs.
2. The scheduled fuzz task is closed: run `52697689966` passed on
   2026-12-30 with all six targets on the host triple.
3. When ready to release, repeat `cargo publish --locked --dry-run -p who-fic-cli`
   on the clean release commit and follow [AGENTS/release.md](AGENTS/release.md).
   The winget 0.5.0 submission remains separate.
4. Resume the [FerroTERM follow-ups](#ferroterm-follow-ups) when a supported
   ICD-10 export is available. Record the edition and aggregate findings
   from `inspect_compact` and keep the export out of Git.

### December 29 follow-up review and MSRV N-2 update

- [x] Bounded `bin/test-release-scripts`'s `gpg-agent` probe with a 5-second
      timeout so sandboxed environments fall back promptly to the built-in
      test shim instead of hanging while keeping real `gpg`/`gpgv` checks
      against `docs/apt/`.
- [x] Enforced archive path-traversal and member-type safety across
      `bin/prepare-deb`, `bin/verify-unix-archive`, and
      `bin/verify-windows-archive` (with specs and offline regression tests).
- [x] Aligned `who-fic-icd-api/examples/common/mod.rs` base URL validation
      with `IcdApiClient`'s `parse_endpoint` (rejecting WHATWG-repaired
      forms, backslashes, whitespace/control chars, and >8 KiB serialized
      URLs before building a client).
- [x] Updated workspace MSRV to `1.99` (N-2 of stable `1.101.0`) and
      `rust-toolchain.toml` to `1.101.0` across manifests, CI, `bin/update-dist`,
      specs, docs, `llms.*`, and skills, and verified `make ci-minimum-supported-rust-version`
      on Rust `1.99` and `1.100`.
- [x] Published all ten crates together (`cargo publish --workspace --locked`)
      from commit `bc03df4`: `who-fic` / `who-fic-core` / `who-fic-icd` /
      `who-fic-icf` / `who-fic-ichi` `0.10.0`, `who-fic-linearization` `0.6.0`,
      `who-fic-claml` `0.7.0`, `who-fic-icd-api` `0.8.0`, `who-fic-fake`
      `0.5.0`, and `who-fic-cli` `0.6.0`, verified via `cargo info` from
      `/tmp`.
- [x] Tagged all ten releases on `bc03df4` and pushed `main` and all ten tags
      to all three mirrors (GitHub, GitLab, Codefloe). Verified hosted `CI`
      (run `52608091595`), `Pages` (run `52608091625`), and `Release binaries`
      for `who-fic-cli-v0.6.0` (run `52611991212`: all 6 platform binaries,
      both `.deb` pairs, and all 16 `cargo-dist` assets).
- [x] Built and uploaded all four `0.6.0` Homebrew bottles (`bin/update-formula 0.6.0`),
      updated `Formula/who-fic.rb` in both this repository and
      `who-fic-rust/homebrew-tap`, and generated `0.6.0` winget manifests in
      `target/winget/manifests/w/who-fic-rust/who-fic/0.6.0`.
- [x] Run `bin/update-apt 0.6.0` interactively in a terminal with GPG
      pinentry to sign `docs/apt/` with `82BF111F447042D14B08AF68D2724C1A0E3153FD`,
      then commit and push `docs/apt/` so `Pages` deploys `/apt` for `0.6.0`.
- [x] Submitted `0.6.0` winget manifests in pull request 517201; 0.6.1
      replaced them (see below).
- [ ] Peel annotated tags (`^{commit}`) in `.githooks/pre-push` so pushing
      multiple release tags pointing to the same commit reuses the single
      cached smoke stamp instead of re-running per tag object SHA.
- [x] Windows Chocolatey (`choco`) packaging and publishing: `bin/choco-package`,
      `bin/verify-choco`, `bin/publish-choco`, `.github/workflows/release.yml`
      `choco` job (pack, verify, `choco install`/`who-fic`/`choco uninstall`
      smoke test, GitHub `.nupkg` + `.sha256` attachment, and CCR push when
      `CHOCOLATEY_API_KEY` is configured), offline tests in
      `bin/test-release-scripts`, and specs/docs updates.
- [x] Configured the `CHOCOLATEY_API_KEY` repository secret and pushed
      `who-fic` 0.6.0 to `community.chocolatey.org` on 2026-12-30 (release
      run `52794106144`).
- [ ] Chocolatey 0.6.0 is under moderation (checked 2026-12-31). Once it is
      approved, remove the "not in Chocolatey's community repository yet"
      notes (`AGENTS/release.md`).
- [x] Windows Scoop packaging and publishing: in-repo Scoop bucket manifest
      `bucket/who-fic.json` (0.6.0), `bin/update-scoop`, `bin/verify-scoop`,
      `bin/publish-scoop`, `.github/workflows/release.yml` `scoop` job
      (generate, verify, PowerShell download/SHA-256/extract/run test, GitHub
      `who-fic.json` + `.sha256` attachment, and optional external bucket sync),
      `bin/ci-changes` + `bin/ci-local` integration, offline tests in
      `bin/test-release-scripts` and `bin/test-ci-local`, and specs/docs updates.
