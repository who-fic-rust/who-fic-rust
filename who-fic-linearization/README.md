# who-fic-linearization

[![crates.io](https://img.shields.io/crates/v/who-fic-linearization.svg)](https://crates.io/crates/who-fic-linearization)
[![docs.rs](https://img.shields.io/docsrs/who-fic-linearization)](https://docs.rs/who-fic-linearization)
[![CI](https://github.com/who-fic-rust/who-fic-rust/actions/workflows/ci.yml/badge.svg)](https://github.com/who-fic-rust/who-fic-rust/actions/workflows/ci.yml)
[![license](https://img.shields.io/crates/l/who-fic-linearization.svg)](#license)

A parser for WHO's **Simplified Linearization Output** format: the
tab-separated export WHO's ICD-11 Maintenance Platform
(`icd.who.int/dev11/downloads`) produces for ICD-11 (MMS), ICF, and ICHI.
All three classifications export from the same platform in the same base
tabular shape, which is why this is one general-purpose crate rather than
three copies of the same parser.

Part of the [WHO-FIC-Rust](https://github.com/who-fic-rust/who-fic-rust)
workspace. This crate is **format-only** — it has no knowledge of ICD,
ICF, or ICHI code syntax. See
[`who-fic-icd`](https://crates.io/crates/who-fic-icd)'s `icd11::linearization`
module, [`who-fic-icf`](https://crates.io/crates/who-fic-icf)'s
`linearization` module, and
[`who-fic-ichi`](https://crates.io/crates/who-fic-ichi)'s `linearization`
module for the classification-specific adapters built on top of this crate.

This crate parses a file the *user* supplies (downloaded from
`icd.who.int/dev11/downloads` under WHO's own terms) — it does not fetch,
bundle, or embed WHO's classification content.

## Install

```toml
[dependencies]
who-fic-linearization = "0.4"
```

## Example

```rust
fn main() -> Result<(), Box<dyn std::error::Error>> {
    use who_fic_linearization::LinearizationReader;

    let tsv = "\u{feff}Foundation URI\tLinearization (release) URI\tCode\tBlockId\tTitle\tClassKind\tDepthInKind\tIsResidual\tPrimaryLocation\tChapterNo\tBrowserLink\tisLeaf\tnoOfNonResidualChildren\tVersion:x\n\
               http://id.who.int/icd/entity/900000003\thttp://id.who.int/icd/release/11/beta/mms/900000003\t1A00\t\t\"- - - Example category\"\tcategory\t1\tFalse\tTrue\t01\t\"link\"\tTrue\t0\n";

    for result in LinearizationReader::from_str(tsv) {
        let row = result?;
        assert_eq!(row.code(), Some("1A00"));
        assert_eq!(row.title(), "Example category"); // depth-dash markers stripped
    }
    Ok(())
}
```

More runnable examples in [`examples/`](examples): `stream_and_filter.rs`
streams a multi-row export, tells chapter/block/category rows apart, and
handles a malformed row without aborting the rest of the stream.

The reader checks column names and order before it yields data. An
unsupported header ends the stream with `LinearizationError::InvalidHeader`.
To track rows skipped or replaced during indexing, call the classification
adapter's `from_rows_checked` with a callback for `IndexIssue` and the row.

## License

Licensed under any one of the following, at your option: `MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only OR OGL-UK-3.0 OR CC-BY-SA-4.0`. See [LICENSE-MIT](LICENSE-MIT), [LICENSE-APACHE](LICENSE-APACHE), and the [repository LICENSE.md](https://github.com/who-fic-rust/who-fic-rust/blob/main/LICENSE.md).
