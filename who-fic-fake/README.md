# who-fic-fake

[![crates.io](https://img.shields.io/crates/v/who-fic-fake.svg)](https://crates.io/crates/who-fic-fake)
[![docs.rs](https://img.shields.io/docsrs/who-fic-fake)](https://docs.rs/who-fic-fake)
[![CI](https://github.com/who-fic-rust/who-fic-rust/actions/workflows/ci.yml/badge.svg)](https://github.com/who-fic-rust/who-fic-rust/actions/workflows/ci.yml)
[![license](https://img.shields.io/crates/l/who-fic-fake.svg)](#license)

Fake data for the WHO Family of International Classifications (FIC):
syntactically valid ICD-10, ICD-11, ICF and ICHI codes with invented titles,
for tests and demos. No WHO content is included. A generated code may happen
to equal one WHO has assigned; its title says nothing about that code.

## Install

Not yet released on crates.io; once it is:

```toml
[dependencies]
who-fic-fake = "0.2"
```

## Example

```rust
use who_fic_fake::{Fake, FakeError, Kind};

fn main() -> Result<(), FakeError> {
    let mut fake = Fake::from_seed(42);
    for record in fake.records(Kind::Icd11, 3)? {
        println!("{}\t{}", record.code(), record.title());
    }
    Ok(())
}
```

Equal seeds give equal output within one version. See
[the specification](https://github.com/who-fic-rust/who-fic-rust/blob/main/specs/who-fic-fake.md).

## License

Licensed under any one of the following, at your option: `MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only OR OGL-UK-3.0 OR CC-BY-SA-4.0`. See [LICENSE-MIT](LICENSE-MIT), [LICENSE-APACHE](LICENSE-APACHE), and the [repository LICENSE.md](https://github.com/who-fic-rust/who-fic-rust/blob/main/LICENSE.md).
