# who-fic-claml

[![crates.io](https://img.shields.io/crates/v/who-fic-claml.svg)](https://crates.io/crates/who-fic-claml)
[![docs.rs](https://img.shields.io/docsrs/who-fic-claml)](https://docs.rs/who-fic-claml)
[![CI](https://github.com/who-fic-rust/who-fic-rust/actions/workflows/ci.yml/badge.svg)](https://github.com/who-fic-rust/who-fic-rust/actions/workflows/ci.yml)
[![license](https://img.shields.io/crates/l/who-fic-claml.svg)](#license)

A parser for **ClaML** (Classification Markup Language), the XML format
standardized as ISO 13120 for exchanging healthcare classification
systems. WHO distributes ICD-10 in ClaML.

Part of the [WHO-FIC-Rust](https://github.com/who-fic-rust/who-fic-rust)
workspace. This crate is **format-only** — it has no ICD-10-specific
knowledge. See [`who-fic-icd`](https://crates.io/crates/who-fic-icd)'s
`icd10::claml` module for the ICD-10-specific adapter built on top of this
crate.

This crate parses XML the *user* supplies (obtained under WHO's or the
relevant maintainer's own terms) — it does not fetch, bundle, or embed
classification content.

XML 1.0 character and reference checks also apply to skipped elements
and attributes. Titles and labels keep well-formed unknown entity names
such as `&custom;` verbatim. The parser does not load external entity
definitions.

If the file includes an XML declaration, the parser checks its version,
encoding name and standalone setting. Supply UTF-8 input even when an
export has been converted from a different encoding.

## Install

```toml
[dependencies]
who-fic-claml = "0.7"
```

## Example

```rust
fn main() -> Result<(), Box<dyn std::error::Error>> {
    use who_fic_claml::ClamlDocument;
    use std::str::FromStr;

    let xml = r#"
    <ClaML version="2.0">
      <Class code="A00" kind="category">
        <SuperClass code="A00-A09"/>
        <Rubric kind="preferred">
          <Label xml:lang="en">Example category</Label>
        </Rubric>
      </Class>
    </ClaML>
    "#;

    let doc = ClamlDocument::from_str(xml)?;
    let class = doc.classes().first().ok_or("missing class")?;
    assert_eq!(class.code(), "A00");
    assert_eq!(class.preferred_label("en"), Some("Example category"));
    Ok(())
}
```

More runnable examples in [`examples/`](examples): `walk_hierarchy.rs`
builds a code → `Class` index and walks `SuperClass` references up to the
chapter.

## License

Licensed under any one of the following, at your option: `MIT OR Apache-2.0 OR BSD-3-Clause OR GPL-2.0-only OR GPL-3.0-only OR OGL-UK-3.0 OR CC-BY-SA-4.0`. See [LICENSE-MIT](LICENSE-MIT), [LICENSE-APACHE](LICENSE-APACHE), and the [repository LICENSE.md](https://github.com/who-fic-rust/who-fic-rust/blob/main/LICENSE.md).
