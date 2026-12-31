# who-fic-cli

[![crates.io](https://img.shields.io/crates/v/who-fic-cli.svg)](https://crates.io/crates/who-fic-cli)
[![docs.rs](https://img.shields.io/docsrs/who-fic-cli)](https://docs.rs/who-fic-cli)
[![CI](https://github.com/who-fic-rust/who-fic-rust/actions/workflows/ci.yml/badge.svg)](https://github.com/who-fic-rust/who-fic-rust/actions/workflows/ci.yml)
[![license](https://img.shields.io/crates/l/who-fic-cli.svg)](#license)

Command-line interface for the WHO Family of International Classifications
(FIC). The package is `who-fic-cli`; the command is `who-fic`.

## Install

macOS and Linux, with [Homebrew](https://brew.sh):

```sh
brew install who-fic-rust/tap/who-fic
```

Debian and Ubuntu (`amd64`, `arm64`), with APT:

```sh
sudo install -d -m 0755 /etc/apt/keyrings
curl -fsSL https://who-fic-rust.github.io/who-fic-rust/apt/who-fic.asc | sudo tee /etc/apt/keyrings/who-fic.asc >/dev/null
echo "deb [signed-by=/etc/apt/keyrings/who-fic.asc] https://who-fic-rust.github.io/who-fic-rust/apt stable main" | sudo tee /etc/apt/sources.list.d/who-fic.list >/dev/null
sudo chmod 0644 /etc/apt/keyrings/who-fic.asc /etc/apt/sources.list.d/who-fic.list
sudo apt update
sudo apt install who-fic
```

The APT repository currently serves who-fic 0.5.0. For 0.6.0, download the
`.deb` from the releases page and run `sudo apt install ./<FILE>.deb`.

Windows, with [winget](https://learn.microsoft.com/windows/package-manager/winget/):

```sh
winget install who-fic
```

The winget package is not in Microsoft's repository yet. Until it is, download
the Windows zip from the [releases page](https://github.com/who-fic-rust/who-fic-rust/releases)
or use the PowerShell installer below.

Windows (`x64` and `arm64`), with [Chocolatey](https://chocolatey.org):

```powershell
choco install who-fic
```

The Chocolatey package is not in Chocolatey's community repository yet. Until it
is, install the `.nupkg` attached to the [releases page](https://github.com/who-fic-rust/who-fic-rust/releases),
download the Windows zip, or use the PowerShell installer below.

Windows (`x64` and `arm64`), with [Scoop](https://scoop.sh) (SHA-256 verified):

```powershell
scoop bucket add who-fic-rust https://github.com/who-fic-rust/who-fic-rust
scoop install who-fic-rust/who-fic
```

Shell installer (macOS and Linux, `arm64` and `x86_64`, SHA-256 verified):

```sh
curl --proto '=https' --tlsv1.2 -LsSf https://github.com/who-fic-rust/who-fic-rust/releases/latest/download/who-fic-cli-installer.sh | sh
```

PowerShell installer (Windows, `x64` and `arm64`):

```powershell
powershell -ExecutionPolicy Bypass -c "irm https://github.com/who-fic-rust/who-fic-rust/releases/latest/download/who-fic-cli-installer.ps1 | iex"
```

This script does not verify checksums. For SHA-256 verification, use Scoop,
or download the `.zip` from the releases page and check it against its
`.sha256` file.

With [`cargo-binstall`](https://github.com/cargo-bins/cargo-binstall):

```sh
cargo binstall who-fic-cli
```

Any platform, with Rust 1.99 or later:

```sh
cargo install who-fic-cli
```

## `who-fic fake`

Prints syntactically valid codes with invented titles. No WHO content is
included.

```sh
who-fic fake                                # 10 of each classification, TSV
who-fic fake --kind icd11 --count 3         # one classification
who-fic fake --seed 42 --format json        # reproducible JSON
```

## `who-fic check`

Checks the syntax of codes and prints their canonical form. It cannot tell
whether WHO assigns a code, because that needs WHO's data.

```sh
who-fic check a00.0 KAB.DB.AD               # try every classification
who-fic check --kind icd11 '2A00.00&XH4XZ9' # one classification; clusters work
cut -f1 codes.tsv | who-fic check -f json   # one code per line from stdin
```

The exit status is 1 if any code is invalid.

See `who-fic <command> --help` and
[the specification](https://github.com/who-fic-rust/who-fic-rust/blob/main/specs/who-fic-cli.md).

## Library example

```rust
use clap::Parser;
use who_fic_cli::{Cli, CliError, run};

fn main() -> Result<(), CliError> {
    let cli = Cli::parse_from([
        "who-fic", "fake", "--kind", "icd11", "--count", "3", "--seed", "42",
    ]);
    run(
        &cli,
        &mut std::io::stdin().lock(),
        &mut std::io::stdout(),
        &mut std::io::stderr(),
    )
}
```

## License

Licensed under any one of the following, at your option: `MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only OR OGL-UK-3.0 OR CC-BY-SA-4.0`. See [LICENSE-MIT](LICENSE-MIT), [LICENSE-APACHE](LICENSE-APACHE), and the [repository LICENSE.md](https://github.com/who-fic-rust/who-fic-rust/blob/main/LICENSE.md).
