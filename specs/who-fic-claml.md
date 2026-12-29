# Spec: `who-fic-claml`

A parser for **ClaML** (Classification Markup Language), the XML format
standardized as ISO 13120 for exchanging healthcare classification
systems. WHO distributes ICD-10 in ClaML; other organizations (e.g.
national ICD-10 modifications) use it too, so this crate models the
general ClaML structure rather than anything ICD-10-specific — the ICD-10
adaptation (mapping `Class` entries to `Icd10Code`) lives in
`who-fic-icd`'s optional `claml` feature (see `specs/who-fic-icd.md`).

Per the workspace's licensing stance ([architecture.md](architecture.md)):
this crate parses XML the *user* supplies (a file they obtained themselves
under WHO's or the relevant maintainer's terms) — it does not fetch,
bundle, or embed classification content.

## Format (verified against the public ClaML DTD and reference examples,
2026-08)

Root element `<ClaML version="...">`, containing (among other
housekeeping elements this crate does not need to model in detail —
`Title`, `Identifier`, `ClassKinds`, `RubricKinds`) a flat list of `Class`
elements — the hierarchy is expressed by reference, not by XML nesting.
The root's local name must be `ClaML`, in any namespace; another root is
`UnexpectedRoot`, so an HTML page saved by mistake does not read as an empty
classification. Input without a root, including empty input, is
`UnexpectedEof`. The `version` attribute is not modeled. A `ClaML` root
that is empty or self-closing yields an empty document. Only XML whitespace, comments and processing instructions may follow the root.
Reject extra roots, non-whitespace text outside the root, and malformed trailers.
An XML declaration (`<?xml ...?>`) may appear only at byte offset `0` before any
other token, and at most one doctype may precede the root. Reject either
declaration within the root, including in skipped or flattened content. Processing instructions
anywhere in the document must have a valid XML 1.0 `PITarget` (`Name` other than
ASCII case-insensitive `xml`, followed by end-of-instruction or XML whitespace).

An optional leading UTF-8 byte order mark precedes the first token.
Check the [XML declaration](https://www.w3.org/TR/xml/#sec-prolog-dtd)
separately from the root's ClaML version. Require `version` first with
the literal value `1.` followed by one or more ASCII digits. Allow
optional `encoding` and then optional `standalone` (`yes` or `no`).
An [encoding name](https://www.w3.org/TR/xml/#charencoding) starts with
an ASCII letter and continues with ASCII letters, digits, periods,
underscores or hyphens. Require quoted values and XML whitespace between
fields. Reject duplicates, unknown fields and references in values as
`ClamlError::Xml`. These fields describe the source. Both entry points
continue to consume UTF-8 and apply XML 1.0 rules without transcoding.

Enforce the [XML 1.0 character range](https://www.w3.org/TR/xml/#charsets)
on literal input throughout the document and on decoded character references,
including normalized attributes. Reject malformed [references](https://www.w3.org/TR/xml/#sec-references)
even in skipped subtrees. In text, preserve unknown named references only
when the name is a valid XML name. Reject a literal `]]>` in
[character data](https://www.w3.org/TR/xml/#syntax). An escaped closing
angle bracket is valid. Reference syntax inside CDATA, comments and
processing instructions is literal text. Report these violations as
`ClamlError::Xml` at the parser's byte position.

Read the full attribute list on every start or empty tag (modeled or skipped).
Element and attribute names must be XML 1.0 names, including in skipped
and flattened content. Attributes must be separated by XML whitespace after a quoted value. No
attribute value may contain a literal `<`. Duplicate attributes and malformed
attribute syntax are XML errors regardless of attribute order, including on
hierarchy references. Every attribute value's entity and character references
are normalized and validated regardless of whether the attribute name is
modeled. Unknown attributes remain unmodeled.

```xml
<Class code="A00" kind="category">
  <SuperClass code="A00-A09"/>
  <SubClass code="A00.0"/>
  <SubClass code="A00.1"/>
  <Rubric kind="preferred">
    <Label xml:lang="en">Example category</Label>
  </Rubric>
  <Rubric kind="inclusion">
    <Label xml:lang="en">Example inclusion term</Label>
  </Rubric>
</Class>
```

- `Class` has a `code` attribute (the classification code; required — a
  `Class` without one is a `MissingAttribute` error) and a `kind`
  attribute (e.g. `chapter`, `block`, `category` — open-ended per the
  file's own `ClassKinds` declaration; treat as a string; optional in
  this parser, defaulting to `""` — same for `Rubric`'s `kind`).
- `SuperClass code="..."` references the parent `Class` by code. A `Class`
  normally has zero (root-level chapters) or one `SuperClass`; the DTD
  permits more than one in principle (multiple-inheritance classifications)
  — the parser collects all `SuperClass` elements present, not just the
  first. Both the self-closing form (`<SuperClass code="..."/>`) and the
  equivalent start/end-tag pair form
  (`<SuperClass code="..."></SuperClass>`) are recognized, for
  `SuperClass` and `SubClass` alike (the pair form was silently dropped
  through 0.1.2; fixed in 0.1.3).
- `SubClass code="..."` elements are a redundant forward-reference list of
  children; useful for hierarchy traversal without a second pass, but
  derivable from `SuperClass` alone. Parse them, but don't treat them as
  more authoritative than `SuperClass`.
- `SuperClass`, `SubClass` and `ModifiedBy` require a `code`. One without it is
  a `MissingAttribute` error, never skipped: a dropped reference would change
  the hierarchy unnoticed.
- `Rubric kind="...">` groups one or more `Label xml:lang="...">text
  </Label>` — `kind="preferred"` is the canonical title; other observed
  kinds include `inclusion`, `exclusion`, `definition`, `coding-hint`, etc.
  This crate should capture *any* `Rubric`/`Label` generically as
  `(kind, lang, text)` tuples rather than hard-coding the known kinds,
  since the set is classification-defined, not fixed by the format.
- Root-level `Modifier` definitions and `ModifierClass` entries have
  required codes and their own rubrics. `ModifierClass@modifier` links to a
  definition. Keep it optional for compatibility with the nested form,
  where a `ModifierClass` contains `Modifier` entries. A class's
  [ModifiedBy](https://repository.data2type.de/ClaML/v_2.0.0/html/ag.attlist.ModifiedBy.html)
  elements reference definitions by required `code`. Preserve references in
  document order, including duplicates, without resolving them or applying
  position, variant or validity restrictions. Support both self-closing
  elements and explicit tag pairs.

## Types

- `ClamlDocument` — top-level parsed document: `title() -> Option<&str>`
  (`None` when no `Title` element is present; an empty or self-closing
  `Title` yields `Some("")`),
  `classes() -> &[Class]`, `modifiers() -> &[Modifier]`, `modifier_classes() -> &[ModifierClass]`; also
  derives `Default` (an empty document). Parsed via `from_str` — the
  `std::str::FromStr` trait impl, so callers `use std::str::FromStr`
  (unlike `who-fic-linearization`, where `from_str` is inherent) — or
  `ClamlDocument::from_reader(impl std::io::Read)`, which reads the whole
  stream into a `String` first (the pull parser streams internally, but
  `from_reader` is not incremental).
- `Class` — `code() -> &str`, `kind() -> &str`, `super_classes() -> &[String]`
  (codes), `sub_classes() -> &[String]` (codes), `rubrics() -> &[Rubric]`,
  `modified_by() -> &[String]` (modifier codes), plus a convenience `preferred_label(lang: &str) -> Option<&str>` that
  finds the first exact language match across all preferred rubrics in document order.
- `Rubric` — `kind() -> &str`, `labels() -> &[Label]`.
- `Label` — `lang() -> &str` (from `xml:lang`, defaulting to `"en"` if
  absent — WHO's exports are English-only in practice), `text() -> &str`.
  ClaML labels can contain simple inline markup in real files (e.g. `<Para>`
  paragraphs, cross-reference elements); this crate extracts the
  text content (trimmed; blocks separated as described below; unknown named entities are passed
  through verbatim as `&name;`; line endings read as `\n`, per XML 1.0
  §2.11) and does not preserve markup structure —
  a deliberate, documented simplification.
  Text on either side of a block element's tag is separated by one space,
  unless white space is already there. The blocks are `Para`, `Fragment`,
  `List`, `ListItem`, `Table`, `Caption`, `THead`, `TBody`, `TFoot`, `Row`
  and `Cell`, by local name. Every other element, such as `Reference` or
  `Term`, is inline and adds nothing.
- `ModifierClass` / `Modifier` — both expose `code()` and `rubrics()`.
  `ModifierClass::modifier() -> Option<&str>` returns the link.
  `ModifierClass::modifiers() -> &[Modifier]` retains nested entries.
- `ClamlError` (`#[non_exhaustive]`, `Debug + Clone`, `std::error::Error +
  Display`; no `PartialEq`, since `quick_xml::Error` has none) — variants
  `Xml { source, position }`, `MissingAttribute { element, attribute,
  position }`, `UnexpectedEof { element, position }`,
  `OutsideRoot { position }`, `UnexpectedRoot { position }` and
  `DepthOverflow { position }`; positions are byte
  offsets from the underlying XML parser, and `Error::source` exposes the
  wrapped `quick_xml::Error`. Note this makes `quick-xml` a
  *semver-public* dependency: bumping its major version is a breaking
  change for this crate.

Skipped elements and flattened labels/titles count nested open elements
as `u32` starting at zero (RCA-DECL-1). Counts are exact and required.
Increment overflow returns `DepthOverflow`. An end tag at zero closes
the outer element. No fallback or rounding applies.

## Untrusted input

The crate sets no size limit. `from_reader` holds the whole input in memory,
and the document takes memory in proportion to it. Its rustdoc shows how to
limit input with `std::io::Read::take`. A document cut inside the root element
is an error, never a shorter document.

## Implementation note

Use a streaming/pull XML parser (e.g. `quick-xml`, a well-established
low-dependency crate) rather than hand-rolling XML parsing — unlike the
small fixed-grammar codes elsewhere in this workspace, general XML is not
a good fit for a hand-written parser. `quick-xml` becomes this crate's
one required dependency (the other core crates have zero required
dependencies — `serde` everywhere is optional; this is the deliberate,
documented exception because the format itself demands a real XML
parser).

## `serde`

Optional feature; derive `Serialize`/`Deserialize` on `ClamlDocument`,
`Class`, `Rubric`, `Label`, `ModifierClass`, `Modifier`. Missing new link fields in earlier serialized documents decode as empty lists or `None`.

## Tests

Use a small hand-written ClaML fixture (a few `Class` elements reflecting
the shape above, using ICD-10 codes already used as examples elsewhere in
this workspace, e.g. `A00`) — do not vendor WHO's actual ICD-10 ClaML
export. Cover: a class with a preferred rubric and an inclusion rubric,
a class with multiple `SubClass` entries, a class with more than one
`SuperClass`, `SuperClass`/`SubClass` in start/end-tag pair form, a
`ModifierClass`/`Modifier` pair, malformed XML (unclosed tag), a `Class`
missing its `code` attribute, a root other than `ClaML`, input without a root,
block and inline elements in labels, and the text and source of every error.
All tests are inline unit tests in
`src/lib.rs` and `src/parse.rs` (no `tests/` directory; this crate has no property tests).
