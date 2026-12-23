# Release process

The actual sequence used to ship every version so far, including the
parts that aren't obvious from just reading `Cargo.toml`. Written after
doing this four times in one session: 0.1.0 initial release; 0.2.0 (new
`claml`/`linearization` features) alongside new crates
`who-fic-linearization`/`who-fic-claml` at 0.1.0; `who-fic-icd-api` 0.1.0;
and 0.3.0 (a breaking API change, forced by fixing an inconsistency
introduced across the first two rounds — see `AGENTS/lessons.md`)
alongside `who-fic-linearization`/`who-fic-claml`/`who-fic-icd-api` 0.1.1.
Check `tasks.md`'s "Published" sections for the exact current count and
versions — this number will keep growing and isn't worth keeping literally
current here.

## Prerequisites

- `cargo login` credentials for crates.io (this project's maintainer has
  these configured; an agent should not attempt to obtain its own).
- A clean git tree. `cargo publish` refuses to run against uncommitted
  changes (`--allow-dirty` exists but should not be used — commit first).
- `gh auth status` logged in, for verifying CI after pushing (see below).

## Before touching versions

Run the full check list in `AGENTS.md`'s "Build, test, lint" section
against the whole workspace with `--all-features`. Every crate that
changed needs this to be clean before it's publishable.

## Deciding the version bump

Two independent tracks (see `specs/architecture.md`):

- **Lockstep** (`who-fic`, `who-fic-core`, `who-fic-icd`, `who-fic-icf`,
  `who-fic-ichi`):
  bump `[workspace.package].version` in the root `Cargo.toml` — every
  crate inheriting `version.workspace = true` picks it up automatically.
  Also bump the matching `[workspace.dependencies]` version constraints
  for these crates (each has a line like `who-fic-icd = { version =
  "...", path = "who-fic-icd" }` — update the `version` string to match),
  or the workspace won't resolve.
- **Independent** (`who-fic-linearization`, `who-fic-claml`,
  `who-fic-icd-api`, `who-fic-fake`, `who-fic-cli`): each has its own `version = "..."` set directly in
  its own `Cargo.toml` (not `.workspace = true`), bumped individually.
  Still add/update its entry in root `[workspace.dependencies]` if other
  crates depend on it.

New backward-compatible public API → minor bump (0.1.0 → 0.2.0 is what
happened when Phase 7 added the `claml`/`linearization` features to the
four lockstep crates). Breaking change → *also* a minor bump, since these
are all pre-1.0 crates (0.2.0 → 0.3.0 is what happened in Phase 12, when
Phase 11's `Index` harmonization changed two crates' `iter()` return
type). Verify with `cargo-semver-checks` before deciding the bump, not
after — it's installed (`cargo install cargo-semver-checks` if it isn't):

```sh
cargo semver-checks check-release -p <crate> --baseline-version <last-published-version>
```

For a pre-1.0 crate, a `y` bump (`0.2.0` → `0.3.0`) is itself sufficient
permission for a breaking change — the tool will report "major change,"
skip its detailed lints, and say "no semver update required," which
means *the bump you already chose already covers whatever changed*, not
that nothing changed. Don't take a clean report as license to skip
picking the bump correctly by hand first.

## The chicken-and-egg publish ordering

Before publishing any crates, run `cargo publish --workspace --dry-run --locked`
to verify the complete set of packages together. Cargo 1.100.1 packages and
verifies all workspace crates together in dependency order when published
with `cargo publish --workspace --locked`, whereas separate single-`-p`
rounds resolve sibling crates outside the selection against crates.io and
are subject to the minimum publish age below. Repeat the dry run with the
exact package selection for each round when publishing separately.

Concretely, this means publishing happens in dependency order, waiting
for each publish to actually land before starting the next:

```sh
# Example from the who-fic-linearization/who-fic-claml/who-fic-icd-api round:

# 1. Crates with no unpublished workspace deps first.
cargo publish -p who-fic-linearization
cargo publish -p who-fic-claml
# `cargo publish` (non-dry-run) waits for the crate to become available
# on the index before returning — you can Ctrl-C past that wait, but
# there's no reason to; just let it finish.

# 2. Now who-fic-icd's dry-run will actually resolve, because its
#    optional deps on the two crates above are live.
cargo publish -p who-fic-icd --dry-run
cargo publish -p who-fic-icd

# 3. Repeat for who-fic-icf, who-fic-ichi (each depends on
#    who-fic-linearization, now live).
cargo publish -p who-fic-icf
cargo publish -p who-fic-ichi

# 4. Last: who-fic, which depends on all three classification crates.
cargo publish -p who-fic --dry-run
cargo publish -p who-fic
```

If you try to dry-run a dependent crate before its deps are live, you'll
see: `error: failed to prepare local package for uploading / no matching
package named 'who-fic-X' found / location searched: crates.io index`.
That's not a real problem — it's expected, and means "publish the
dependency first, then retry."

## Minimum publish age blocks same-day dependent publishes

The maintainer's `~/.cargo/config.toml` sets
`[registry] global-min-publish-age = "2 days"`. `cargo publish` verifies
each package against the registry under that policy, so a crate cannot be
published until every sibling version it requires is two days old. This is
why who-fic* 0.5.0 was tagged but never published. A full release therefore
takes up to five rounds, two days apart:

1. `who-fic-linearization`, `who-fic-claml`
2. `who-fic-icd`, `who-fic-icf`, `who-fic-ichi`
3. `who-fic-core`, `who-fic-fake`, `who-fic-icd-api`
4. `who-fic-cli`
5. `who-fic`, which depends on all the others

A round is needed only when a crate requires a version published in an earlier
one. Agents must not override the policy
(`CARGO_RESOLVER_INCOMPATIBLE_PUBLISH_AGE=allow`) or lower sibling
requirements to dodge it; stop and ask the maintainer.

`who-fic-core`, `who-fic-fake` and `who-fic-cli` have not been released.

## After publishing

1. Verify each crate is actually live (dry-run success and even the
   "Published" message aren't 100% proof the index has propagated
   everywhere):

   ```sh
   cd /tmp && cargo info <crate-name>   # run outside the workspace so it
                                         # can't resolve to the local path
   ```

2. Commit any final `tasks.md`/`CHANGELOG.md` updates recording what was
   published, and keep every install-version snippet in sync across
   `who-fic*/README.md`, `TUTORIAL.md`, `FAQ.md`, `docs/index.html`
   (including its Schema.org JSON-LD block), `llms.txt`, `llms.json`,
   `skills/who-fic-rust-skill/SKILL.md`, and
   `.github/ISSUE_TEMPLATE/bug_report.md`.

3. Push to **all four** git remotes (this repo's `origin` is configured
   to push to GitHub, GitLab, Codeberg, and Codefloe in one `git push`):

   ```sh
   git push origin main
   ```

4. Verify CI actually goes green on GitHub — don't assume it will just
   because local checks passed (see `AGENTS/lessons.md` for why this
   assumption failed silently for a long time in this project):

   ```sh
   gh run list --repo who-fic-rust/who-fic-rust --limit 1
   gh run view <run-id> --repo who-fic-rust/who-fic-rust
   # or wait for it:
   gh run watch <run-id> --repo who-fic-rust/who-fic-rust
   ```

## Homebrew formula

To release the command (`specs/who-fic-cli.md`): tag the commit
`who-fic-cli-v<VERSION>` and push the tag, wait for the "Release binaries"
workflow, then point the formula at the new binaries.

```sh
git push origin who-fic-cli-v<VERSION>
gh run watch --repo who-fic-rust/who-fic-rust   # pick "Release binaries"
bin/update-formula <VERSION>
git commit -am "Point the formula at who-fic <VERSION>" && git push origin main
brew update && brew upgrade who-fic && brew test who-fic
```

To build an existing tag again:
`gh workflow run release.yml -f tag=who-fic-cli-v<VERSION>`. It adds the
archives that the release lacks and keeps the others, because the formula and
the winget manifests pin their checksums. To replace an archive, release a new
version.

## winget package

After the "Release binaries" workflow has attached the Windows archives:

```sh
bin/winget-manifests <VERSION>   # prints the directory it wrote
```

Open a pull request that adds that directory, and nothing else, to
`microsoft/winget-pkgs` under the same `manifests/w/...` path. On Windows, check
it first with `winget validate --manifest <DIRECTORY>` and
`winget install --manifest <DIRECTORY>`. Microsoft's bot validates the pull
request and asks first-time contributors to accept a license agreement; only
the maintainer can do that. Once the first pull request is merged, remove the
"not in Microsoft's repository yet" notes from the install directions
(`README.md`, `who-fic-cli/README.md`, `TUTORIAL.md`, `docs/index.html`,
`llms.txt`, `llms.json`, `skills/who-fic-rust-skill/SKILL.md`) and the
"not merged yet" note from `specs/who-fic-cli.md`.

## Licenses in the package

Every crate directory needs its own copy of `LICENSE-MIT`/`LICENSE-APACHE`
(not just at the workspace root; the full seven-license texts live in the root `LICENSES/`) — `cargo package` doesn't reach outside
the crate directory for files by default. New crates must have these
copied in before their first publish, or `cargo publish --dry-run` will
still "succeed" but the published package won't carry them.
