# Test and local CI optimizations

This specification defines the fast local verification loop, change classification, pre-push hook deduplication, and what stays deferred to GitHub Actions CI.

## Goals

1. Keep the default local check (`bin/ci-local --smoke` / `make smoke`) fast, cheap-first, and fail-fast without weakening any CI guard (`-D warnings`, `overflow-checks = true`, `retries = 0`, `arithmetic_side_effects = "deny"`, `missing_docs`, or `RCA-ENF-5`).
2. Skip Cargo completely (`0` Cargo invocations) when only documentation or non-Rust files changed (`bin/ci-local --changed`).
3. Deduplicate pre-push checks across the three configured `origin` push mirrors (`GitHub`, `GitLab`, `Codefloe`) using a local git-dir stamp.
4. Keep clean-room local runs by unsetting `RUSTC_WRAPPER` and `kache` test-runner environment variables and exporting empty `CARGO_BUILD_RUSTC_WRAPPER=""` and `CARGO_BUILD_RUSTC_WORKSPACE_WRAPPER=""` (overriding file-based Cargo config `rustc-wrapper` settings) unless `CI_KEEP_CACHE=1` is explicitly set.

## Components

### Nextest profiles (`.config/nextest.toml`)

- `[profile.default]`: explicitly sets `retries = 0`, `fail-fast = false`, `slow-timeout = { period = "60s" }`, `status-level = "pass"`, `final-status-level = "slow"`.
- `[profile.ci]`: `retries = 0`, `fail-fast = false`, `slow-timeout = { period = "60s" }`.
- `[profile.smoke]`: `retries = 0`, `fail-fast = true`, `slow-timeout = { period = "60s" }`, `status-level = "fail"`, `final-status-level = "slow"`.

`retries = 0` is mandatory across every profile so flaky tests are never masked. Existing workspace compiler profiles in `Cargo.toml` (`debug = "line-tables-only"`, `[profile.release] overflow-checks = true`, `[profile.mutants]`, and `[workspace.lints.clippy]`) remain unchanged.

### Change classifier (`bin/ci-changes`)

POSIX `sh` script supporting `--stdin`, `--base REF`, working-tree + untracked discovery, and `--format=env|human`.

- Reads `cargo metadata --no-deps --format-version=1` (with an exact static dependency-map fallback across all 10 workspace crates: `who-fic`, `who-fic-core`, `who-fic-cli`, `who-fic-fake`, `who-fic-claml`, `who-fic-icd`, `who-fic-icd-api`, `who-fic-icf`, `who-fic-ichi`, `who-fic-linearization`, plus `fuzz/`).
- Sets `fuzz=true` for a non-documentation change in `fuzz/`, in a crate that `fuzz/` builds (`who-fic-icd`, `who-fic-icf`, `who-fic-ichi`, `who-fic-claml`, `who-fic-linearization`), or in a file that affects every crate.
- Outputs `rust`, `crates` (`all`, `-p <crate>...` reverse-dependent closure, or empty), `fuzz`, `docs`, `scripts`, and `ci`.
- A failed `git` command (for example a base ref that does not resolve) exits 2; it is never read as "no changes". Renames are listed as a removal and an addition, so both sides are scoped.
- Docs-only changes (`*.md`, `spec/`, `specs/`, `docs/`, `AGENTS/`, `skills/`, `LICENSES/`, `LICENSE*`, `llms.txt`, `llms.json`) set `rust=false` and trigger zero Cargo invocations. Markdown takes priority even inside `fuzz/`, `.github/` and `bin/`. Paths are literal, including non-ASCII names and shell pattern characters.
- Reverse-dependent closures (every one includes `who-fic`, which depends on every crate):
  - `who-fic` scopes only to itself; `who-fic-core`, `who-fic-cli` and `who-fic-icd-api` add nothing else but `who-fic`.
  - `who-fic-fake` adds `who-fic-cli`.
  - `who-fic-icf` and `who-fic-ichi` add `who-fic-core`, `who-fic-fake` and `who-fic-cli`.
  - `who-fic-icd` adds those three and `who-fic-icd-api`.
  - `who-fic-claml` adds `who-fic-icd` and its set.
  - `who-fic-linearization` adds `who-fic-icd`, `who-fic-icf`, `who-fic-ichi` and their sets.

### Local CI runner (`bin/ci-local`)

POSIX `sh` script with four modes (`--smoke` default, `--changed [BASE]`, `--fast`, `--full`), `--list`, `--keep-going`, `CARGO_NEXTEST=0` fallback, and clean-room `kache`/wrapper sanitization (unless `CI_KEEP_CACHE=1`).

- **`--smoke`** (default, cheap-first fail-fast):
  1. Fast doc/link checks (relative Markdown links, `llms.json` syntax, `docs/index.html` Schema.org JSON-LD, `docs/apt` metadata verification when present, `bin/check-doc-claims` (the JSON-LD `hasPart` versions match the crate manifests, every PowerShell installer command has a nearby note that it does not verify checksums, and pages offering APT say which version it serves while `docs/apt` differs from `bucket/who-fic.json`), no literal dot-local hostnames, spec size guard). Each failed check sets a failing exit status, even under `--keep-going`.
     Skip `.git/` and `target/` before descending into directories.
  2. `bin/test-ci-local` self-tests (skipped when `CI_SKIP_SELF_TEST=1` to avoid recursion).
  3. Policy checks (`RCA-ENF-5` unchecked arithmetic grep including untracked source and example files, `bin/check-crypto-inventory`, and `#![warn(missing_docs)]` in every `who-fic*/src/lib.rs`).
  4. `cargo fmt --all -- --check`.
  5. Single-pass default-features `cargo clippy --workspace --all-targets -- -D warnings`.
  6. `cargo nextest run --profile smoke --workspace --lib` (or `cargo test --workspace --lib` when `CARGO_NEXTEST=0` or `cargo-nextest` is absent).
- **`--changed [BASE]`**: runs `bin/ci-changes` (falling back to `@{upstream}..HEAD` when working tree is clean and upstream exists) and scopes clippy + lib unit tests to the reverse-dependent closure. A failed status check or classifier stops the run.
  - Script and CI changes run the self-tests. When `rust=false`, use `bin/test-ci-local --no-cargo` to exercise the static classifier, local hook, documentation, toolchain and inventory fixtures without calling Cargo.
  - When `fuzz=true`, check the separate fuzz workspace with `cargo check --manifest-path fuzz/Cargo.toml --locked`. This is the only Cargo command for fuzz-only changes. When both `rust` and `fuzz` are false, there are zero Cargo invocations.
- **`--fast`**: upgrades to `--all-features` clippy, all three CI test feature matrices (`--all-features`, `--no-default-features`, default) including integration tests and doctests, and `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --all-features --no-deps`.
- **`--full`**: runs `--fast` plus `bin/test-serde-forwarding`, the `cargo hack` feature checks (`specs/architecture.md`, "CI"), `cargo deny check`, `cargo audit --deny warnings --no-fetch` (when local advisory DB exists), `cargo check --manifest-path fuzz/Cargo.toml --locked`, and `cargo bench --workspace --all-features -- --test`. A missing `cargo-hack`, `cargo-deny`, `cargo-audit` or advisory database is reported, the remaining checks run, and the exit status is nonzero. `CI_ALLOW_MISSING_TOOLS=1` allows the omission.

### Git pre-push hook (`.githooks/pre-push` and `bin/install-hooks`)

- `bin/install-hooks` sets `git config core.hooksPath .githooks` and ensures executable bits on all hook/CI scripts.
- `.githooks/pre-push` caches a passing run in `$(git rev-parse --git-dir)/ci-local-pre-push.stamp` keyed by mode, effective command and range, pushed ref/SHA pairs, `HEAD`, clean state, and isolation flag. Caching applies only when the working tree is clean (`git status --porcelain --untracked-files=normal` is empty even when Git normally hides untracked files) or when checking an isolated commit tree. A run of the current checkout with a dirty tree never reads or writes a cached pass. When a pushed non-zero `local_sha` differs from `HEAD`, or the working tree is dirty, the hook checks each distinct pushed `local_sha` in a temporary detached `git worktree` (removed on exit) instead of the current checkout, so uncommitted and untracked files never decide the result of a push. Those runs keep build output in `target/pre-push` unless `CARGO_TARGET_DIR` is set. The hook clears Git's repository environment variables, which Git sets for hooks in a linked worktree. Mirrors that need the same checks share one run.
- In `changed` mode the hook passes the pushed range only when exactly one ref is updated and the clone has the remote's commit; a new branch, several refs or an unknown remote commit run `--smoke`.
- Environment controls:
  - `CI_PRE_PUSH_MODE=smoke|changed|fast|full|off` (default `smoke`)
  - `CI_PRE_PUSH_NO_CACHE=1` (bypass stamp)
  - `CI_PRE_PUSH_DRY_RUN=1` (print planned command without executing)

### Compiler selection

`bin/make-ci-minimum-supported-rust-version` reads the root manifest's
`rust-version` and checks that minor and the next one with rustup. Failure
to locate a workspace or verify its compiler stops the check. The wrapper
fixture in `bin/test-ci-local` isolates the test runner from host settings
and checks both the default and `CI_KEEP_CACHE=1` explicitly.

### Self-tests (`bin/test-ci-local`)

Verifies `bin/ci-changes` (leaf vs core crate reverse-dependent closure, docs-only, fuzz-only, crates that `fuzz/` builds, root `Cargo.toml`), `bin/ci-local --list` and `CARGO_NEXTEST=0` fallback, docs-only zero-Cargo skip in an isolated temp repository with a sentinel `cargo` shim, rejection of an unknown base ref, scoping of renames, the hook's range fallback, failures of JSON and JSON-LD validation, and multi-mirror `.githooks/pre-push` stamp deduplication for equivalent ranges only in an isolated multi-pushurl temp repository. The default suite also checks the live Cargo dependency graph, static closure parity and compiler wrapper isolation. It runs the script-only path with a sentinel to catch accidental Cargo calls. The temporary repositories turn off commit signing, so a locked signing key cannot fail the tests.

## Measured before/after timings

Measured on macOS (`aarch64-apple-darwin`), Rust `1.100.1`, `cargo-nextest 0.9.149`, clean-room environment (`RUSTC_WRAPPER` and `kache` runner unset) using `/usr/bin/time -p`:

| Command | Real (s) | User (s) | Sys (s) | Notes |
| --- | --- | --- | --- | --- |
| `cargo fmt --all --check` (baseline) | 0.11 | 0.07 | 0.02 | Baseline formatting check |
| `cargo clippy --workspace --all-targets --all-features -- -D warnings` (baseline) | 1.92 | 2.76 | 1.09 | Warm workspace check |
| `cargo test --workspace --all-features` (baseline, cold feature test build) | 7.30 | 13.31 | 7.30 | Includes unit, integration, 226 doctests |
| `cargo test --workspace --all-features` (baseline, warm) | 4.25 | 3.52 | 1.12 | Warm rerun |
| `cargo test --workspace --no-default-features` (baseline) | 5.99 | 9.77 | 5.36 | Includes unit, integration, doctests |
| `cargo test --workspace` (baseline, default features) | 4.17 | 3.70 | 1.46 | Includes unit, integration, doctests |
| `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --all-features --no-deps` (baseline) | 0.79 | 1.19 | 0.46 | Workspace rustdoc |
| **Baseline CI-equivalent sum (fmt + clippy + 3 test matrices + doc)** | **20.28** | **30.80** | **15.72** | **17.23 s warm** |
| `bin/test-ci-local` (58 assertions when measured) | 2.24 | 0.97 | 1.07 | Shell + isolated temp git repos |
| `bin/ci-local --smoke` (with `test-ci-local`) | 4.94 | 2.41 | 2.97 | 213 lib tests in 0.142 s nextest |
| `CI_SKIP_SELF_TEST=1 bin/ci-local --smoke` | 2.83 | 1.82 | 2.22 | Pure Cargo + doc/policy smoke loop |
| `bin/ci-local --fast` | 16.59 | 16.70 | 8.72 | Full 3-matrix nextest + doctests + doc |

## Deferred CI matrix

Items intentionally deferred from `--smoke` (default local loop) to `--fast`, `--full`, or GitHub Actions CI (`.github/workflows/ci.yml` and `.github/workflows/pages.yml`):

| Check | `--smoke` | `--changed` | `--fast` | `--full` | GitHub Actions CI |
| --- | --- | --- | --- | --- | --- |
| Doc/link/JSON checks, Rust policy checks and `bin/test-ci-local` | Yes | Docs for docs/scripts/ci/rust, Rust policy for rust, self-tests for scripts/ci | Yes | Yes | `fmt` runs `bin/test-ci-local` and `bin/test-release-scripts`, `clippy` runs `RCA-ENF-5` + `missing_docs` |
| `cargo fmt --all -- --check` | Yes | When `rust=true` | Yes | Yes | `fmt` job |
| `cargo clippy` default features `-D warnings` | Yes | Scoped (`$crates`) | Upgraded | Upgraded | — |
| `cargo clippy --all-targets --all-features -- -D warnings` | Deferred | Deferred | Yes | Yes | `clippy` job |
| Unit tests (`--lib` via `nextest --profile smoke`) | Yes | Scoped (`$crates`) | Upgraded | Upgraded | — |
| All-features / no-default-features / default integration + doctests | Deferred | Deferred | Yes | Yes | `test` matrix job |
| `RUSTDOCFLAGS="-D warnings" cargo doc --workspace --all-features --no-deps` | Deferred | Deferred | Yes | Yes | `doc` + `pages.yml` |
| `cargo hack` feature checks | Deferred | Deferred | Deferred | Yes (required) | `feature-powerset` job |
| `cargo deny check` + `cargo audit --deny warnings` | Deferred | Deferred | Deferred | Yes (required, `--no-fetch`) | `deny` + `audit` jobs, and weekly in `scheduled.yml` |
| `fuzz/` check & Criterion bench `--test` | Deferred | Fuzz on `fuzz=true` | Deferred | Yes | `fuzz` job checks `fuzz/`; `scheduled.yml` runs each target for two minutes a week; no bench |
| Line coverage of at least 99% (`bin/test-coverage --check`) | Deferred | Deferred | Deferred | Manual | `coverage` job |
| `cargo +1.99 check --workspace --all-targets --all-features --locked` (MSRV) | Deferred | Deferred | Deferred | Manual (`make ci-minimum-supported-rust-version`) | `msrv` job |
| `cargo semver-checks check-release --workspace --all-features` | Deferred | Deferred | Deferred | Manual | `semver` job (PRs) |
| GitHub Pages build/deploy (`.github/workflows/pages.yml`) | Deferred | Deferred | Deferred | Deferred | `pages` workflow on `main` |
