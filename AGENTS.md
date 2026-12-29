# AGENTS.md

Operational guide for AI coding agents (and humans) working in this
repository. This file is a **guide**; `specs/architecture.md` and the
other `specs/*.md` files are the **authoritative specification** — when
they disagree, the specs win and this file should be corrected to match.

## Specification Driven Development

**`spec/` and `specs/` are both strict sources of truth.**
- `spec/` holds repository-wide policy (`licenses`, `rust-checked-arithmetic`, `post-quantum-cryptography`, `lessons/ferrohealth`).
- `specs/` holds the workspace architecture (`specs/architecture.md`) and authoritative per-crate behavior specifications (`specs/who-fic*.md`).
- Before doing anything, read the relevant policy files inside `spec/` and the matching crate spec in `specs/`.
- Treat all files inside `spec/` and `specs/` as strict requirements. Where any file disagrees with a spec, the spec wins: fix the file, or change the spec on purpose and bring the other files into line in the same commit.
- Do not improvise structure, style, or citation practice.

## What this is

A Cargo workspace implementing the WHO Family of International
Classifications (FIC) for Rust: ten published crates covering ICD-10,
ICD-11, ICF, and ICHI code parsing/validation, two shared parsers for
WHO's export formats, an async client for WHO's live ICD-API, fake data,
and the `who-fic` command. Full context: [plan.md](plan.md) (goals, design principles, phase history),
[tasks.md](tasks.md) (what's shipped, what's queued), [specs/](specs/index.md)
(the specification, one file per crate plus a cross-cutting
`architecture.md`).

**Read `specs/architecture.md` before making any non-trivial change.** It
covers the code-type conventions, error shape, data-loading index
conventions, dependency policy, and — most important — the licensing
constraint below.

## The licensing constraint (read this first)

WHO owns the copyright on classification *content*: code titles,
definitions, inclusion/exclusion notes, the complete tabular lists. **This
repository must never vendor or embed that content.** What's in scope:
code syntax/structure/validation, small individual codes as factual
examples in docs/tests (already done throughout — `A00`, `b280`,
`KAB.DB.AD`, etc. are fine), and parsers for formats the *user* supplies
their own WHO-obtained file/credentials for. If a change would require
bundling WHO's actual data (full code lists, titles, descriptions), it
does not belong in this repository — see `specs/architecture.md`'s
"Licensing constraint" section.

## Spec-driven workflow

The workflow this repository follows, and that you should follow:

1. **Before implementing**, check both repository-wide policy in `spec/` and
   the crate behavior in `specs/*.md`. If `specs/*.md` doesn't cover the
   behavior, or the change diverges from what's written, update the spec first
   (or alongside the implementation) — don't let code and spec drift.
2. **After implementing**, verify the spec still matches reality exactly:
   method signatures, error variants, feature names, examples. A spec
   that describes an API the code doesn't have (or vice versa) is worse
   than no spec — the whole point is that an agent (or human) can trust
   `specs/*.md` without re-reading every implementation file.
3. **When adding a new crate**, write its `specs/<crate-name>.md` first
   (see the existing ones for the expected shape: syntax grammar, types,
   errors, `serde`, tests), then implement to match it, then add it to
   `specs/index.md`'s spec map.
4. **This has already gone wrong once** — see `AGENTS/lessons.md` for the
   concrete case (four data-loading `Index` types built independently by
   different agents drifted from each other because no single agent had
   read all four; harmonized in Phase 11, now documented once in
   `specs/architecture.md` instead of four times).

## Build, test, lint

Exactly what CI runs (`.github/workflows/ci.yml`) — run the same commands
before considering work done:

```sh
cargo fmt --all --check
bin/test-ci-local
bin/test-release-scripts     # installs/uses cargo-dist when checking dist-workspace.toml
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
cargo test --workspace --no-default-features
cargo test --workspace                              # default features
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --all-features --no-deps
cargo hack check -p who-fic --feature-powerset --exclude-features full --group-features icd-api,fake,cli --all-targets # cargo install cargo-hack if missing
cargo hack check -p who-fic --each-feature --all-targets
cargo hack check -p who-fic-core --feature-powerset --all-targets
bin/test-serde-forwarding
bin/test-coverage --check                            # at least 99% of lines; cargo install cargo-llvm-cov if missing
cargo check --manifest-path fuzz/Cargo.toml --locked
bin/test-scheduled-fuzz
cargo audit                                          # cargo install cargo-audit if missing
cargo deny check                                     # cargo install cargo-deny if missing
```

Pull requests additionally run (excluding any crate the base commit lacks)
`cargo semver-checks check-release --workspace --all-features --baseline-rev <base-sha>`
against the PR base commit. Use `HEAD` when checking uncommitted changes
against the current checkout.

Faster local runs with cargo-nextest (optional; `.config/nextest.toml`): run
`cargo nextest run --workspace --all-features` (or without `--all-features`,
or with `--no-default-features`), then `cargo test --workspace --doc` because
nextest skips doctests. It does not replace the `cargo test` gate above.
Retries are off (`retries = 0`) across `[profile.default]`, `[profile.ci]`,
and `[profile.smoke]` so a flaky test is never hidden.

For fast local iteration, use `bin/ci-local` (`make smoke`, `make test-changed`,
`make ci-fast`; spec in [`spec/tests/optimizations/index.md`](spec/tests/optimizations/index.md)):
- `bin/ci-local --smoke` (default): doc/link checks, `bin/test-ci-local`, `RCA-ENF-5` + `missing_docs`, `cargo fmt --all -- --check`, single-pass default `cargo clippy`, and `cargo nextest run --profile smoke --workspace --lib` (`CARGO_NEXTEST=0` falls back to `cargo test --lib`).
- `bin/ci-local --changed [BASE]`: classifies changed files via `bin/ci-changes` and scopes checks to the reverse-dependent workspace crate closure (0 Cargo invocations for docs-only changes).
- `bin/ci-local --fast` / `--full`: upgrades to `--all-features` clippy, all 3 CI test feature matrices + doctests, `cargo doc`, and (under `--full`) `cargo-hack`, `cargo-deny`, `cargo-audit`, `fuzz/` check, and bench `--test`.
- `bin/install-hooks`: installs `.githooks/pre-push` with multi-mirror stamp deduplication (`CI_PRE_PUSH_MODE=smoke|changed|fast|full|off`, `CI_PRE_PUSH_NO_CACHE=1`, `CI_PRE_PUSH_DRY_RUN=1`).

**Gotcha, learned the hard way**: `cargo build -p <crate> --no-default-features`
(lib only) is *not* the same check as `cargo test --workspace
--no-default-features` (also compiles examples and tests). CI failed
silently on every push for this repository's first several commits
because local verification only ever ran the former. Always run the exact
`cargo test`/`cargo build` invocation CI runs, for the whole workspace,
not an approximation scoped to the crate you touched.

MSRV is 1.99 (N-2 of the current stable), pinned in the root `Cargo.toml`'s
`[workspace.package]`.

## Architecture at a glance

```
who-fic-rust/ (virtual workspace)
├── who-fic              thin wrapper: re-exports every crate behind features (`full`)
├── who-fic-core         shared logic: Classification, FicError
├── who-fic-icd          ICD-10 + ICD-11 code types (modules: icd10, icd11)
├── who-fic-icf          ICF code types
├── who-fic-ichi         ICHI code types
├── who-fic-linearization  parser: WHO's shared TSV export format (ICD-11/ICF/ICHI)
├── who-fic-claml        parser: ClaML XML (ICD-10)
├── who-fic-icd-api      async client for the live WHO ICD-API
├── who-fic-fake         fake codes and titles (no WHO content)
└── who-fic-cli          the `who-fic` command (clap)
```

- `who-fic`, `who-fic-core`, `who-fic-icd`, `who-fic-icf`, `who-fic-ichi` version together
  (lockstep — see `[workspace.package].version` in the root `Cargo.toml`
  for the current number). `who-fic-linearization`, `who-fic-claml`,
  `who-fic-icd-api`, `who-fic-fake`, `who-fic-cli` version independently (see each crate's own
  `Cargo.toml`).
- `who-fic-icd`/`who-fic-icf`/`who-fic-ichi` optionally depend on
  `who-fic-linearization`/`who-fic-claml` (feature-gated: `claml`,
  `linearization`) to add data-loading `*Index` types. `who-fic-icd-api`
  depends on `who-fic-icd` directly (non-optional) for typed-code
  convenience methods.
- Every classification code type follows the same trait set
  (`FromStr`/`Display`/`TryFrom`/`as_str`/ordering) — see
  `specs/architecture.md`'s "Code-type conventions".
- Every data-loading `*Index` type follows the same shape (`BTreeMap`-backed,
  entries carry their own code, `iter()`/`IntoIterator` in ascending order)
  — see `specs/architecture.md`'s "Data-loading index conventions".

## Security and cryptography

- `who-fic-icd-api` is the only crate that does networking or cryptography.
  TLS is `rustls` with the `aws-lc-rs` provider and `prefer-post-quantum`,
  so TLS 1.3 prefers the hybrid `X25519MLKEM768`
  (`spec/post-quantum-cryptography/index.md`; inventory in
  `specs/architecture.md` "Cryptography"). `deny.toml` bans `ring`; do not
  reintroduce it.
- Vulnerability reports go through GitHub private vulnerability reporting
  (`SECURITY.md`).
- New dependency versions must be at least two days old (the maintainer's
  cargo `global-min-publish-age`). If `cargo update` refuses a too-new or
  yanked version, lower the requirement rather than overriding the policy.

## Benchmarks and coverage

- `make test-benchmarks` (`bin/test-benchmarks`): criterion benches in
  `who-fic/benches/parse.rs`.
- `make test-coverage` (`bin/test-coverage`): `cargo-llvm-cov`, HTML in
  `target/llvm-cov/html/`. `--check` applies the CI floor of 99% of lines.
- `cargo mutants` (`.cargo/mutants.toml`): mutation testing across workspace
  crates.
- `make ci-minimum-supported-rust-version`: check and test on Rust N-2
  (the MSRV) and N-1.

## Deeper topics

- **[AGENTS/release.md](AGENTS/release.md)** — the actual publish
  process: version bumping, dry-run, publishing every crate in
  one command, pushing to three git remotes, verifying CI after.
- **[AGENTS/testing.md](AGENTS/testing.md)** — testing conventions per
  crate kind (pure parsers, format parsers, network clients), the
  `wiremock` pattern for `who-fic-icd-api`, property testing.
- **[AGENTS/lessons.md](AGENTS/lessons.md)** — specific mistakes made and
  caught during this project's development, and what to do differently.
  Read this before large multi-crate changes.

## Repository conventions

- Licensed under any one of seven licenses (`MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only OR OGL-UK-3.0 OR CC-BY-SA-4.0`; see
  `LICENSE.md` and `spec/licenses/index.md`; texts in `LICENSES/`). Copy `LICENSE-MIT`/`LICENSE-APACHE` into
  any new crate directory (crates.io packaging needs them locally, not
  just at the workspace root).
- Every crate has `#![warn(missing_docs)]` in `lib.rs`; combined with
  clippy's `-D warnings`, an undocumented public item fails CI.
- Every crate has a `README.md` with badges (crates.io/docs.rs/CI/license)
  and an `examples/readme.rs` mirroring its README's code sample — keep
  them in sync, and verify the example actually runs
  (`cargo run --example <name> -p <crate> --all-features`) rather than
  trusting that copy-pasted code compiles.
- If a crate's `examples/` directory would produce a target name that
  collides with another crate's (e.g. every crate having `readme.rs`),
  give it an explicit `[[example]] name = "..."` in `Cargo.toml` — see any
  existing crate's `Cargo.toml` for the pattern. This bit CI once already.
- No vendored WHO content, ever (see above). No new dependencies without a
  reason tied to what the crate specifically needs (see
  `specs/architecture.md`'s "Dependencies" section for the two documented
  exceptions and why they're exceptions, not precedent).
