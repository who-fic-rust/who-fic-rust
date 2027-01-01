# Spec: `who-fic-cli`

The command-line interface. The package is `who-fic-cli`; the installed
binary is `who-fic`. Arguments are parsed with `clap`.

Versions independently, starting at 0.1.0.

## Cargo installation

Both the workspace and the packaged CLI must set `overflow-checks = true`
in `[profile.release]` (RCA-ENF-4). Cargo uses the root profile for
workspace builds. When `cargo install` builds the standalone crate, only
the CLI's own profile is available.

## Homebrew

The tap is <https://github.com/who-fic-rust/homebrew-tap>:

```sh
brew install who-fic-rust/tap/who-fic
```

Its `Formula/who-fic.rb` is a copy of the one here, which
`bin/update-formula` writes; each release updates both. This repository also
stays a tap, for those who already use it. It is not named `homebrew-*`, so it
needs the URL:

```sh
brew tap who-fic-rust/who-fic https://github.com/who-fic-rust/who-fic-rust
brew install who-fic
```

The formula installs a prebuilt binary from the GitHub release of the tag
`who-fic-cli-v<VERSION>`, for macOS (arm64, x86_64) and Linux (arm64,
x86_64, statically linked with musl), checked by SHA-256. No Rust toolchain is
needed. `--HEAD` builds `main` from source instead. Its test runs
`who-fic fake`.

The formula has a bottle for each of the four platforms, holding the same
binary. Without one, Homebrew counts the formula as a build from source and
refuses to install it on a Mac whose Command Line Tools are out of date. The
bottles are assets of the same release. The macOS ones are tagged `big_sur`,
because the binaries run on macOS 11 or later; Homebrew also uses them on later
versions.

- `bin/update-formula <VERSION> [BOTTLE_DIRECTORY]` checks the released archives
  against their checksums, requiring a single SHA-256 record naming
  the downloaded archive. It writes the bottles (by default to
  `target/homebrew/<VERSION>/`) and the formula that pins them. A bottle names no
  user, and a second run makes the same files. It uses a bottle that the release
  already has instead of making it, and writes no formula when an archive or
  checksum is missing or wrong. Before either creating or reusing a bottle,
  require exactly one non-empty regular executable named `who-fic` at the
  root of its platform archive. Check the executable format and CPU against
  the requested target with `bin/verify-unix-archive`. A downloaded bottle
  must have exactly one non-empty regular executable at the expected path
  with the same bytes as the verified archive for that platform. Validation
  failures leave both the formula and the output directory intact.

## Debian and Ubuntu (APT)

The Debian package is `who-fic`, for `amd64` (`x86_64-unknown-linux-musl`) and
`arm64` (`aarch64-unknown-linux-musl`), installing `/usr/bin/who-fic` and
`/usr/share/doc/who-fic/copyright` (`LICENSE.md`). The binary is statically
linked with musl, so it has no runtime dependencies (`Depends`).

The APT repository is hosted on GitHub Pages at
`https://who-fic-rust.github.io/who-fic-rust/apt` (suite `stable`, component
`main`), signed locally with GPG key
`82BF111F447042D14B08AF68D2724C1A0E3153FD`
(`https://who-fic-rust.github.io/who-fic-rust/apt/who-fic.asc`). The private
signing key never leaves the maintainer's machine. Signing follows a release, so
while `docs/apt` differs from the released version in `bucket/who-fic.json`,
each public page that offers APT says which version the repository currently
serves. The note goes once they agree (`bin/check-doc-claims`).

```sh
sudo install -d -m 0755 /etc/apt/keyrings
curl -fsSL https://who-fic-rust.github.io/who-fic-rust/apt/who-fic.asc | sudo tee /etc/apt/keyrings/who-fic.asc >/dev/null
echo "deb [signed-by=/etc/apt/keyrings/who-fic.asc] https://who-fic-rust.github.io/who-fic-rust/apt stable main" | sudo tee /etc/apt/sources.list.d/who-fic.list >/dev/null
sudo chmod 0644 /etc/apt/keyrings/who-fic.asc /etc/apt/sources.list.d/who-fic.list
sudo apt update
sudo apt install who-fic
```

Setting `0644` explicitly on the keyring and source list ensures `_apt` can
read them even when root's `umask` is `077`.

- `bin/build-deb <BINARY> <ARCH> <OUTDIR> [VERSION]` builds a reproducible
  Debian 2.0 package `who-fic_<VERSION>_<ARCH>.deb` (`amd64` or `arm64`) using
  the Python 3 standard library. `<BINARY>` must be a non-empty regular
  executable with a Linux ELF64 header matching `<ARCH>`. Check the
  bytes being packaged before creating output. `<VERSION>` defaults to
  `who-fic-cli/Cargo.toml`.
- `bin/prepare-deb <VERSION> <ARCH> <ARCHIVE> <OUTDIR> [EXISTING_DEB]`
  takes a checked Linux platform archive. Require one non-empty regular
  executable named `who-fic` at its root. Check the ELF header against
  the requested Debian architecture before building or reusing a package.
  Build the package from the verified bytes, or verify an existing package's
  name, version, architecture, archive path/member safety and executable bytes before copying it
  unchanged. The release workflow and `bin/update-apt` share this offline step.
- `bin/build-apt-repo [--no-pool] [--non-interactive] <DEBDIR> <OUTDIR>` indexes `amd64` and `arm64`
  `.deb` packages into `dists/stable/main/binary-<ARCH>/{Packages,Packages.gz}`,
  checks the executable's ELF machine against the package architecture
  before signing (including in `--no-pool` mode),
  writes `dists/stable/Release`, signs `InRelease` and `Release.gpg` (OpenPGP
  v4, SHA-256) and exports `who-fic.asc` with `APT_KEY_ID` (default
  `82BF111F447042D14B08AF68D2724C1A0E3153FD`), omits `pool/main/*.deb` when
  `--no-pool` is set, and runs `bin/verify-apt-repo` before replacing
  `<OUTDIR>`.
- `bin/verify-apt-repo [--no-pool] [--expect-key <FINGERPRINT>] <REPODIR>`
  verifies `who-fic.asc` contains one public key matching `<FINGERPRINT>`
  (default `82BF111F447042D14B08AF68D2724C1A0E3153FD`), verifies `InRelease`
  and `Release.gpg` with `gpgv` (rejecting weak digests and checking
  `InRelease` cleartext matches `Release`), checks `Release` SHA-256/SHA-512
  and sizes against `Packages` and `Packages.gz` (and decompressed
  `Packages.gz` against `Packages`), and unless `--no-pool` is passed checks
  every `pool/main/*.deb` file's size, hashes, control metadata, and single
  regular executable `/usr/bin/who-fic` with no unreferenced `.deb` files.
  For every package in the pool, check the ELF header against the indexed
  architecture even when the hashes and control fields match.
- `bin/update-apt [--debs-only] [--non-interactive] <VERSION> [DEB_DIRECTORY] [REPO_DIRECTORY]` checks the
  released Linux musl archives against their `.sha256` checksums and verifies
  each has one regular executable `who-fic` at the root; reuses an
  already-attached `who-fic_<VERSION>_<ARCH>.deb` + `.deb.sha256` pair after
  verifying its checksum, control metadata, and exact `/usr/bin/who-fic` byte
  parity with the verified platform archive, or builds the `.deb` +
  `.deb.sha256` into `target/apt/<VERSION>/` when both are absent (an
  incomplete pair fails); signs and writes the pool-less APT metadata to
  `docs/apt/`. Validation or signing failures leave both output directories
  intact.
- `bin/assemble-apt-pages [SRCDIR] [OUTDIR]` verifies `docs/apt/` (`--no-pool`),
  downloads the `.deb` files listed in `Packages` from the GitHub releases into
  `<OUTDIR>/pool/main/`, and verifies `<OUTDIR>` with full pool-enabled
  `bin/verify-apt-repo` against `82BF111F447042D14B08AF68D2724C1A0E3153FD`.
- `bin/test-deb [amd64|arm64]` builds `who-fic` for both Linux musl targets,
  stages each release archive, prepares both matching packages with
  `bin/prepare-deb`, signs a
  throwaway APT repository, and tests `apt-get update && apt-get install -y who-fic`,
  `who-fic check`, and `who-fic fake` in a clean `debian:stable-slim` container.
  Both the build and installation containers must report the requested
  architecture through `dpkg --print-architecture`. The installed package
  and command must match the CLI manifest version. Check that the installed
  package also reports the requested architecture.

`who-fic-cli/Cargo.toml` also carries `[package.metadata.deb]`
(`name = "who-fic"`, `depends = "libc6"` for native glibc `cargo deb` builds,
matching `section`, `priority`, `LICENSE.md` copyright, and description).
Release `.deb` packages built by `bin/build-deb` from the static musl archives
have no runtime `Depends`.

## winget

```sh
winget install who-fic
```

The Windows package is `who-fic-rust.who-fic` in the community repository
`microsoft/winget-pkgs` (submitted, not merged yet). Its name and moniker are both
`who-fic`, so the short command finds it. It installs the prebuilt `who-fic.exe` (x64, arm64)
from the same GitHub release as a portable command, checked by SHA-256. The C
runtime is linked statically, so no redistributable is needed.

- `bin/winget-manifests <VERSION> [OUTPUT_DIRECTORY]` writes the version,
  installer and locale manifests to
  `<OUTPUT_DIRECTORY>/manifests/w/who-fic-rust/who-fic/<VERSION>/`.
  The output directory defaults to `target/winget`. Download both Windows
  archives and their checksums and verify both before writing any manifests.
  Leave existing output intact if an archive or checksum fails validation.
  The published manifests live in `microsoft/winget-pkgs`.
- `bin/verify-windows-archive <TARGET> <ZIP> [OUTPUT_EXE]` checks the
  ZIP offline for release uploads, winget, Chocolatey, Scoop and `bin/update-dist`. Require a single
  SHA-256 record in `<ZIP>.sha256` naming the archive, allowing the Windows
  binary marker `*`. Reject unsafe archive paths (absolute paths, drives,
  `..` traversal) and non-regular/non-directory Unix member types. Check the bytes and require one regular `who-fic.exe`
  at the root. Read the DOS and PE signatures and the COFF machine field
  without executing the binary. Require AMD64 for `x86_64-pc-windows-msvc`
  or ARM64 for `aarch64-pc-windows-msvc`. On success write the executable
  bytes if requested and print the uppercase SHA-256 digest of the ZIP.

## Chocolatey

```powershell
choco install who-fic
```

The Windows Chocolatey package is `who-fic` (not in the Chocolatey Community
Repository yet). It installs the prebuilt `who-fic.exe` (`x64` or `arm64`,
selected from the 64-bit OS `PROCESSOR_ARCHITECTURE`) from the GitHub release
into the package's `tools` directory with `Install-ChocolateyZipPackage`,
checked by SHA-256, and lets Chocolatey manage the `who-fic` shim and
uninstallation automatically. 32-bit Windows is rejected with an explicit
error. The `.nupkg` contains metadata and `tools/chocolateyinstall.ps1` only
— no binaries or WHO content are embedded.

- `bin/choco-package <VERSION> [OUTPUT_DIRECTORY]` downloads both Windows
  archives and their `.sha256` checksums from `who-fic-cli-v<VERSION>`, checks
  both with `bin/verify-windows-archive`, writes `who-fic.nuspec` and
  `tools/chocolateyinstall.ps1` (default `target/choco/<VERSION>`), and runs
  `bin/verify-choco` before replacing `<OUTPUT_DIRECTORY>`. `<VERSION>` must
  be NuGet v2 / Chocolatey compatible (`X.Y.Z` or `X.Y.Z-prerelease` without
  dots in the prerelease label). Validation failures leave existing output
  intact.
- `bin/verify-choco [--expect-x64 <SHA>] [--expect-arm64 <SHA>] <VERSION> <PACKAGE_DIR> [NUPKG]`
  runs offline before `bin/choco-package` replaces its output and before
  `bin/publish-choco` contacts GitHub or Chocolatey. Check `<PACKAGE_DIR>`
  contains only `who-fic.nuspec` and `tools/chocolateyinstall.ps1` (plus
  optional in-place `who-fic.<VERSION>.nupkg` and `.sha256`), parse
  `who-fic.nuspec` rejecting DOCTYPE/entity declarations, check `<id>`,
  `<version>`, required CCR metadata URLs (`who-fic-cli-v<VERSION>` license
  and release notes), space-separated `<tags>` (including `who-fic` and
  excluding `chocolatey`), and `<files>`. Check `tools/chocolateyinstall.ps1`
  sets `$ErrorActionPreference = 'Stop'`, maps `ARM64` and `AMD64` to the
  matching release ZIP URLs and distinct 64-hex SHA-256 digests (matching
  `--expect-x64`/`--expect-arm64` when supplied), rejects unsupported
  architectures with `throw`, and invokes `Install-ChocolateyZipPackage` with
  `checksumType64 = 'sha256'`. When `[NUPKG]` is supplied, verify archive path
  and member safety, reject embedded binaries (`.exe`, `.dll`, `.zip`,
  `.msi`), require valid OPC `[Content_Types].xml` and `_rels/.rels`, verify
  packed `who-fic.nuspec` `<metadata>` matches the source `.nuspec`, and
  verify `tools/chocolateyinstall.ps1` matches the staged script byte-for-byte.
- `bin/publish-choco [--github-only | --choco-only] [--skip-missing-key] <VERSION> <PACKAGE_DIR> <NUPKG>`
  verifies `<PACKAGE_DIR>` and `<NUPKG>` offline with `bin/verify-choco`
  before any network call. Unless `--choco-only` is set, it checks
  `who-fic.<VERSION>.nupkg` and `who-fic.<VERSION>.nupkg.sha256` on the GitHub
  release `who-fic-cli-v<VERSION>` without overwriting: an incomplete pair
  fails; an existing pair is downloaded, checksum-checked, verified with
  `bin/verify-choco`, and reused as the package pushed to Chocolatey; when
  both are absent, `.nupkg.sha256` is uploaded before `.nupkg`. Unless
  `--github-only` is set, it pushes the verified `.nupkg` to
  `CHOCOLATEY_SOURCE` (default `https://push.chocolatey.org/`) using
  `CHOCOLATEY_API_KEY`. For the default community feed, it queries
  `https://community.chocolatey.org/api/v2/Packages(Id='who-fic',Version='<VERSION>')`
  first, skipping the push on HTTP 200, pushing on HTTP 404, and failing on
  any other status. If `CHOCOLATEY_API_KEY` is unset, `--skip-missing-key`
  skips the push cleanly; otherwise the command fails.

## Scoop

```powershell
scoop bucket add who-fic-rust https://github.com/who-fic-rust/who-fic-rust
scoop install who-fic-rust/who-fic
```

This repository acts directly as a Scoop bucket via `bucket/who-fic.json`
(parallel to `Formula/who-fic.rb` for Homebrew). Users can also install
directly from the release manifest URL without adding a bucket:

```powershell
scoop install https://github.com/who-fic-rust/who-fic-rust/releases/latest/download/who-fic.json
```

The manifest supports 64-bit Windows (`64bit` for `x86_64-pc-windows-msvc` and
`arm64` for `aarch64-pc-windows-msvc`), installs `who-fic.exe` from the GitHub
release checked by SHA-256, and includes `checkver` and `autoupdate`
(`$url.sha256`) rules for `who-fic-cli-v*` tags.

- `bin/update-scoop <VERSION> [OUTPUT_FILE]` downloads both Windows archives
  and their `.sha256` checksums from `who-fic-cli-v<VERSION>`, checks both
  with `bin/verify-windows-archive`, writes the Scoop manifest (default
  `bucket/who-fic.json`), and validates it with `bin/verify-scoop` before
  replacing `<OUTPUT_FILE>`. Validation failures leave existing output intact.
- `bin/verify-scoop [--expect-version <VERSION>] [--expect-x64 <SHA>] [--expect-arm64 <SHA>] <MANIFEST>`
  requires LF line endings, so every platform generates the same bytes. It
  runs offline before `bin/update-scoop` replaces its output, during
  `bin/ci-local` doc checks for `bucket/who-fic.json`, and before
  `bin/publish-scoop` contacts GitHub. Parse `<MANIFEST>` as UTF-8 JSON without
  a BOM and reject duplicate keys or unexpected top-level fields. Check
  `version`, `homepage`, `license` (`MIT|Apache-2.0|BSD-3-Clause|GPL-2.0-only|GPL-3.0-only|OGL-UK-3.0|CC-BY-SA-4.0`
  and `who-fic-cli-v<VERSION>/LICENSE.md`), `architecture.64bit` and
  `architecture.arm64` release ZIP URLs and distinct 64-lowercase-hex SHA-256
  digests (matching `--expect-x64`/`--expect-arm64` when supplied), `bin`
  (`who-fic.exe`), `checkver`, and `autoupdate` (`$url.sha256`). Print the
  lowercase SHA-256 of `<MANIFEST>` on success.
- `bin/publish-scoop [--github-only | --bucket-only] [--skip-missing-bucket] <VERSION> <MANIFEST>`
  verifies `<MANIFEST>` offline with `bin/verify-scoop --expect-version <VERSION>`
  before any network call. Unless `--bucket-only` is set, it checks
  `who-fic.json` and `who-fic.json.sha256` on the GitHub release
  `who-fic-cli-v<VERSION>` without overwriting: an incomplete pair fails; an
  existing pair is downloaded, checksum-checked, and compared byte-for-byte
  against `<MANIFEST>`. The only difference accepted is CRLF line endings in
  the published file, as in the 0.6.0 asset generated on Windows; its checksum
  must then match the published bytes. When both are absent,
  `who-fic.json.sha256` is uploaded before `who-fic.json`. Unless
  `--github-only` is set, when `SCOOP_BUCKET_REPO` and `SCOOP_BUCKET_TOKEN`
  are set, it updates `bucket/who-fic.json` in that bucket repository (skipping
  if already identical); if either variable is unset, `--skip-missing-bucket`
  skips the bucket push cleanly and otherwise the command fails.

## Shell and PowerShell installers (`cargo-dist`)

`dist-workspace.toml` configures `cargo-dist 0.33.1` (`hosting = "github"`,
`source-tarball = false`, `installers = ["shell", "powershell"]`,
`install-path = "CARGO_HOME"`,
`install-updater = false`) across all six release targets (`aarch64-apple-darwin`,
`x86_64-apple-darwin`, `aarch64-unknown-linux-musl`,
`x86_64-unknown-linux-musl`, `x86_64-pc-windows-msvc`, and
`aarch64-pc-windows-msvc`). Root `Cargo.toml` defines `[profile.dist]`
(`inherits = "release"`, `lto = "thin"`), inheriting `overflow-checks = true`
(`RCA-ENF-4`). It does not overwrite `.github/workflows/release.yml`, keeping
actions SHA-pinned and release assets immutable.

macOS and Linux (`arm64`, `x86_64`), shell installer:

```sh
curl --proto '=https' --tlsv1.2 -LsSf https://github.com/who-fic-rust/who-fic-rust/releases/latest/download/who-fic-cli-installer.sh | sh
```

Windows (`x64`, `arm64`), PowerShell installer:

```powershell
powershell -ExecutionPolicy Bypass -c "irm https://github.com/who-fic-rust/who-fic-rust/releases/latest/download/who-fic-cli-installer.ps1 | iex"
```

`who-fic-cli-installer.sh` verifies the embedded SHA-256 checksum for the
target Unix archive before installing. `sha256.sum` and the per-archive
`.sha256` files cover all six archives. `cargo-dist 0.33.1`'s generated
`who-fic-cli-installer.ps1` does not verify checksums; Windows users who want
SHA-256 verification should use `winget`, `choco`, `scoop`, or check the `.zip` against its
`.sha256`. Each public page that gives the PowerShell command says next to it
that the script does not verify checksums (`bin/check-doc-claims`). The published `dist-manifest.json` also enables
`cargo binstall who-fic-cli` to install prebuilt binaries without compiling.

- `bin/update-dist <VERSION> [OUTPUT_DIRECTORY]` checks all six
  `who-fic-<VERSION>-<TARGET>.{tar.gz,zip}` platform archives against their
  `.sha256` checksums and single-executable invariants; reuses any
  already-published `who-fic-cli-<TARGET>.{tar.xz,zip}` + `.sha256` pair after
  verifying its checksum and exact executable byte parity (or builds it
  deterministically with fixed timestamp `2020-01-01T00:00:00Z` and anonymous
  `root` ownership); and runs `dist manifest` + `dist build --artifacts=global`
  in an isolated workspace to write `who-fic-cli-installer.sh`,
  `who-fic-cli-installer.ps1`, `sha256.sum`, and a path-scrubbed
  `dist-manifest.json` (16 files total) into `target/dist/<VERSION>/`, checking
  all six digests in `sha256.sum` and all four Unix digests in
  `who-fic-cli-installer.sh`.
  For a previously published manifest, retain the original
  `systems.*.cargo_version_line` and `systems.*.build_environment` values.
  Regeneration with those two fields restored must match the published
  bytes exactly. Only HTTP 404 permits generating a new manifest.
  Validation failures leave `OUTPUT_DIRECTORY` intact.
- `bin/verify-dist <VERSION> <DIST_DIRECTORY>` runs offline before
  `update-dist` replaces its output and before `publish-dist` contacts
  GitHub. Check the requested version and default GitHub download path
  in the manifest and both installers. Require the manifest to list the
  six archives, their checksum files, both installers and `sha256.sum`.
  Match each archive to its target triple and checksum file. Verify its
  bytes against that file, the complete `sha256.sum`, the manifest digest
  and the SHA-256 entry for that archive in the shell installer.
  Verify the executable format and CPU in every staged archive.
  Check the first archive selected for each shell platform, including
  the Linux libc aliases, and both Windows architectures in PowerShell
  for the GNU and MSVC triples. Reject missing or duplicate mappings.
  Print the six archive filenames only after every check passes.
- `bin/publish-dist <VERSION> <DIST_DIRECTORY>` verifies or uploads the 16
  `cargo-dist` artifacts to `who-fic-cli-v<VERSION>` without overwriting
  existing files. Before any upload, reject incomplete pairs and compare
  every existing artifact, including checksums and global files, byte-for-byte
  against the verified local files. Upload only missing files, with each
  `.sha256` before its archive.

## Release binaries

Every checkout in `.github/workflows/release.yml` sets
`persist-credentials: false`, so build scripts cannot read a write token from
disk. Upload steps pass the token to `gh` in their own environment.

`.github/workflows/release.yml` builds `who-fic-<VERSION>-<TARGET>.tar.gz`
(`.zip` for Windows) and its `.sha256` from the tag and attaches both to the
release. On `x86_64-unknown-linux-musl` (`amd64`) and
`aarch64-unknown-linux-musl` (`arm64`), it also builds and attaches
`who-fic_<VERSION>_<ARCH>.deb` and its `.deb.sha256`. After `build` succeeds,
the `dist` job runs `bin/update-dist` and `bin/publish-dist` to attach the
`cargo-dist` archives, checksums, `sha256.sum`, `dist-manifest.json`, and
shell/PowerShell installer scripts, and the `choco` job on `windows-latest`
runs `bin/choco-package`, `choco pack`, `bin/verify-choco`, a real
`choco install` / `who-fic` / `choco uninstall` test, and `bin/publish-choco`
(`--skip-missing-key`) to attach `who-fic.<VERSION>.nupkg` + `.nupkg.sha256`
and push to the Chocolatey Community Repository when `CHOCOLATEY_API_KEY` is
configured, and the `scoop` job on `windows-latest` runs `bin/update-scoop`,
`bin/verify-scoop`, a PowerShell download/SHA-256/extract/run test driven by
the manifest, and `bin/publish-scoop` (`--skip-missing-bucket`) to attach
`who-fic.json` + `who-fic.json.sha256` to the GitHub release and optionally
update an external `SCOOP_BUCKET_REPO`. It runs on the tag, or by hand for an
existing tag. The formula, APT metadata, `cargo-dist` installers, Chocolatey
package, Scoop manifest, and winget
manifests pin the checksums, so it never replaces an archive that is already
attached. Before creating a release, match the tag to the version of
`who-fic-cli` reported by offline Cargo metadata. Ignore version fields
in dependency and packaging tables.
Manual runs use packaging scripts and dist configuration from the
workflow revision so tags predating those tools can be used. Build and
test the tagged sources and retain the tag's documentation and licenses.
Runs for a tag are serialized. Each artifact/checksum pair is checked
independently, so rerunning an older tag verifies existing `.tar.gz` pairs and
adds missing `.deb` or `cargo-dist` assets without replacing anything.
For each Windows target, verify the ZIP with `bin/verify-windows-archive`
before uploading its checksum or accepting an existing pair. A fresh ZIP
must contain the exact executable that the Windows runner tested. On reruns
validate the published ZIP independently of any differences in a rebuild.
For each Linux target, check both pairs and prepare the Debian package
before uploading either pair. For both Linux and macOS, check the
architecture before uploading or accepting an existing archive.
An existing verified platform archive supplies the executable even if
a fresh build differs. Stop before uploading if the asset listing fails,
either file of an existing pair is missing, or the checksum does not
match the published file's name and bytes. Skip a verified pair.
If both files are absent, upload the checksum
first and then the archive or package, without overwriting either. An upload
conflict fails the job. A partial pair requires manual review before another
release attempt.

Released binaries carry signed build provenance from `actions/attest`. The
build job attests the archives and Debian packages that the run built and
is about to upload, before uploading them, so a failed attestation
publishes nothing. It does not attest a file that was already published,
so releases older than this rule have no provenance for their platform
archives. The `cargo-dist` job attests its generated files after
`bin/publish-dist` has matched them against the release. To check a
downloaded file:

```sh
gh attestation verify <FILE> --repo who-fic-rust/who-fic-rust
```

`bin/verify-unix-archive [--dist | --bottle VERSION] TARGET ARCHIVE [OUTPUT]`
checks a tar archive offline. Callers verify published release checksums
separately. Reject unsafe archive paths (absolute paths or `..` traversal)
and symlinks or other non-regular/non-directory member types. Require one non-empty regular executable named `who-fic`
at the root of a gzip platform archive, in `who-fic-cli-<TARGET>/`
(`--dist`, xz), or in `who-fic/<VERSION>/bin/` (`--bottle`, gzip).
For Linux require a little-endian ELF64 header with type `ET_EXEC` or
`ET_DYN` (for PIE) and the requested x86-64 or AArch64 machine.
For macOS require a thin little-endian 64-bit Mach-O executable header
with the corresponding CPU type. Optionally write the verified member to
`OUTPUT`. These checks inspect headers without running the command or
testing linkage.

## `who-fic fake`

Prints fake records from [`who-fic-fake`](who-fic-fake.md).

```
who-fic fake [--kind <KIND>] [--count <N>] [--seed <SEED>] [--format <FORMAT>]
```

| Option | Values | When absent |
|---|---|---|
| `--kind`, `-k` | `icd10`, `icd11`, `icf`, `ichi` | all four, in that order |
| `--count`, `-n` | records per kind, 1 to 10000 | 10 |
| `--seed`, `-s` | unsigned 64-bit integer | a random seed, reported on stderr as `seed: <SEED>` |
| `--format`, `-f` | `tsv`, `json` | `tsv` |

- `tsv`: a header line `kind<TAB>code<TAB>title`, then one line per record.
- `json`: one array of `{"kind", "code", "title"}` objects.

Each kind uses the same generator in turn, so `--seed 1 --kind icf` differs
from the ICF block of `--seed 1` without `--kind`.

## `who-fic check`

Checks the syntax of codes. It cannot tell whether WHO assigns a code: that
needs WHO's data, which this project does not include.

```
who-fic check [--kind <KIND>] [--format <FORMAT>] [CODE]...
```

| Option | Values | When absent |
|---|---|---|
| `CODE` | codes to check | read from stdin, one per line |
| `--kind`, `-k` | `icd10`, `icd11`, `icf`, `ichi` | try all four, in that order |
| `--format`, `-f` | `tsv`, `json` | `tsv` |

Accepted syntax per kind:

- `icd10`: `Icd10Code`.
- `icd11`: `Cluster`, so a stem code or a postcoordinated cluster. An extension
  code is valid only inside a cluster. Invalid character positions
  count from zero across the entire input, including separators.
- `icf`: `IcfCode`, or `QualifiedIcfCode` when the input contains `.` or `+`.
- `ichi`: `IchiCode`.

Each input gives one record per kind that accepts it, or a single record with
an error, so no input is dropped:

| Column | Content |
|---|---|
| `input` | the input as given |
| `kind` | the kind that accepts it; for an invalid input, the `--kind` value if any |
| `code` | the canonical form; absent when invalid |
| `error` | the reason; absent when valid |

- `tsv`: a header line, then one line per record. An absent value is empty. In
  `input`, control characters and backslashes are written as Rust escapes
  (`\t`, `\u{1b}`, `\\`), so a record is always one line of four fields.
- `json`: one array of objects with those four keys. An absent value is `null`.

Input from stdin is streamed. A line ends with `\n` or `\r\n`; other whitespace
is part of the input, and an empty line is an invalid input. A line that is not
UTF-8 or is longer than 64 KiB stops the command with the line number, and
output already written stays incomplete. Empty stdin checks nothing and
succeeds.

## Exit status

- `0`: success, `--help`, `--version`, no arguments at all, or the reader
  closed stdout early (`who-fic fake | head`). The binary treats `who-fic`
  with no arguments as `who-fic --help`: the help goes to stdout. Package
  validators run it that way. The library's `Cli` still requires a
  subcommand.
- `1`: `check` found an invalid code, or input, generation or output failed;
  the reason is on stderr when available. A broken pipe during stdin reads
  or the seed notice on stderr counts as a failure.
- `2`: invalid arguments. An invalid value is rejected, never replaced by a
  default (RCA-IN-2). Nothing is printed on stdout.

## Library

The package also has a library, so the binary stays a thin wrapper:
`Cli` (the `clap::Parser`), `Command`, `FakeArgs`, `CheckArgs`, `Format`,
`CliError`, and `run(&Cli, stdin, stdout, stderr) -> Result<(), CliError>`.
`CliError::Input` wraps a stdin error, `SeedNotice` wraps a failed seed
notice and `Io` covers stdout. Only a broken stdout pipe maps to success.
`run` validates `FakeArgs` (`kind` in `Kind::ALL`, `count` in `1..=10_000`) and
`CheckArgs` (`kind` in `Kind::ALL`) before reading `stdin` or writing any seed
notice or `stdout`, returning `CliError::UnknownKind` or
`CliError::InvalidCount { count }`.
`Command` is `#[non_exhaustive]`, so a new subcommand is not a breaking change.

## Tests

Integration tests run the binary: defaults, each option, both formats,
seed reproducibility, rejected values and exit statuses. For `check`: every
kind, ambiguous and invalid codes, stdin line handling, escaping, and that
everything `fake` prints passes.

`bin/test-release-scripts` checks the release setting in the root manifest
and the normalized `Cargo.toml` inside an offline CLI package. This check
omits the lockfile to avoid registry resolution. Release dry runs still
use `--locked`.
