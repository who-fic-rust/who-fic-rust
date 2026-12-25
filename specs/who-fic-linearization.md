# Spec: `who-fic-linearization`

A parser for WHO's **Simplified Linearization Output** format: the
tab-separated export WHO's ICD-11 Maintenance Platform (`icd.who.int/dev11`)
produces for ICD-11 linearizations (MMS — Mortality and Morbidity
Statistics), ICF, and ICHI. All three classifications are exported from the
same platform in the same base tabular shape, which is why this is one
general-purpose crate rather than three copies of the same parser.

This crate is **format-only**: it turns rows of the export into a typed
`LinearizationRow` struct. It does not know about ICD/ICF/ICHI code syntax
or semantics — that mapping lives in each classification crate's own
optional `linearization` feature (see `specs/who-fic-icd.md`,
`specs/who-fic-icf.md`, `specs/who-fic-ichi.md`), which depends on this
crate and adapts `LinearizationRow`s into that classification's typed codes.

Per the workspace's licensing stance ([architecture.md](architecture.md)):
this crate parses a `Read`/`str` the *user* supplies (a file they downloaded
themselves from `icd.who.int/dev11/downloads`, under WHO's terms) — it does
not fetch, bundle, or embed WHO's classification content.

## File shape (verified against real downloads, 2026-08)

Downloaded as a `.zip` from `icd.who.int/dev11/downloads` (e.g.
`LinearizationMiniOutput-MMS-en.zip`, `...-ICF-en.zip`, `...-ICHI-en.zip`),
each containing a `.txt` (this crate's target) and an `.xlsx` (out of
scope — the crate does not parse Excel).

The `.txt` is:
- UTF-8 encoded, with a leading byte-order mark (BOM) on the first line —
  the parser must strip it.
- Tab-separated (`\t`), one row per line, first line is the header.
- Fields are inconsistently quoted CSV-style (double quotes, `""` for an
  embedded quote) — `Title` and `BrowserLink` are always quoted in
  practice, most other fields are bare. The parser must handle a field
  being either quoted-CSV-style or bare, not assume one or the other.
- Trailing empty fields on a line may be omitted (short line) rather than
  present as empty tab-separated slots — the parser must not require every
  row to have exactly the header's column count. Missing trailing columns
  default per field type: `Option`-typed fields to `None`, booleans to
  `false`, integers to `0` — so for the non-`Option` fields
  (`is_residual`, `is_leaf`, `depth_in_kind`,
  `no_of_non_residual_children`) a short line is indistinguishable from
  an explicit `False`/`0`.
- Quoted-vs-bare is detected from the field's first character only: a
  field starting with `"` is parsed as quoted-CSV (so a *bare* field that
  merely begins with a quote is a parse error, not taken literally).
  Boolean fields parse case-insensitively (`True`/`TRUE`/`true`). Blank
  lines between rows are skipped. Quoted fields cannot contain embedded
  newlines — reading is line-oriented.
- The first read validates the header before interpreting any data.
  Accept the 13 common names in the order below or those names followed
  by all six MMS columns. Both allow a final `Version:` field. Read
  quoted names with the row scanner and trim surrounding whitespace.
  Reordered, duplicated, missing, extra or malformed header fields yield
  `InvalidHeader { line: 1 }` once and terminate iteration. An empty
  stream still yields no rows. Data rows may still omit trailing fields.

### Header/columns

Common to all three classifications (MMS, ICF, ICHI):

| # | Column | Notes |
|---|---|---|
| 1 | `Foundation URI` | e.g. `http://id.who.int/icd/entity/900000003`; **empty** for residual (`.Y`/`.Z`) rows |
| 2 | `Linearization (release) URI` | always present; residual rows have a `/other` or `/unspecified` suffix |
| 3 | `Code` | empty for `chapter`/`block` rows; the classification's code for `category` rows |
| 4 | `BlockId` | empty for `category`/`chapter` rows; e.g. `BlockL1-1A0` for `block` rows |
| 5 | `Title` | quoted; leading repeated `"- "` markers encode depth (redundant with `DepthInKind`) — strip them when exposing the title |
| 6 | `ClassKind` | one of `chapter`, `block`, `category` (open-ended — treat as a string, not a closed enum, in case WHO adds kinds) |
| 7 | `DepthInKind` | integer, depth within its `ClassKind` |
| 8 | `IsResidual` | `True`/`False` |
| 9 | `PrimaryLocation` | `True`/`False`/empty |
| 10 | `ChapterNo` | e.g. `01`; empty for ICF/ICHI in practice |
| 11 | `BrowserLink` | an Excel `=hyperlink(...)` formula string — exposed after the standard CSV unquoting (outer quotes stripped, `""` → `"`) but not otherwise parsed |
| 12 | `isLeaf` | `True`/`False` |
| 13 | `noOfNonResidualChildren` | integer |
| trailing | `Version:<timestamp>` | the header's last column name embeds the export timestamp; there is no corresponding data column — this is a header-only artifact, not a real 14th field |

**MMS only** — 6 additional columns after column 13:

| # | Column |
|---|---|
| 14 | `Primary tabulation` (`True`/`False`/empty) |
| 15–19 | `Grouping1`…`Grouping5` (block-id references for postcoordination groupings; empty when unused) |

## Empty columns (requirement LIN-1)

- **LIN-1. An empty column means absent / not applicable.** WHO's exports
  leave non-applicable columns empty (and may omit trailing columns). For
  the non-`Option` typed columns, a column that is empty after trimming
  (or missing from a short line) is *absent*, and the declared default
  applies only then:

  | Column | Type | Absent default |
  |---|---|---|
  | `DepthInKind` | `u32` | `0` |
  | `noOfNonResidualChildren` | `u32` | `0` |
  | `IsResidual` | `bool` | `false` |
  | `isLeaf` | `bool` | `false` |

  `PrimaryLocation` and `Primary tabulation` are tri-state: empty is `None`,
  never `false`. Any **non-empty** value that is not valid for the column
  type is an error, never defaulted: a boolean must be `True`/`False`
  (case-insensitive), else `InvalidBoolean { line, field, found }`; an
  integer must parse as `u32`, else `InvalidInteger { line, field, found }`.
  Implemented in `who-fic-linearization/src/row.rs` (`parse_bool`,
  `parse_u32`), which cite this id per RCA-IN-3 (see
  [../spec/rust-checked-arithmetic/index.md](../spec/rust-checked-arithmetic/index.md)).

## Line numbers (LIN-2)

Physical lines include the header, blank lines and the attempted line on
an I/O failure. The reader starts at zero and reports exact one-based
`usize` positions through `usize::MAX` (RCA-DECL-1). EOF consumes no
line. If another line or read error would overflow, return
`LineNumberOverflow { last_line }` and stop. Only for this error,
`line()` identifies the last representable line. No rounding, missing
position or substitute line number applies. I/O errors terminate iteration.

## Line length (LIN-3)

A line may hold up to 1,048,576 bytes (1 MiB) without its line ending: an
exact `usize` byte count from zero, limit included (RCA-DECL-1). WHO's rows are
a few hundred bytes; the limit bounds the memory that one line of untrusted
input can take. The reader buffers at most two bytes more, for `\r\n`. A longer
line returns `LineTooLong { line, limit }` and ends iteration. Nothing is
truncated.

Retain at most 13 fields for a common row and 19 for MMS. Surplus
columns are ignored after checking their quoting, including the terminal
error rule in LIN-4. The header accepts at most 20 fields including the
optional version field. These bounds also limit field storage for dense
runs of delimiters (RCA-LEN-4).

## End of iteration (LIN-4)

Iteration ends after an I/O error, `InvalidHeader`, `LineNumberOverflow`,
`LineTooLong` and `UnterminatedQuotedField`. The last usually means that a
quoted field holds a line break, so the next lines are pieces of that field and
could pass for rows. After any other row error the reader continues with the
next line.

## Types

- `LinearizationRow` (`Clone + Debug + PartialEq + Eq`) — one row, all
  fields above as typed accessors
  (`foundation_uri() -> Option<&str>`, `linearization_uri() -> &str`,
  `code() -> Option<&str>`, `block_id() -> Option<&str>`,
  `title() -> &str` — depth markers stripped, `class_kind() -> &str`,
  `depth_in_kind() -> u32`, `is_residual() -> bool`,
  `primary_location() -> Option<bool>`, `chapter_no() -> Option<&str>`,
  `browser_link() -> Option<&str>`, `is_leaf() -> bool`,
  `no_of_non_residual_children() -> u32`,
  `primary_tabulation() -> Option<bool>` and
  `groupings() -> &[String]` — the last two `None`/empty unless the file
  had the MMS-only columns).
- `LinearizationReader<R>` — streaming row iterator
  (`Iterator<Item = Result<LinearizationRow, LinearizationError>>` where
  `R: std::io::Read`; the bound sits on the impls, the struct itself is
  unbounded) so callers don't have to load a multi-megabyte export into
  memory at once. The header line is consumed lazily by the first
  `next()`. Constructors: `::from_reader(R)`, plus an *inherent* (not
  trait) `LinearizationReader::from_str(&str)` defined only on the
  concrete `LinearizationReader<Cursor<Vec<u8>>>` — it copies the input,
  trading an allocation for a simple return type.
- `LinearizationError` (`#[non_exhaustive]`, `Clone + Debug + PartialEq +
  Eq`, `std::error::Error + Display`) — variants `Io { line, message }`,
  `UnterminatedQuotedField { line }`, `TrailingDataAfterQuotedField {
  line }`, `InvalidBoolean { line, field, found }`, `InvalidInteger {
  line, field, found }`, `LineNumberOverflow { last_line }`, `InvalidHeader { line }`, `LineTooLong { line, limit }`, with `line() -> usize` reporting the 1-based
  line number (the header counts as line 1). This crate is not a WHO-FIC
  *code* crate, so the shape deliberately doesn't match `FicError`
  variant-for-variant.

- `IndexIssue` is the shared diagnostic vocabulary for the classification
  adapters' `from_rows_checked` callbacks. The adapters perform the code
  validation and emit `MissingCode`, `InvalidCode` or `DuplicateCode`, and for ICD-11
  `ExtensionCode`.
  The format reader does no classification-specific validation.

## Non-goals

- No code-syntax validation (that's each classification crate's job).
- No `.xlsx` parsing.
- No network fetching of the export.
- No semantic understanding of `Grouping1`–`5` beyond exposing them as
  strings — full postcoordination semantics for ICD-11 remain out of scope
  workspace-wide (see plan.md risks).

## `serde`

The optional feature derives `Serialize` and `Deserialize` on `IndexIssue`
and `LinearizationRow`
(it's a plain data struct here, unlike the code types elsewhere in the
workspace — there's no canonical single-string form to round-trip
through). Side effect worth knowing: `Deserialize` is the one way to
construct a `LinearizationRow` outside this crate — there is otherwise no
public constructor. Round-trip tests live in `tests/main/serde.rs`.

## Tests

Use small, hand-written fixtures (a handful of representative lines in the
real header + row shape documented above) — do not vendor WHO's actual
export files. Cover: a `chapter` row, a `block` row, a `category` row, a
residual (`.Y`/`.Z`) row with empty `Foundation URI`, a short line missing
trailing columns, an MMS-style row with `Grouping` columns present, an
ICF/ICHI-style row without them, a malformed line (wrong quoting) — with
the expected `LinearizationError` and line number. `tests/main/proptest.rs`
adds property tests (parser never panics on arbitrary input, among
others).
