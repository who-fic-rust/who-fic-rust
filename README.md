# WHO-FIC-Rust

[![CI](https://github.com/who-fic-rust/who-fic-rust/actions/workflows/ci.yml/badge.svg)](https://github.com/who-fic-rust/who-fic-rust/actions/workflows/ci.yml)
[![license](https://img.shields.io/badge/license-7%20choices-blue.svg)](#license)

Rust crates for the World Health Organization (WHO) Family of
International Classifications (FIC):

- International Classification of Diseases (ICD)
- International Classification of Functioning, Disability and Health (ICF)
- International Classification of Health Interventions (ICHI)

## Crates

| Crate | | Description |
|---|---|---|
| [`who-fic`](who-fic) | [![crates.io](https://img.shields.io/crates/v/who-fic.svg)](https://crates.io/crates/who-fic) | Thin wrapper: every crate behind a feature (ICD, ICF, ICHI by default) |
| [`who-fic-core`](who-fic-core) | [![crates.io](https://img.shields.io/crates/v/who-fic-core.svg)](https://crates.io/crates/who-fic-core) | Shared logic: `Classification`, `FicError` |
| [`who-fic-icd`](who-fic-icd) | [![crates.io](https://img.shields.io/crates/v/who-fic-icd.svg)](https://crates.io/crates/who-fic-icd) | ICD-10 and ICD-11 code types |
| [`who-fic-icf`](who-fic-icf) | [![crates.io](https://img.shields.io/crates/v/who-fic-icf.svg)](https://crates.io/crates/who-fic-icf) | ICF code types |
| [`who-fic-ichi`](who-fic-ichi) | [![crates.io](https://img.shields.io/crates/v/who-fic-ichi.svg)](https://crates.io/crates/who-fic-ichi) | ICHI code types |
| [`who-fic-linearization`](who-fic-linearization) | [![crates.io](https://img.shields.io/crates/v/who-fic-linearization.svg)](https://crates.io/crates/who-fic-linearization) | Parser for WHO's shared TSV export format (ICD-11/ICF/ICHI) |
| [`who-fic-claml`](who-fic-claml) | [![crates.io](https://img.shields.io/crates/v/who-fic-claml.svg)](https://crates.io/crates/who-fic-claml) | Parser for ClaML (ISO 13120) XML, used by ICD-10 |
| [`who-fic-icd-api`](who-fic-icd-api) | [![crates.io](https://img.shields.io/crates/v/who-fic-icd-api.svg)](https://crates.io/crates/who-fic-icd-api) | Async client for hosted or local WHO ICD-API deployments |
| [`who-fic-fake`](who-fic-fake) | [![crates.io](https://img.shields.io/crates/v/who-fic-fake.svg)](https://crates.io/crates/who-fic-fake) | Fake codes and invented titles for tests and demos |
| [`who-fic-cli`](who-fic-cli) | [![crates.io](https://img.shields.io/crates/v/who-fic-cli.svg)](https://crates.io/crates/who-fic-cli) | The `who-fic` command: `who-fic check`, `who-fic fake` |

Each crate implements code **syntax, structure, and validation** — parsing,
formatting, hierarchy navigation, and (where applicable) an optional loader
for a WHO export file you supply yourself. WHO's classification *content*
(titles, definitions, the full tabular lists) is copyrighted by WHO and
never vendored by these crates — see
[specs/architecture.md](specs/architecture.md) for the full rationale.

## Command line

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

Then check the syntax of some codes, or print fake records:

```sh
who-fic check 8b20 KAB.DB.AD
who-fic fake --kind icd11 --count 3 --seed 42
```

## Documentation

- [Documentation site (GitHub Pages)](https://who-fic-rust.github.io/who-fic-rust/) — crate links, quick start, and published workspace API docs
- **New here? Start with [TUTORIAL.md](TUTORIAL.md)** — a guided
  walkthrough of the crates, code parsing through the live API
  client.
- [FAQ.md](FAQ.md) — specific questions ("does this validate a code
  exists?", "is this crate async?", "will a future release break my
  code?") that don't fit a walkthrough
- [plan.md](plan.md) — project goals, design principles, architecture
- [tasks.md](tasks.md) — task breakdown and what's shipped
- [specs/](specs/index.md) — detailed per-crate specifications (the
  single source of truth for documented behavior)
- [CHANGELOG.md](CHANGELOG.md)
- [CONTRIBUTING.md](CONTRIBUTING.md) — for contributors
- [SECURITY.md](SECURITY.md) — reporting a vulnerability
- [AGENTS.md](AGENTS.md) — for AI coding
  agents working in this repository; [llms.txt](llms.txt) and
  [llms.json](llms.json) summarize the project for AI tools

## License

Licensed under any one of the following, at your option (see [LICENSE.md](LICENSE.md); full texts in [LICENSES/](LICENSES/)):
`MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only OR OGL-UK-3.0 OR CC-BY-SA-4.0`.

These licenses cover this repository's code only, not WHO's ICD, ICF, or ICHI content.
