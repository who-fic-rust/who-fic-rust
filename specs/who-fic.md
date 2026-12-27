# Spec: `who-fic` (umbrella crate)

The entry-point crate: a thin wrapper with no logic of its own. It
re-exports the shared types from
[`who-fic-core`](who-fic-core.md) and every other crate behind a feature.

## Features

| Feature | Default | Effect |
|---|---|---|
| `icd` | yes | `who_fic::icd` (`who-fic-icd`); enables `who-fic-core/icd` |
| `icf` | yes | `who_fic::icf` (`who-fic-icf`); enables `who-fic-core/icf` |
| `ichi` | yes | `who_fic::ichi` (`who-fic-ichi`); enables `who-fic-core/ichi` |
| `serde` | no | forwards to the `serde` feature of each enabled classification, parser and fake crate |
| `claml` | no | `who_fic::claml` (`who-fic-claml`), and ICD-10 data loading when `icd` is on |
| `linearization` | no | `who_fic::linearization` (`who-fic-linearization`), and data loading in each enabled classification |
| `icd-api` | no | `who_fic::icd_api` (`who-fic-icd-api`); adds networking and TLS, and pulls in `who-fic-icd` |
| `fake` | no | `who_fic::fake` (`who-fic-fake`) |
| `cli` | no | `who_fic::cli` (`who-fic-cli`'s library; the command is installed from `who-fic-cli`) |
| `full` | no | all of the above |

The crate must compile with `--no-default-features` (it is then just the
`who-fic-core` types). `Cargo.toml` is authoritative for the exact
forwarding lists.

`serde` + data loading compose: the classification crates' own `serde`
features weakly forward to the parser crates, so `["serde",
"linearization"]` (or `"claml"`) makes the parser crates' types
serializable too. This was a real gap through 0.3.1, fixed in 0.3.2.
The umbrella also enables parser serde directly. To test forwarding,
`bin/test-serde-forwarding` compiles the four adapter tests in separate
Cargo invocations, each with only its classification crate selected and
only `serde` and the adapter feature enabled. Each test requires both
serialization and deserialization of its parser type.
`Classification` and `FicError` have no serde impls under any feature.

## Re-export surface

```rust
#[cfg(feature = "icd")]
pub use who_fic_icd as icd;
#[cfg(feature = "icf")]
pub use who_fic_icf as icf;
#[cfg(feature = "ichi")]
pub use who_fic_ichi as ichi;
// likewise claml, linearization, icd_api, fake, cli
pub use who_fic_core::{Classification, FicError, ParseClassificationError};
```

Whole-crate re-exports (not item-by-item): the subcrates own their public
API; `who-fic` does not curate or rename it.

## Documentation

Crate-level rustdoc shows one parse-and-inspect example (ICD-11, gated
`cfg(feature = "icd")` so docs build under any feature set). The
per-classification crates carry their own worked examples; repeating one
per classification here was planned but not done — the READMEs and
`TUTORIAL.md` cover that ground instead.

## Tests

- `tests/main/reexports.rs`: each feature's module resolves.
- `tests/main/serde.rs`, `serde_forwarding.rs`: serde round trips through
  the re-export paths.
- CI checks the feature power set, with `icd-api`, `fake` and `cli` grouped
  to keep it small, and then each feature on its own.
