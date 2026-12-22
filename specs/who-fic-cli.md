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

The formula builds from the git tag `who-fic-cli-v<VERSION>` with
`cargo install --locked`, using Homebrew's `rust`. It does not need the crates
on crates.io. Its
test runs `who-fic fake`.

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
