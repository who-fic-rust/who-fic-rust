# Spec: `who-fic-cli`

The command-line interface. The package is `who-fic-cli`; the installed
binary is `who-fic`. Arguments are parsed with `clap`.

Versions independently, starting at 0.1.0.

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
  against their checksums, writes the bottles (by default to
  `target/homebrew/<VERSION>/`) and the formula that pins them. A bottle names no
  user, and a second run makes the same files. It uses a bottle that the release
  already has instead of making it, and writes no formula when an archive or
  checksum is missing or wrong. Before either creating or reusing a bottle,
  require exactly one regular executable named `who-fic` at the root of
  its platform archive. A downloaded bottle must have exactly one
  regular executable at the expected path with the same bytes as the
  verified archive for that platform. Validation failures leave both the
  formula and the output directory intact.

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
  nothing when a checksum is missing or malformed. Each checksum file
  must contain exactly one SHA-256 record naming the expected archive.
  The filename may have the binary marker `*` used by Windows `sha256sum`.
  The published manifests live in `microsoft/winget-pkgs`.

## Release binaries

`.github/workflows/release.yml` builds `who-fic-<VERSION>-<TARGET>.tar.gz`
(`.zip` for Windows) and its `.sha256` from the tag and attaches both to the
release. It runs on the tag, or by hand for an existing tag. The formula and
the winget manifests pin the checksums, so it never replaces an archive that is
already attached. Runs for a tag are serialized. For each target, a failed
asset listing, an incomplete pair, or a checksum that does not match the
published archive's name and bytes stops the job without uploading anything.
Skip a verified pair. If both files are absent, upload the checksum first
and then the archive, without overwriting either. An upload conflict fails
the job. A partial pair requires manual review before another release attempt.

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

- `0`: success, `--help`, `--version`, or the reader closed stdout early
  (`who-fic fake | head`).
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
`Command` is `#[non_exhaustive]`, so a new subcommand is not a breaking change.

## Tests

Integration tests run the binary: defaults, each option, both formats,
seed reproducibility, rejected values and exit statuses. For `check`: every
kind, ambiguous and invalid codes, stdin line handling, escaping, and that
everything `fake` prints passes.
