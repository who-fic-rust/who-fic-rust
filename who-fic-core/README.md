# who-fic-core

[![crates.io](https://img.shields.io/crates/v/who-fic-core.svg)](https://crates.io/crates/who-fic-core)
[![docs.rs](https://img.shields.io/docsrs/who-fic-core)](https://docs.rs/who-fic-core)
[![CI](https://github.com/who-fic-rust/who-fic-rust/actions/workflows/ci.yml/badge.svg)](https://github.com/who-fic-rust/who-fic-rust/actions/workflows/ci.yml)
[![license](https://img.shields.io/crates/l/who-fic-core.svg)](#license)

Shared logic for the WHO Family of International Classifications (FIC):
`Classification`, `FicError` and the conversions into it. Most users want
[`who-fic`](https://crates.io/crates/who-fic), which re-exports all of this.

## Example

```rust
use who_fic_core::{Classification, ParseClassificationError};

fn main() -> Result<(), ParseClassificationError> {
    let classification: Classification = "icd-11".parse()?;
    assert_eq!(classification.as_str(), "ICD-11");
    Ok(())
}
```

## Features

- `icd`, `icf`, `ichi` (none by default): `From` conversions from that
  classification's parse errors into `FicError`.

## License

Licensed under any one of the following, at your option: `MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only OR OGL-UK-3.0 OR CC-BY-SA-4.0`. See [LICENSE-MIT](LICENSE-MIT), [LICENSE-APACHE](LICENSE-APACHE), and the [repository LICENSE.md](https://github.com/who-fic-rust/who-fic-rust/blob/main/LICENSE.md).
