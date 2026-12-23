# WHO FIC Rust

World Health Organization (WHO) Family of International Classifications (FIC) Rust programming.

Main crate:

- `who-fic`: any common code, and crate feature options for including subcrates

Subcrates:

- `who-fic-icd`: International Classification of Diseases (ICD)
- `who-fic-icf`: International Classification of Functioning, Disability and Health (ICF)
- `who-fic-ichi`: International Classification of Health Interventions (ICHI)
- `who-fic-linearization`, `who-fic-claml`: parsers for WHO export formats the user supplies
- `who-fic-icd-api`: async client for hosted or local WHO ICD-API deployments

Per-crate behavior is specified in [`specs/`](../specs/index.md); this directory holds repository-wide policy.

## Contents

| Section | Covers |
| ------- | ------ |
| [Licenses](licenses/index.md) | The seven licenses offered, and how license files, manifests and docs keep that statement consistent |
| [Post-quantum cryptography](post-quantum-cryptography/index.md) | Which post-quantum rules and standards apply, and what to use per language; applied here in `specs/architecture.md` "Cryptography" (`who-fic-icd-api` TLS via rustls + `aws-lc-rs`, `ring` banned) |
| [Lessons: FerroTERM](lessons/ferrohealth/index.md) | What a FHIR terminology server's ICD adapters suggest for this workspace; follow-ups in `tasks.md` |
| [§1 Rust checked arithmetic](rust-checked-arithmetic/index.md) | Production arithmetic never panics, wraps, truncates or invents a number: checked operations, recovery at the source with a declared `unwrap_or` fallback, typed errors, lossless conversions, aggregation, floats, time, lengths, the lints and `clippy.toml` bans that enforce it, and the tests that prove it |
| [Audit follow-ups](audit-follow-ups/index.md) | Requirements AUD-1 to AUD-19 from the 2026-12-22 audit, with the test that proves each; AUD-6 and AUD-7 are still planned |
| [Test and local CI optimizations](tests/optimizations/index.md) | Local CI modes (`--smoke`, `--changed`, `--fast`, `--full`), change-scoped reverse-dependent closures, nextest `smoke` profile, 4-mirror pre-push deduplication, measured timings, and deferred CI matrix |
