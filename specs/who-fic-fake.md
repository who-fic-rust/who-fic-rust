# Spec: `who-fic-fake`

Fake data for tests, demos and load generation: syntactically valid
classification codes paired with invented titles.

Versions independently, starting at 0.1.0.

## Licensing constraint

The crate holds no WHO content. Codes are composed from the grammar in each
code crate's spec. Titles are composed from the crate's own word lists and
begin with `Fake`. A generated code may happen to equal a code WHO has
assigned; its title says nothing about that code.

## Dependencies

`who-fic-icd`, `who-fic-icf`, `who-fic-ichi` (so every code is built by the
real parser) and `rand` (RCA-EXC-3 and RCA-ENF-6 require a vetted random
generator). Optional `serde`.

## Types

- `Kind`: `Icd10 | Icd11 | Icf | Ichi`, `#[non_exhaustive]`, ordered in that
  order. `Kind::ALL: [Kind; 4]`, `as_str()` (`"icd10"`, `"icd11"`, `"icf"`,
  `"ichi"`), `Display`, `FromStr` (case-sensitive; `UnknownKindError`).
- `Record`: `kind()`, `code() -> &str` (canonical form), `title() -> &str`.
  Built only by `Fake`.
- `Fake`: the generator, created by `Fake::from_seed(u64)`.
  - `icd10() -> Result<Icd10Code, FakeError>`: the category lies in a
    chapter; about half carry a one-digit subdivision.
  - `icd11() -> Result<Icd11Code, FakeError>`: a stem code with an assigned
    chapter other than `X`; about half carry a one-character subdivision.
  - `icf() -> Result<IcfCode, FakeError>`: any component and level, chapter
    digit 1 to 8, no qualifiers.
  - `ichi() -> Result<IchiCode, FakeError>`: letters on all three axes.
  - `title(Kind) -> Result<String, FakeError>`
  - `record(Kind) -> Result<Record, FakeError>`
  - `records(Kind, count) -> Result<Vec<Record>, FakeError>`: `count` records
    with distinct codes, in generation order.
- `MAX_COUNT: u32 = 10_000`.
- `random_seed() -> u64`: a seed from the operating system's randomness.
- `FakeError`, `#[non_exhaustive]`:
  - `CountOutOfRange { count: u32 }`: more than `MAX_COUNT` (RCA-IN-2; a
    count of 0 is valid and yields an empty vector).
  - `Exhausted { kind: Kind }`: no new code after a bounded number of
    attempts.
  - `Generation { kind: Kind }`: a composed code failed its own parser. This
    is a defect in this crate.

## Reproducibility

The same seed and the same calls give the same output for one version of this
crate and `rand`. Output may change between versions.

## `serde`

Optional feature; `Serialize` on `Kind` (its `as_str` value) and `Record`
(`kind`, `code`, `title`). There is no `Deserialize`: a `Record` comes only
from the generator.

## Tests

Every generated code round-trips through its parser; equal seeds give equal
output; batches have distinct codes; `MAX_COUNT` succeeds for every kind and
`MAX_COUNT + 1` is rejected; titles start with `Fake `.
