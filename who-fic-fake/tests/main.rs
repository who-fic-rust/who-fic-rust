//! Tests of the public errors and the random seed.

use std::error::Error;
use who_fic_fake::{FakeError, Kind, UnknownKindError, random_seed};

#[test]
fn errors_describe_themselves() {
    for (error, text) in [
        (
            FakeError::CountOutOfRange { count: 10_001 },
            "count 10001 is above the maximum of 10000",
        ),
        (
            FakeError::Exhausted { kind: Kind::Icf },
            "icf: no new code found",
        ),
        (
            FakeError::Generation { kind: Kind::Ichi },
            "ichi: could not compose a code",
        ),
    ] {
        assert_eq!(error.to_string(), text);
        assert!(error.source().is_none());
    }
    assert_eq!(
        UnknownKindError.to_string(),
        "unknown kind; expected icd10, icd11, icf or ichi"
    );
    assert!(UnknownKindError.source().is_none());
}

#[test]
fn random_seeds_vary() {
    // Eight equal 64-bit seeds happen by chance once in 2^448 runs.
    let first = random_seed();
    assert!((0..7_u32).any(|_| random_seed() != first));
}
