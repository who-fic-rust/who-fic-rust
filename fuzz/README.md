# WHO-FIC parser fuzzing

This unpublished workspace requires nightly Rust and `cargo-fuzz`. A
prebuilt `cargo-fuzz` can default to musl on a GNU Linux host. Select
nightly's host explicitly. Run these commands from the repository root
for a bounded smoke test.

```sh
host="$(rustc +nightly --print host-tuple)"
cargo +nightly fuzz build --target "$host"
for target in icd10 icd11 icf ichi claml linearization; do
    cargo +nightly fuzz run --target "$host" "$target" -- -runs=10000 -max_len=4096 || exit 1
done
```

To check the weekly workflow without installing nightly, run
`bin/test-scheduled-fuzz`. It uses Ruby, Bash and offline Cargo metadata
to check the matrix and the arguments for every parser.

The four code targets verify `FromStr`, `TryFrom<&str>`, `AsRef<str>`,
canonical `Display` round-trips, case-folding, and structural invariants
(`chapter`, singleton `Cluster`/`Icd11Code` consistency, `IcfCode`
parent/ancestor consistency, and `IchiCode::from_parts`). The ICD-11 target
includes extensions and clusters. The ICF target includes qualified codes. The two export targets try both the
original bytes and inputs wrapped in a synthetic document or prefixed
with a known header, and also exercise the typed classification `*Index`
adapters (`Icd10ClamlIndex`, `Icd11LinearizationIndex`,
`IcfLinearizationIndex`, `IchiLinearizationIndex`). For text without a
literal `<`, the ClaML target compares acceptance in a label and a
skipped element. Overflow checks are enabled in release builds.

For longer runs, omit `-runs`. To exercise a specific successful path,
place a small invented input in `fuzz/corpus/<target>/`. For example,
`s730.357` exercises three ICF body-structure qualifiers. Use only
synthetic data. Keep generated artifacts and corpora out of git and
turn failures into minimal tests in the relevant crate.

The seven workspace licenses apply. See [LICENSE.md](../LICENSE.md).
