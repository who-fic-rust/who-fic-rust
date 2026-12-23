# Spec: `who-fic-cli`

The command-line interface. The package is `who-fic-cli`; the installed
binary is `who-fic`. Arguments are parsed with `clap`.

Versions independently, starting at 0.1.0.

## Homebrew

`Formula/who-fic.rb` installs the `who-fic` command. This repository is its
own tap; it is not named `homebrew-*`, so the URL is required:

```sh
brew tap who-fic-rust/who-fic https://github.com/who-fic-rust/who-fic-rust
brew install who-fic
```

The formula installs a prebuilt binary from the GitHub release of the tag
`who-fic-cli-v<VERSION>`, for macOS (arm64, x86_64) and Linux (arm64,
x86_64, statically linked with musl), checked by SHA-256. No Rust toolchain is
needed. `--HEAD` builds `main` from source instead. Its test runs
`who-fic fake`.

- `bin/update-formula <VERSION>` writes the formula from the checksums in the
  release.

## winget

```sh
winget install who-fic
```

The Windows package is `who-fic-rust.who-fic` in the community repository
`microsoft/winget-pkgs` (submitted, not merged yet). Its name and moniker are both
`who-fic`, so the short command finds it. It installs the prebuilt `who-fic.exe` (x64, arm64)
from the same GitHub release as a portable command, checked by SHA-256. The C
runtime is linked statically, so no redistributable is needed.

- `bin/winget-manifests <VERSION>` writes the version, installer and locale
  manifests from the checksums in the release, to
  `target/winget/manifests/w/who-fic-rust/who-fic/<VERSION>/`. It writes
  nothing when a checksum is missing or malformed. The manifests are not
  committed here; `microsoft/winget-pkgs` holds the published ones.

## Release binaries

`.github/workflows/release.yml` builds `who-fic-<VERSION>-<TARGET>.tar.gz`
(`.zip` for Windows) and its `.sha256` from the tag and attaches both to the
release. It runs on the tag, or by hand for an existing tag. The formula and
the winget manifests pin the checksums, so it never replaces an archive that is
already attached.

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

## Exit status

- `0`: success, `--help`, `--version`, or the reader closed the pipe early
  (`who-fic fake | head`).
- `1`: generation or output failed; the reason is on stderr.
- `2`: invalid arguments. An invalid value is rejected, never replaced by a
  default (RCA-IN-2). Nothing is printed on stdout.

## Library

The package also has a library, so the binary stays a thin wrapper:
`Cli` (the `clap::Parser`), `Command`, `FakeArgs`, `Format`, `CliError`, and
`run(&Cli, stdout, stderr) -> Result<(), CliError>`.

## Tests

Integration tests run the binary: defaults, each option, both formats,
seed reproducibility, rejected values and exit statuses.
