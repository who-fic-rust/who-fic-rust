---
name: who-fic-rust-maintainer-skill
description: Maintain the who-fic-rust Cargo workspace (who-fic, who-fic-icd, who-fic-icf, who-fic-ichi, who-fic-linearization, who-fic-claml, who-fic-icd-api) - the WHO content licensing constraint, spec-driven workflow (specs/), the exact CI check list, lockstep vs independent versioning, dependency-ordered crates.io publishing, and recorded lessons. Use when changing code, specs or docs here, reviewing, or releasing. For using the crates, see who-fic-rust-skill.
---

# who-fic-rust-maintainer-skill - changing this repository

Canonical: `AGENTS.md` (read first), then `AGENTS/lessons.md` before multi-crate changes, `AGENTS/testing.md`, `AGENTS/release.md`.
There is no `CLAUDE.md`; `AGENTS.md` is the entry point. `llms.txt` / `llms.json` summarize the project for AI tools.

## The hard constraint

WHO owns classification content (titles, definitions, tabular lists). **Never vendor or embed it**: only syntax/structure/validation,
small factual example codes (`A00`, `b280`, `KAB.DB.AD`), and parsers for files the user supplies themselves. See "Licensing constraint"
in `specs/architecture.md`.

## Spec-driven

Two spec locations: `specs/` (`index.md`, `architecture.md`, one file per crate such as `who-fic-icd.md`) is the authoritative behavior spec;
`spec/` (`index.md`, `licenses/`, `rust-checked-arithmetic/`, `post-quantum-cryptography/`, `lessons/`, `tests/optimizations/`) is repository policy. Check the spec before implementing; update it with the code; after
implementing, verify signatures, error variants, feature names and examples still match. A new crate gets `specs/<crate>.md` first and an entry in
`specs/index.md`. `plan.md` (goals, phases) and `tasks.md` (shipped and queued, "Published" sections) are updated alongside.

## Layout

Virtual workspace (`Cargo.toml`, resolver 3, edition 2024, `rust-version` 1.99, toolchain pinned 1.101.0 in `rust-toolchain.toml`), crates are top-level dirs:
`who-fic`, `who-fic-icd`, `who-fic-icf`, `who-fic-ichi`, `who-fic-linearization`, `who-fic-claml`, `who-fic-icd-api`, `who-fic-core` (shared logic; `who-fic` only re-exports), `who-fic-fake`, `who-fic-cli` (binary `who-fic`). Also `fuzz/` (unpublished nightly fuzz workspace), `docs/` + `.github/workflows/pages.yml` (GitHub Pages docs site with Schema.org JSON-LD), `bin/`
(`ci-local`, `ci-changes`, `test-ci-local`, `install-hooks`, `test-benchmarks`, `test-coverage`, `make-ci-minimum-supported-rust-version`, `build-deb`, `build-apt-repo`, `verify-apt-repo`, `update-apt`, `assemble-apt-pages`, `test-deb`, `update-dist`, `publish-dist`, `winget-manifests`, `choco-package`, `verify-choco`, `publish-choco`, `update-scoop`, `verify-scoop`, `publish-scoop`), `Makefile` (targets: `smoke`, `test-changed`, `ci-fast`, `test-ci-local`, `install-hooks`, `ci-minimum-supported-rust-version`, `test-benchmarks`, `test-coverage`), `.cargo/mutants.toml`, `deny.toml`, `clippy.toml`,
`.config/nextest.toml`, `.github/workflows/ci.yml`. Lockstep version = `[workspace.package].version` (who-fic, -core, -icd, -icf, -ichi; see `Cargo.toml`, with matching
`[workspace.dependencies]` constraints); the other five crates carry their own `version`.

## Conventions

Every code type: `FromStr`/`Display`/`TryFrom`/`as_str`/ordering, constructed only via parsing (`specs/architecture.md` "Code-type conventions").
Every data-loading `*Index`: `BTreeMap`-backed, entries carry their own code, ascending `iter()`/`IntoIterator` ("Data-loading index conventions").
`#![warn(missing_docs)]` in each `lib.rs` (fails CI under `-D warnings`). Each crate has a README with badges and an `examples/readme.rs` mirroring it
(explicit `[[example]] name` to avoid cross-crate collisions). Each crate dir carries its own `LICENSE-MIT` / `LICENSE-APACHE` for packaging; full set of seven
licenses in root `LICENSES/`. No new dependency without a crate-specific reason.

## Commands (exactly what CI runs; run the whole-workspace form, not a per-crate approximation)

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
cargo test --workspace --no-default-features
cargo test --workspace
RUSTDOCFLAGS="-D warnings" cargo doc --workspace --all-features --no-deps
cargo hack check -p who-fic --feature-powerset --exclude-features full --group-features icd-api,fake,cli --all-targets
cargo hack check -p who-fic --each-feature --all-targets
cargo hack check -p who-fic-core --feature-powerset --all-targets
cargo audit && cargo deny check
cargo semver-checks check-release --workspace --all-features --baseline-rev HEAD
cargo nextest run --workspace --all-features && cargo test --workspace --doc   # optional faster loop; keep the cargo test gate
make ci-minimum-supported-rust-version ; make test-coverage ; make test-benchmarks
```

`cargo build -p X --no-default-features` is NOT the same as `cargo test --workspace --no-default-features` (the latter also builds examples and tests);
CI once failed silently for several commits because only the former was run.

## Release (AGENTS/release.md)

Prereqs: maintainer's `cargo login`, clean tree (never `--allow-dirty`), `gh auth status`. Choose bumps by track (pre-1.0: breaking = minor bump) and verify with
`cargo semver-checks check-release -p <crate> --baseline-version <last>` first. Publish every crate with an unpublished version in one
`cargo publish --locked -p ... -p ...` command (dry-run the same selection first): Cargo orders them, and the two-day minimum publish age then does not
apply between siblings. Separate commands force a two-day wait. Afterwards confirm with `cargo info <crate>` run outside the workspace, record in
`tasks.md`/`CHANGELOG.md`, `git push origin main` (origin pushes to GitHub, GitLab and Codefloe), then confirm CI green with `gh run list/view --repo who-fic-rust/who-fic-rust`.

## Pitfalls

- Harmonize shared shapes across crates (four independently built `Index` types once drifted; see `AGENTS/lessons.md`).
- Per-crate README install snippets drift from the workspace version; check every `who-fic*/README.md` and `TUTORIAL.md` when bumping a minor version.
- Do not claim CI green from local runs; read the actual run.
- TLS in `who-fic-icd-api` is rustls + `aws-lc-rs` with `prefer-post-quantum`; `deny.toml` bans `ring` (`spec/post-quantum-cryptography`).
- Dependency versions must be two days old (cargo `global-min-publish-age`); lower a requirement instead of overriding when `cargo update` refuses.
- External audits land in `docs/audits/`; assess them into `tasks.md` in priority order, then delete them.
- Other sessions share the checkout and leave uncommitted work; branch before editing, no bare stash.
