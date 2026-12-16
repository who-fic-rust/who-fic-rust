# Spec: `who-fic-icf`

International Classification of Functioning, Disability and Health (ICF):
the WHO framework for describing health and health-related states in terms
of functioning and disability, complementing ICD's disease view.

Reference: https://www.who.int/standards/classifications/international-classification-of-functioning-disability-and-health

All types follow the workspace code-type conventions
([architecture.md](architecture.md)). ICF's canonical form uses a
**lowercase** component letter (`b280`, not `B280`).

## Structure of the classification

ICF codes have three parts: a component letter, a numeric hierarchy, and
optional qualifiers.

### `Component`

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Component {
    BodyFunctions,          // 'b'
    BodyStructures,         // 's'
    ActivitiesAndParticipation, // 'd'
    EnvironmentalFactors,   // 'e'
}
```

With `letter(&self) -> char` and parsing from `b`/`s`/`d`/`e`
(case-insensitive input, lowercase canonical). Not `#[non_exhaustive]`:
the four components are fixed by the ICF's design. (Personal factors are
part of the ICF model but are *not classified* — no codes — so no variant.)

### Hierarchy: `IcfCode`

```
code    = component digits
component = "b" / "s" / "d" / "e"
digits  = 1 digit            ; chapter        (level 1), e.g. b2
        / 3 digits           ; second level,           e.g. b280
        / 4 digits           ; third level,            e.g. b2801
        / 5 digits           ; fourth level,           e.g. b28010
```

Two digits is invalid (there is no 2-digit level). API:

- `component(&self) -> Component`
- `level(&self) -> Level` where `Level` is
  `Chapter | SecondLevel | ThirdLevel | FourthLevel`
- `parent(&self) -> Option<IcfCode>` — truncate one level
  (`b28010` → `b2801` → `b280` → `b2`; chapter has no parent)
- `ancestors(&self) -> impl Iterator<Item = IcfCode>` — strict ancestors
  from immediate `parent()` up to `chapter()` (empty for `Level::Chapter`)
- `chapter(&self) -> IcfCode` — truncate to level 1
- `is_ancestor_of` / `is_descendant_of`

### Qualifiers

Qualifiers attach after the numeric part and carry the actual assessment.
The **generic scale** for a single qualifier digit:

| Digit | Meaning |
|---|---|
| 0 | NO problem (none, absent, negligible) |
| 1 | MILD problem |
| 2 | MODERATE problem |
| 3 | SEVERE problem |
| 4 | COMPLETE problem |
| 8 | not specified |
| 9 | not applicable |

(5–7 are invalid.) Modeled as the `Qualifier` enum, with
`as_digit() -> u8` and the usual char/str conversions
(`TryFrom<char>`/`FromStr`/`TryFrom<&str>`/`Display`); `Component`
likewise converts via `letter() -> char`, `TryFrom<char>`, and
`FromStr`.

Qualifier structure differs per component — this is the crux of ICF and the
type system should enforce it:

- **Body functions (`b`)** — one qualifier: extent of impairment.
  `b280.2`
- **Body structures (`s`)** — up to three positional qualifiers: extent of
  impairment, nature of change, location. `s730.357` is valid.
  Only extent uses the generic scale. Nature and location each accept
  all ten ASCII digits. [WHO ICF coding guidelines, §4.2, table 1](https://psychiatr.ru/download/1313?view=name%3DCF_18.pdf#page=232)
  · [WHO practical manual, p. 37](https://cdn.who.int/media/docs/default-source/classification/icf/drafticfpracticalmanual2.pdf#page=37)
- **Activities and participation (`d`)** — first qualifier = performance,
  second = capacity (without assistance); up to four positions are defined
  in the ICF but the first two are the ones in standard use; support 1–4,
  document positions 3–4 as optional-use. `d450.12`
- **Environmental factors (`e`)** — one qualifier that is either a
  **barrier** (separator `.`) or a **facilitator** (separator `+`):
  `e150.2` (moderate barrier) vs `e150+2` (moderate facilitator).

Implemented as `QualifiedIcfCode { code: IcfCode, payload: QualifierPayload,
repr: String }` (all fields private): `QualifierPayload` is a public enum
with one variant per component (`BodyFunctions(Qualifier)`,
`BodyStructures(BodyStructureQualifiers)`,
`ActivitiesAndParticipation(ActivitiesQualifiers)`,
`EnvironmentalFactors(EnvironmentalQualifier)`), and `EnvironmentalQualifier`
is itself `Barrier(Qualifier) | Facilitator(Qualifier)` so the `.`/`+`
distinction is first-class. The only constructors are `FromStr`/
`TryFrom<&str>`, which validate qualifier count and separator against the
code's component before building the value — a `d` code with `+`, or a `b`
code with two digits, is a parse error, never a constructible value.
`BodyStructureQualifiers::extent() -> Qualifier` is unchanged.
`nature() -> Option<StructureNature>` and `location() -> Option<StructureLocation>`
replace the old `Option<Qualifier>` accessors. Missing positions yield
`None`. Both enums implement `TryFrom<char>`, `FromStr`, `TryFrom<&str>`, `Display`
and `as_digit() -> u8` and order by digit. The variants in digit order (0 through 9) are

- `StructureNature` — NoChange, TotalAbsence, PartialAbsence, AdditionalPart,
  AberrantDimensions, Discontinuity, DeviatingPosition, QualitativeChange,
  NotSpecified, NotApplicable.
- `StructureLocation` — MultipleRegions, Right, Left, BothSides, Front,
  Back, Proximal, Distal, NotSpecified, NotApplicable.

Invalid digits report `InvalidCharacter` at the original character position.
`ActivitiesQualifiers` retains generic qualifiers for
`performance`/`capacity`/`position_3`/`position_4`. `repr` is a
precomputed canonical string so `as_str()`/`Display` are O(1); equality,
hashing, and ordering are defined over `(code, payload)` only, deliberately
excluding the redundant `repr` cache. Read access goes through
`QualifiedIcfCode::code()/component()/qualifiers()`, the
`QualifierPayload::as_*` per-component accessors, and
`EnvironmentalQualifier::qualifier()/is_barrier()/is_facilitator()/separator()`.

A bare `IcfCode` (no qualifiers) remains valid on its own — WHO recommends
codes be used with qualifiers, but the unqualified form is what appears in
the tabulation itself.

## Errors

`IcfParseError` per the shared error shape; `who-fic` converts to
`FicError`.

## Data loading (optional)

**`linearization` feature** (module `linearization`, depends on
[`who-fic-linearization`](who-fic-linearization.md)): adapts
`LinearizationRow`s from WHO's ICF "Simplified Linearization Output" export
into a lookup from `IcfCode` to title and raw `class_kind`. The user
supplies the exported file; this crate never bundles WHO content. Follows
the shared "Data-loading index conventions" in
[architecture.md](architecture.md) (`BTreeMap`-backed, `IcfClassEntry`
carries its own `.code()`, `.iter()`/`IntoIterator` yield entries in
ascending code order).
`IcfLinearizationIndex::from_rows(impl Iterator<Item =
Result<LinearizationRow, LinearizationError>>) -> Result<Self,
IcfLinearizationError>` — takes exactly what a `LinearizationReader`
yields, so a reader can be passed straight in; a reader-level `Err` (the
file itself is malformed) propagates immediately, while a row whose `Code`
column doesn't parse as an `IcfCode` is skipped rather than treated as
fatal (chapter/block rows have no code and are skipped from the
code-keyed index the same way). The propagated error is
`IcfLinearizationError`, whose single variant `Reader` wraps
`LinearizationError` via `From` (note: `who-fic-ichi`'s equivalent
variant is named `Read` — a naming divergence between the two, neither
name being load-bearing). `IcfClassEntry` carries
`code()`/`title()`/`class_kind()`.

The TSV index also provides `from_rows_checked(rows, report)` and its
module re-exports `IndexIssue`. See [the shared import policy](architecture.md#data-loading-index-conventions).

## `serde`

Optional feature. Canonical-string serialization for `IcfCode` and
`QualifiedIcfCode`; `Component`, `Level`, `Qualifier`, `StructureNature`,
`StructureLocation`, `EnvironmentalQualifier`, `QualifierPayload`,
`BodyStructureQualifiers`, `ActivitiesQualifiers`, and `IcfClassEntry`
serialize as data enums/structs (so `Component::BodyFunctions` serializes as
`"BodyFunctions"`, not `"b"`, and `Qualifier` by variant name, not digit).
`BodyStructureQualifiers` and `ActivitiesQualifiers` enforce their
front-filling invariant on deserialization (rejecting `location` without
`nature`, `position_3` without `capacity`, and `position_4` without
`position_3`). Only `IcfParseError` and `IcfLinearizationError` have no
serde impls.

## Tests

- Accept-list (split across the `code` and `qualified` test modules):
  bare codes `b2`, `b280`, `b2801`, `b28010`, `s730`, `d450`, `e150`;
  qualified forms `s730.312`, `d450.12`, `e150+2`, `e150.2`.
- Reject-list: `b28` (2 digits), `x280` (bad component), `b280.5` (invalid
  qualifier digit), `b280+2` (facilitator on non-`e`), `s730.3124` +
  overlong qualifier strings, empty input.
- Hierarchy: `parent`/`chapter`/ancestor tests across all levels.
- Property tests: round trip; arbitrary input never panics; `parent` is
  monotone in level.
