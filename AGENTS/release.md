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

## Publish everything in one command

Name every crate whose current version is not on crates.io yet, and dry-run the
same selection first:

```sh
cargo publish --locked --dry-run -p who-fic-icd -p who-fic-icf -p who-fic   # and so on
cargo publish --locked -p who-fic-icd -p who-fic-icf -p who-fic
```

Use `--workspace` instead of the `-p` list when all ten crates have new
versions. Cargo builds the selected crates against each other, uploads them in
dependency order, and waits for each to reach the index before uploading the
crates that need it.

A crate outside the selection is looked up on crates.io. If its version is not
there, the dry run fails with `no matching package named 'who-fic-X' found`
or a version mismatch: add that crate to the selection.

## Minimum publish age

The maintainer's `~/.cargo/config.toml` sets
`[registry] global-min-publish-age = "2 days"`. It applies to every dependency
that comes from crates.io, including a sibling crate outside the selection. So
publishing the crates in separate commands forces a two-day wait between them,
and publishing them together does not. A patch release within two days of a full
one waits too, for each crate that depends on an unchanged, too-new sibling. On 2026-12-23 seven crates that depend on
each other were published in one command with the policy on. who-fic* 0.5.0 was
tagged but never published because of such a wait.

Agents must not override the policy
(`CARGO_RESOLVER_INCOMPATIBLE_PUBLISH_AGE=allow`) or lower sibling
requirements to dodge it; stop and ask the maintainer.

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
   `.github/ISSUE_TEMPLATE/bug_report.md`. `bin/check-doc-claims` fails when
   the JSON-LD versions differ from the crate manifests.

3. Push to **all three** git remotes (this repo's `origin` is configured
   to push to GitHub, GitLab, and Codefloe in one `git push`):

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
workflow, then point the formula at the new binaries. The updater uses
the Python 3 standard library to compare existing bottles with their platform
archives. Run `bin/test-release-scripts` to check the formula, APT, cargo-dist,
Chocolatey, Scoop, and winget generators offline. Attach the bottles before
pushing the formula, because it names them; never replace an attached one. Their
download links can answer 404 for a minute or so after the upload. Then copy the
formula to the tap that people install from, `who-fic-rust/homebrew-tap`.

```sh
git push origin who-fic-cli-v<VERSION>
gh run watch --repo who-fic-rust/who-fic-rust   # pick "Release binaries"
bin/update-formula <VERSION>                    # prints the bottle directory
gh release upload who-fic-cli-v<VERSION> target/homebrew/<VERSION>/*.bottle.tar.gz --repo who-fic-rust/who-fic-rust
git commit -am "Point the formula at who-fic <VERSION>" && git push origin main
tap="$(mktemp -d)" && git clone git@github.com:who-fic-rust/homebrew-tap.git "$tap"
cp Formula/who-fic.rb "$tap/Formula/who-fic.rb"
git -C "$tap" commit -am "Update who-fic to <VERSION>" && git -C "$tap" push origin main
brew update && brew upgrade who-fic && brew test who-fic   # must say "Pouring"
```

To build an existing tag again:
`gh workflow run release.yml -f tag=who-fic-cli-v<VERSION>`. It adds the
missing archive/checksum pairs and verifies existing ones. Dispatch from
the branch containing the current packaging tools. Before creating a release,
the workflow checks the tag against the `who-fic-cli` package version from
offline Cargo metadata. It builds the tagged source. On manual runs it takes
the Debian scripts, Unix and Windows archive verifiers, cargo-dist scripts
and dist configuration from the workflow revision, so an older tag can
lack them. Each runner checks the executable header against its target
before uploading or accepting a published archive. Linux checks ELF,
macOS checks Mach-O and Windows checks PE. For a new ZIP the Windows
runner also compares the executable byte-for-byte with the one it ran.
A verified existing ZIP can differ from a fresh build.
A listing error, upload conflict, partial pair or mismatched checksum stops
that target.
Inspect any incomplete pair before retrying. The formula, Chocolatey package,
Scoop manifest, and winget manifests
pin published checksums. To replace an archive, release a new version.

## Debian and Ubuntu (APT) package

The APT repository at `https://who-fic-rust.github.io/who-fic-rust/apt`
(suite `stable`, component `main`, architectures `amd64` and `arm64`) is signed
locally with GPG key `82BF111F447042D14B08AF68D2724C1A0E3153FD`
(`specs/who-fic-cli.md`). The private key never leaves the maintainer's
machine.

On new `who-fic-cli-v<VERSION>` tags, `.github/workflows/release.yml`
automatically builds and attaches `who-fic_<VERSION>_amd64.deb`,
`who-fic_<VERSION>_arm64.deb`, and their `.deb.sha256` checksums to the GitHub
release. After the workflow completes, sign the pool-less repository metadata
locally into `docs/apt/` and push `main` so `.github/workflows/pages.yml`
assembles, verifies, and publishes `/apt`:

```sh
bin/update-apt <VERSION>
git add docs/apt && git commit -m "Sign APT repository metadata for who-fic <VERSION>"
git push origin main
```

While APT is behind the released version (`bucket/who-fic.json`), the install
pages must say "APT repository currently serves who-fic <VERSION>". Remove
those notes in the commit that adds the new signature; `bin/check-doc-claims`
fails until the pages and `docs/apt/` agree.

For an older tag, dispatch the workflow as above. The workflow and
`bin/update-apt` use `bin/prepare-deb` to package the executable from
the verified Linux archive and to check any existing package against
those bytes. Both pairs for a Linux target must pass before any upload
for that target.

`bin/build-deb` checks the executable's ELF header against the requested
architecture. `bin/build-apt-repo` repeats that check inside both packages
before signing, even when generating pool-less metadata. Pages checks
the downloaded packages again when verifying the assembled repository.
Run `bin/test-deb amd64` and `bin/test-deb arm64` to exercise both installs.
Each run builds both musl binaries and checks the installed package's
architecture and version in a clean Debian container.

To backfill just the Debian packages locally when both pairs are absent,
upload the checksums before the packages. Then run `bin/update-apt`
interactively to verify reuse and sign `docs/apt/`.

```sh
bin/update-apt --debs-only <VERSION>
gh release upload who-fic-cli-v<VERSION> target/apt/<VERSION>/*.deb.sha256 --repo who-fic-rust/who-fic-rust
gh release upload who-fic-cli-v<VERSION> target/apt/<VERSION>/*.deb --repo who-fic-rust/who-fic-rust
bin/update-apt <VERSION>
```

## Shell and PowerShell installers (`cargo-dist`)

`dist-workspace.toml` configures `cargo-dist 0.33.1` with `[profile.dist]`
(`inherits = "release"`, `lto = "thin"`). Do not run `dist generate` to
overwrite `.github/workflows/release.yml`; instead, its `dist` job installs
`cargo-dist@0.33.1` and runs `bin/update-dist` + `bin/publish-dist` after
`build` attaches the platform archives.

To backfill an existing release tag manually:

```sh
bin/update-dist <VERSION>
bin/publish-dist <VERSION> target/dist/<VERSION>
```

Both commands run `bin/verify-dist` before replacing files or publishing.
Run `bin/verify-dist <VERSION> target/dist/<VERSION>` separately to
check the staged directory offline. It lists the six archives on success.
It compares each installer's default URL and platform choices with the
release and checks each shell checksum against its named archive.
For an existing manifest, regeneration retains the original Cargo version
and build environment and requires the remaining bytes to match.
The publisher checks each existing cargo-dist asset on GitHub
against the local copy before the first upload. A mismatch or incomplete
pair requires inspection before retrying.

Check that `dist generate --check` passes whenever editing
`dist-workspace.toml`.

## winget package

After the "Release binaries" workflow has attached the Windows archives:

```sh
bin/winget-manifests <VERSION>   # prints the directory it wrote
```

The generator downloads both ZIPs and their checksums. It shares
`bin/verify-windows-archive` with `bin/update-dist` to check the digest,
the root executable and its machine type before writing manifests.

Open a pull request that adds that directory, and nothing else, to
`microsoft/winget-pkgs` under the same `manifests/w/...` path. On Windows, check
it first with `winget validate --manifest <DIRECTORY>` and
`winget install --manifest <DIRECTORY>`. Microsoft's bot validates the pull
request and asks first-time contributors to accept a license agreement; only
the maintainer can do that. The bot runs `who-fic.exe` without arguments. Through
`who-fic` 0.6.0 that prints the usage and exits 2, so it may add
`Validation-Executable-Error`; later versions print the help and exit 0. For
an affected version, comment that `who-fic.exe --version` is the command to run; a
Windows Package Manager administrator then reviews it. Once the first pull request is merged, remove the
"not in Microsoft's repository yet" notes from the install directions
(`README.md`, `who-fic-cli/README.md`, `TUTORIAL.md`, `docs/index.html`,
`llms.txt`, `llms.json`, `skills/who-fic-rust-skill/SKILL.md`) and the
"not merged yet" note from `specs/who-fic-cli.md`.

## Chocolatey package

After the `build` job attaches the Windows archives, the `choco` job in
`.github/workflows/release.yml` (on `windows-latest`) automatically generates
`who-fic.nuspec` and `tools/chocolateyinstall.ps1` with `bin/choco-package`,
packs `who-fic.<VERSION>.nupkg` with `choco pack`, verifies the packed archive
with `bin/verify-choco`, runs a real `choco install` / `who-fic` /
`choco uninstall` smoke test on Windows, attaches `who-fic.<VERSION>.nupkg`
and `who-fic.<VERSION>.nupkg.sha256` to the GitHub release without overwriting,
and pushes to `https://push.chocolatey.org/` when the `CHOCOLATEY_API_KEY`
GitHub Actions secret is configured.

To generate and verify the Chocolatey package source locally (on any OS):

```sh
bin/choco-package <VERSION>   # prints the directory it wrote (target/choco/<VERSION>)
```

On Windows, pack, test, and publish manually (for example, to backfill an
existing release or test before configuring the GitHub Actions secret):

```powershell
$pkg = bin/choco-package <VERSION>
choco pack "$pkg/who-fic.nuspec" --output-directory "target/choco-nupkg/<VERSION>"
python bin/verify-choco <VERSION> "$pkg" "target/choco-nupkg/<VERSION>/who-fic.<VERSION>.nupkg"
choco install who-fic --source "target/choco-nupkg/<VERSION>" --version <VERSION> --yes --no-progress
who-fic --version
choco uninstall who-fic --yes
```

Then publish with `CHOCOLATEY_API_KEY` set in the environment:

```sh
CHOCOLATEY_API_KEY=... bin/publish-choco <VERSION> "target/choco/<VERSION>" "target/choco-nupkg/<VERSION>/who-fic.<VERSION>.nupkg"
```

The first submission of `who-fic` undergoes Chocolatey Community Repository
automated verification and human moderation. Once approved on
`community.chocolatey.org`, remove the "not in Chocolatey's community
repository yet" notes from the install directions (`README.md`,
`who-fic-cli/README.md`, `TUTORIAL.md`, `docs/index.html`, `llms.txt`,
`llms.json`, `skills/who-fic-rust-skill/SKILL.md`) and `specs/who-fic-cli.md`.

## Scoop manifest

This repository serves directly as a Scoop bucket via `bucket/who-fic.json`
(`scoop bucket add who-fic-rust https://github.com/who-fic-rust/who-fic-rust`
and `scoop install who-fic-rust/who-fic`). After the `build` job attaches the
Windows archives, the `scoop` job in `.github/workflows/release.yml` (on
`windows-latest`) automatically generates and verifies `who-fic.json`, tests
downloading, SHA-256 verifying, extracting, and running `who-fic.exe` from the
manifest, attaches `who-fic.json` and `who-fic.json.sha256` to the GitHub
release (enabling direct install via
`scoop install https://github.com/who-fic-rust/who-fic-rust/releases/latest/download/who-fic.json`),
and updates an external bucket repository when `SCOOP_BUCKET_REPO` (variable or
secret) and `SCOOP_BUCKET_TOKEN` (secret) are configured.

After the "Release binaries" workflow completes, update `bucket/who-fic.json`
in this repository and push `main` (parallel to `Formula/who-fic.rb`):

```sh
bin/update-scoop <VERSION>
git add bucket/who-fic.json && git commit -m "Point the Scoop manifest at who-fic <VERSION>"
git push origin main
```

On Windows with Scoop installed, verify an install from the bucket:

```powershell
scoop bucket add who-fic-rust https://github.com/who-fic-rust/who-fic-rust
scoop install who-fic-rust/who-fic
who-fic --version
```

To backfill or push to an external Scoop bucket repository manually:

```sh
bin/update-scoop <VERSION> "target/scoop/<VERSION>/who-fic.json"
SCOOP_BUCKET_REPO=who-fic-rust/scoop-bucket SCOOP_BUCKET_TOKEN=... \
  bin/publish-scoop <VERSION> "target/scoop/<VERSION>/who-fic.json"
```

## Licenses in the package

Every crate directory needs its own copy of `LICENSE-MIT`/`LICENSE-APACHE`
(not just at the workspace root; the full seven-license texts live in the root `LICENSES/`) — `cargo package` doesn't reach outside
the crate directory for files by default. New crates must have these
copied in before their first publish, or `cargo publish --dry-run` will
still "succeed" but the published package won't carry them.
