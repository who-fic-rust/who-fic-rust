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
| [`who-fic-core`](who-fic-core) | not yet released | Shared logic: `Classification`, `FicError` |
| [`who-fic-icd`](who-fic-icd) | [![crates.io](https://img.shields.io/crates/v/who-fic-icd.svg)](https://crates.io/crates/who-fic-icd) | ICD-10 and ICD-11 code types |
| [`who-fic-icf`](who-fic-icf) | [![crates.io](https://img.shields.io/crates/v/who-fic-icf.svg)](https://crates.io/crates/who-fic-icf) | ICF code types |
| [`who-fic-ichi`](who-fic-ichi) | [![crates.io](https://img.shields.io/crates/v/who-fic-ichi.svg)](https://crates.io/crates/who-fic-ichi) | ICHI code types |
| [`who-fic-linearization`](who-fic-linearization) | [![crates.io](https://img.shields.io/crates/v/who-fic-linearization.svg)](https://crates.io/crates/who-fic-linearization) | Parser for WHO's shared TSV export format (ICD-11/ICF/ICHI) |
| [`who-fic-claml`](who-fic-claml) | [![crates.io](https://img.shields.io/crates/v/who-fic-claml.svg)](https://crates.io/crates/who-fic-claml) | Parser for ClaML (ISO 13120) XML, used by ICD-10 |
| [`who-fic-icd-api`](who-fic-icd-api) | [![crates.io](https://img.shields.io/crates/v/who-fic-icd-api.svg)](https://crates.io/crates/who-fic-icd-api) | Async client for hosted or local WHO ICD-API deployments |
| [`who-fic-fake`](who-fic-fake) | not yet released | Fake codes and invented titles for tests and demos |
| [`who-fic-cli`](who-fic-cli) | not yet released | The `who-fic` command: `who-fic fake` |

Each crate implements code **syntax, structure, and validation** — parsing,
formatting, hierarchy navigation, and (where applicable) an optional loader
for a WHO export file you supply yourself. WHO's classification *content*
(titles, definitions, the full tabular lists) is copyrighted by WHO and
never vendored by these crates — see
[specs/architecture.md](specs/architecture.md) for the full rationale.

## Command line

With Homebrew:

```sh
brew tap who-fic-rust/who-fic https://github.com/who-fic-rust/who-fic-rust
brew install who-fic
```

Or from a checkout:

```sh
cargo install --path who-fic-cli
who-fic fake --kind icd11 --count 3 --seed 42
```

## Documentation

- [Documentation site (GitHub Pages)](https://who-fic-rust.github.io/who-fic-rust/) — crate links, quick start, and published workspace API docs
- **New here? Start with [TUTORIAL.md](TUTORIAL.md)** — a guided
  walkthrough of all seven crates, code parsing through the live API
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
