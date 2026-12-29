# Spec: `who-fic-icd`

International Classification of Diseases (ICD): the global standard for
recording and reporting diseases, disorders, injuries, and related health
conditions, for mortality/morbidity statistics and clinical documentation.

Reference: https://www.who.int/standards/classifications/classification-of-diseases

Two revisions are in wide use and both are in scope, as modules of this one
crate: **ICD-10** (legacy, still dominant in many systems) and **ICD-11**
(current, in effect since 2022). They have different code syntaxes and must
not share a code type.

```
who-fic-icd            (also exports const CLASSIFICATION: &str = "ICD")
├── icd10   module: Icd10Code, Icd10Chapter, Icd10ParseError
│   └── claml           feature-gated: Icd10ClamlIndex, Icd10ClassEntry,
│                       Icd10ClamlError, Icd10ClamlIssue
└── icd11   module: Icd11Code, Icd11Chapter, ExtensionCode, Cluster,
    │       ClusterStem, Icd11ParseError
    └── linearization   feature-gated: Icd11LinearizationIndex,
                        Icd11ClassEntry, Icd11LinearizationError, IndexIssue
```

If a revision's scope grows substantially (data loaders, per-revision
tooling), promote its module to a subcrate (`who-fic-icd-10`,
`who-fic-icd-11`) re-exported here — not before.

All types follow the workspace code-type conventions
([architecture.md](architecture.md)); canonical form is uppercase.

## Module `icd10`

### Code syntax

```
code        = category [ "." subdivision ]
category    = letter digit digit            ; "A00" … "Z99"
subdivision = 1*2( digit / letter )         ; commonly one digit, e.g. "I63.9"
```

- `Icd10Code` accessors: `as_str(&self) -> &str`, `category(&self) -> &str`
  (3 chars), `subdivision(&self) -> Option<&str>`,
  `chapter(&self) -> Option<Icd10Chapter>`.
  `chapter()` returns `Option` rather than a bare `Icd10Chapter`: several
  numeric sub-ranges within an otherwise-assigned letter (e.g. `D49`,
  `E91`–`E99`, `K94`–`K99`) are reserved/unassigned by WHO, so a total
  function would have to fabricate a chapter for codes WHO has not
  assigned one to. `None` means "this category isn't in any chapter's
  assigned range," not "parsing failed."
- Dagger/asterisk markers (`†`, `*`) and national extensions (e.g. ICD-10-CM
  7-character codes) are **out of scope**; parser rejects them. Document this
  prominently — it is the most likely user surprise.

### `Icd10Chapter`

`#[non_exhaustive]` enum of the 22 chapters (I–XXII), implementing
`as_str(&self) -> &'static str` (Roman numeral `"I"`–`"XXII"`), `AsRef<str>`,
and `Display`, with
`Icd10Chapter::from_category(&str) -> Option<Icd10Chapter>` as the
standalone range lookup behind `Icd10Code::chapter()`. The internal
ordinal is an exact `u32` category index (A00 = 0 through Z99 = 2599).
Invalid or missing categories and failed checked operations return
`None`, with no rounding or fallback. Parsing rejects lengths outside
3–6 characters before validating the category. Mapping from code
to chapter follows the official category ranges (chapter I is `A00–B99`,
chapter II `C00–D48`, etc. — note chapters are *not* aligned to single
letters; e.g. `D50` is chapter III, `H00` vs `H60` split chapters
VII/VIII). The full range table is a structural fact and is encoded in
the crate with a unit test per boundary.

## Module `icd11`

### Background

ICD-11 distinguishes the *Foundation* (a semantic network of entities with
URIs) from *linearizations*, chiefly the MMS (Mortality and Morbidity
Statistics), which is where codes live. This crate models MMS codes.
Foundation URIs/entity IDs are out of scope for the core crate (they
belong to [`who-fic-icd-api`](who-fic-icd-api.md), the live-API client
crate).

### Code syntax

```
stem       = chapterchar letter digit base34 [ "." 1*2base34 ]
extension  = "X" letter digit 1*3base34      ; 4 to 6 characters, no "."
chapterchar= digit / letter, not "X"         ; identifies the chapter
base34     = digit / letter
letter     = A–Z excluding "I" and "O"       ; excluded to avoid 1/0 confusion
```

Source: WHO ICD-11 Reference Guide, 1.2.4.1 "Code structure" (range
`1A00.00` to `ZZ9Z.ZZ`; "a letter in the second position"; "a forced number
at the third character position"; base-34 characters exclude `O` and `I`)
and 2.10.2 (cluster examples such as `BA41.0&XA7RE3&XA7NQ7`,
`DD51&XK8G/ME24.2&XT5R`), plus the ICD-API v2 release notes
(`2C25.Z&XK8G&XA9HN5`). Read 2026-12-10.

- Stem codes are 4 characters before any subdivision: e.g. `8B20`,
  `CA40`, with subdivisions like `CA40.0`. The third character is always
  a digit: `1AA0` fails with `InvalidCharacter { position: 2 }`.
- The letters `I` and `O` never appear in ICD-11 codes; the parser rejects
  them with `InvalidCharacter`.
- The second character is always a letter (distinguishes ICD-11 codes from
  ICD-10 at a glance); the parser enforces this.
- Codes beginning with `X` are **extension codes** (severity, anatomy,
  temporality, etc.), used only in postcoordination. Represent as either a
  distinct `ExtensionCode` type or an `is_extension()` flag — decide at
  implementation time; spec preference: distinct type, so stem-only APIs are
  type-enforced.
- Terminal `.Y` means "other specified", terminal `.Z` means "unspecified":
  expose `is_residual_other(&self)` / `is_residual_unspecified(&self)` (these
  check only the `.Y` / `.Z` subdivision suffixes). Per WHO's ICD-11
  Reference Guide 1.2.4.1, 4-character block-level residuals end in `Y`/`Z`
  without a dot, and chapters with more than 240 blocks also use `F`
  ("other specified") and `G` ("unspecified") as residuals due to block-space
  limits; because `F` and `G` are also ordinary base-34 characters in
  non-residual categories (e.g. `1C1F`, `CA0F`), general residual status
  cannot be determined from syntax alone — callers needing authoritative
  residual flags use `Icd11ClassEntry::is_residual()` from a loaded
  linearization export.

### `Icd11Chapter`

Enum of chapters 01–26 plus `V` (supplementary functioning assessment) and
`X` (extension codes). Derived from the code's leading character per the
official MMS chapter table (the leading character alone identifies the
chapter — WHO's reference guide states every code in a chapter shares the
same first character). Several leading characters (`0`, `T`, `U`, `W`, `Y`,
`Z`) are unassigned, so `Icd11Code::chapter(&self) -> Option<Icd11Chapter>`
returns `Option` for the same reason as `Icd10Code::chapter()` above.
`#[non_exhaustive]`; the char↔chapter mapping is also exposed directly as
`Icd11Chapter::from_leading_char(char) -> Option<Icd11Chapter>` and
`leading_char(&self) -> char`, and `Icd11Chapter` implements
`as_str(&self) -> &'static str` (`"01"`–`"26"`, `"V"`, `"X"`, matching
WHO's MMS `ChapterNo` column), `AsRef<str>`, and `Display`. Encoded with
boundary unit tests.
`Icd11Code` additionally exposes `as_str()`, `stem() -> &str`, and
`subdivision() -> Option<&str>`, mirroring the ICD-10 accessors.

### `ExtensionCode`

Codes starting with `X`, used only in postcoordination. A distinct type
from `Icd11Code` with its own flat grammar (`extension` above): `X`, a
letter, a digit, then 1 to 3 base-34 characters, never a `.` — e.g.
`XK8G`, `XN6P4`, `XA9HN5`. Every extension code in WHO's reference guide
has this shape. `Icd11Code::from_str` rejects `X`-prefixed input and
`ExtensionCode::from_str` requires it; both check the prefix first, so the
error is `InvalidStructure` regardless of the rest of the input.

After the prefix check, length is measured in Unicode scalar values.
Reject lengths outside 4–7 for stems and 4–6 for extensions with
`InvalidLength { found }` before allocating canonical strings (RCA-LEN-4).
Only ASCII characters pass validation. Positions count from zero.

Compatibility (0.5.1): before 0.5.1 extension codes used the stem grammar,
so dotted strings such as `XA00.6` parsed and flat 5–6 character codes
such as `XA9HN5` did not. Dotted extension strings are now rejected
(`InvalidCharacter` at the `.` for lengths 4–6), because WHO publishes none.
`ExtensionCode::stem()` and `subdivision()` are deprecated: `stem()`
returns the whole code and `subdivision()` always returns `None`. Use
`as_str()`. `ExtensionCode::chapter(&self) -> Icd11Chapter` is a total
function returning `Icd11Chapter::ChapterX`.

### Postcoordination clusters

An invalid character position in a cluster counts Unicode scalar values
from zero in the entire input, including separators (RCA-DECL-1).
The exact position fits in a `usize` within the input. An unrepresentable
offset fails with `InvalidStructure`. Length errors still describe the
individual stem or extension.

ICD-11 codes combine into clusters:

- `&` joins a stem code with extension code(s): `8B20&XK9J`
- `/` joins multiple stem codes into one clinical concept:
  `NA07.1/8B20` (varies by convention; both separators occur in cluster
  strings)

`Cluster` parses a cluster string into its parts and formats it back
canonically: a `Cluster` is one or more `/`-separated `ClusterStem`s
(`groups()`, with `stems()`/`extensions()` convenience iterators over
all groups), and each `ClusterStem` is one stem code plus zero or more
`&`-attached extension codes (`stem()`, `extensions()`). Empty segments
around `/` or `&` (e.g. `"8B20/"`, `"/8B20"`, `"8B20&"`, `"&XK8G"`,
`"8B20&&XK8G"`) fail with `Icd11ParseError::InvalidStructure`, reserving
`Icd11ParseError::Empty` strictly for an empty input string `""`. `Cluster`
implements `FromStr`, `TryFrom<&str>`, `From<Icd11Code>` (infallible
singleton cluster without re-parsing), and `IntoIterator` for both
`Cluster` (yielding owned `ClusterStem`) and `&Cluster` (yielding
`&ClusterStem`); `ClusterStem` is a read-only view obtained from a
parsed or promoted `Cluster` (it implements `Display` but cannot be
constructed or parsed on its own). Neither type is a code
type in the architecture.md sense (no `as_str()`, no ordering), though
under the `serde` feature both serialize and deserialize as canonical
strings. **Syntax only**: whether a given extension is *permitted* on a
given stem requires WHO data and is out of scope (see plan.md risks).

## Errors

`Icd10ParseError` and `Icd11ParseError`, per the shared error shape
(empty / invalid length / invalid character with position / invalid
structure; both crates' `InvalidLength` reports only `found` — no
`expected` field). `who-fic-core` provides `From` conversions to `FicError`.

The two data-loading modules add their own error types. `Icd11LinearizationError`
wraps `LinearizationError` via `From` (variant `Linearization`, with
`Error::source`). `Icd10ClamlError` has a single `InvalidCode` variant
that in practice is never returned — `from_document` takes an
already-parsed document and skips unparseable codes leniently; its
rustdoc documents this, and the `Result` signature is kept to match the
other three indexes (see architecture.md's construction asymmetry note).

## Data loading (optional)

Two independent optional features add title/hierarchy lookups sourced from
WHO's own exports — the user supplies the file; this crate never bundles
WHO content. Both follow the shared "Data-loading index conventions" in
[architecture.md](architecture.md) (`BTreeMap`-backed, `ClassEntry` carries
its own `code()`, `.iter()`/`IntoIterator` yield entries in ascending code
order, lenient row/class skipping vs. fatal source-file errors) — this
section only covers what's specific to ICD.

- **`claml` feature** (module `icd10::claml`, depends on
  [`who-fic-claml`](who-fic-claml.md)): adapts a parsed ClaML `Class` list
  into a lookup from `Icd10Code` to its preferred title and raw `kind`.
  `Icd10ClamlIndex::from_document(&ClamlDocument) -> Result<Self,
  Icd10ClamlError>` builds the index, skipping non-ICD-10-shaped classes
  (chapter/block entries whose `code` is a range like `"A00-A09"`, which
  don't parse as `Icd10Code`) rather than erroring.
  `from_document_in_language(&ClamlDocument, &str)` has the same return
  type and selects the first exact preferred label in document order.
  `from_document` delegates with `"en"`. A missing translation returns
  `Some("")` from `title`, just like an empty label. A missing code returns
  `None`. No other language is substituted.
  `from_document_checked(&ClamlDocument, &str, report)` builds the same index
  and reports each skipped or replacing class as an `Icd10ClamlIssue`:
  `InvalidCode` or `DuplicateCode`. `Class::kind` tells an expected chapter or
  block from a category with an unusable code, such as the compact `A000`.
- **`linearization` feature** (module `icd11::linearization`, depends on
  [`who-fic-linearization`](who-fic-linearization.md)): adapts
  `LinearizationRow`s from the MMS export into a lookup from `Icd11Code` to
  title, residual status, chapter number, and — since MMS rows carry
  `Grouping1`–`5` — its block-grouping path (`Icd11ClassEntry::groupings()`;
  the entry also carries `class_kind()`). Each of the six entry accessors
  has a runnable rustdoc example using synthetic data.
  `Icd11LinearizationIndex::from_rows(impl Iterator<Item =
  Result<LinearizationRow, LinearizationError>>) -> Result<Self,
  Icd11LinearizationError>`.

Both indexes are read-only, in-memory lookups built once from a
user-supplied export; they are not live queries against WHO's API — for
that, see [`who-fic-icd-api`](who-fic-icd-api.md).

The TSV index also provides `from_rows_checked(rows, report)` and its
module re-exports `IndexIssue`. A valid extension code is reported as
`ExtensionCode`, not `InvalidCode`. See [the shared import policy](architecture.md#data-loading-index-conventions).

### Inspecting compact ICD-10 identifiers

The `inspect_compact` example requires `claml`. It reads one trusted ClaML
document from stdin and reports aggregate counts alongside a caller-supplied
edition label. Count each `kind="category"` class with a dotted subdivision
accepted by `Icd10Code`, and each candidate with a valid three-character
category followed immediately by one or two ASCII alphanumerics. For the
latter, separately count classes with a direct `SuperClass` reference equal
to the raw three-character prefix that resolves to a category in the same
document. Compare raw identifiers exactly and count each class at most once
per figure, regardless of redundant links. Do not infer ancestry, normalize
codes, print classification content or change import behavior.

All three counts are exact `u64` class counts from zero through `u64::MAX`
(RCA-DECL-1). A failed increment stops the report with the count named.
No rounding or fallback applies. Require a nonblank edition and a complete
document before producing output. Suppress input text in diagnostics,
including parser errors that contain tag names. Report the byte offset
for XML errors.

## `serde`

Optional feature. The code types (`Icd10Code`, `Icd11Code`,
`ExtensionCode`) as well as `Cluster` and `ClusterStem` serialize and
deserialize as canonical strings (matching `Display`); `Cluster`
deserializes via `Cluster::from_str`, while `ClusterStem` deserializes a
single `STEM(&EXT)*` group (rejecting empty input and `'/'`, since `'/'`
separates multiple `ClusterStem`s in a `Cluster`), while
`FromStr`/`TryFrom<&str>` remain on `Cluster` only. The chapter enums and
`*ClassEntry` types use plain derives. Only the error types have no serde
impls.

## Tests

All tests are inline `#[cfg(test)]` modules (including the property
tests) — this is the one crate in the workspace with no `tests/`
directory.

- Accept-lists: real published codes from both revisions (small factual
  sample: `A00`, `I63.9`, `U07.1`; `8B20`, `CA40.0`, `1A00`, `XK9J`, …).
- Reject-lists: ICD-10 codes fed to the ICD-11 parser and vice versa;
  codes containing `I`/`O` (ICD-11); wrong separators; empty/overlong input.
- Chapter-boundary tests for both chapter enums.
- Property tests: round trip; arbitrary input never panics.
