# Spec: `who-fic-core`

The logic shared across classifications. `who-fic` re-exports all of it, so
`who_fic::Classification` and `who_fic_core::Classification` are the same
type. Versions in lockstep with `who-fic`.

## Features

`icd`, `icf`, `ichi`, none enabled by default: each depends on that
classification crate and adds its `From` conversions into `FicError`.

## Types

### `Classification`

Identifies a member of the family, for use in APIs that handle codes from
multiple classifications (routing, tagging, diagnostics):

```rust
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Classification {
    Icd10,
    Icd11,
    Icf,
    Ichi,
}
```

- `as_str(&self) -> &'static str`, `AsRef<str>`, and `Display` print the
  conventional short name: `"ICD-10"`, `"ICD-11"`, `"ICF"`, `"ICHI"`.
- `FromStr` (and `TryFrom<&str>`, which delegates to `FromStr`) accepts
  the short names case-insensitively and ignores *all*
  hyphens, wherever they appear (`"icd11"`, `"ICD-11"`, and degenerate
  forms like `"I-C-F"` all parse). Its error type is
  `ParseClassificationError`, a single-field struct (`Debug + Clone +
  PartialEq + Eq + Display + std::error::Error`; not `#[non_exhaustive]`,
  and the offending input is reported via `Display`, not an accessor).
- `#[non_exhaustive]` because WHO-FIC contains related and derived
  classifications that may be added later.

### `FicError`

The shared parse-error shape:

```rust
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FicError {
    Empty,
    InvalidLength { expected: &'static str, found: usize },
    InvalidCharacter { position: usize, found: char },
    InvalidStructure { reason: &'static str },
}
```

Implements `Display` + `std::error::Error` (messages: `"empty input"`,
`"invalid length: expected {expected}, found {found}"`, `"invalid
character {found:?} at position {position}"`, `"invalid structure:
{reason}"`). Subcrates define error types of their own with the same
four-variant *shape* (to remain independent of the umbrella), but not
field-for-field identical: the two ICD errors' `InvalidLength` has no
`expected` field (the `From` impl synthesizes one), and every
`IchiParseError` variant carries an extra `axis: Option<Axis>` (the
`From` impl drops it). `who-fic-core` provides `From` conversions to
`FicError` for the four *parse* errors — `Icd10ParseError`,
`Icd11ParseError`, `IcfParseError`, `IchiParseError` — gated on the
matching feature, so multi-classification callers can unify on one error
type. The four data-loading `*Index` error types deliberately have no
`From<…> for FicError`: they are I/O-ish loader errors, not code parse
errors.

### `AnyCode` (deliberately deferred)

A `who_fic::AnyCode` enum wrapping any classification's code type is
plausible but not part of the initial scope; add it only when a concrete
consumer needs it. Recorded here so the decision is visible.

## Tests

- `Classification` `FromStr`/`Display` round trip.
- `From<subcrate error> for FicError` conversions preserve variant meaning.
