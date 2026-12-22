use std::fmt;

use crate::{Kind, MAX_COUNT};

/// Why fake data could not be generated.
///
/// ```
/// use who_fic_fake::FakeError;
///
/// let error = FakeError::CountOutOfRange { count: 10_001 };
/// assert_eq!(error.to_string(), "count 10001 is above the maximum of 10000");
/// ```
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FakeError {
    /// More records were asked for than [`MAX_COUNT`].
    CountOutOfRange {
        /// The count asked for.
        count: u32,
    },
    /// No new code was found in a bounded number of attempts.
    Exhausted {
        /// The kind being generated.
        kind: Kind,
    },
    /// A composed code failed its own parser: a defect in this crate.
    Generation {
        /// The kind being generated.
        kind: Kind,
    },
}

impl fmt::Display for FakeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FakeError::CountOutOfRange { count } => {
                write!(f, "count {count} is above the maximum of {MAX_COUNT}")
            }
            FakeError::Exhausted { kind } => write!(f, "{kind}: no new code found"),
            FakeError::Generation { kind } => write!(f, "{kind}: could not compose a code"),
        }
    }
}

impl std::error::Error for FakeError {}

/// A string that names no [`Kind`].
///
/// ```
/// use who_fic_fake::{Kind, UnknownKindError};
///
/// assert_eq!("icd9".parse::<Kind>(), Err(UnknownKindError));
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct UnknownKindError;

impl fmt::Display for UnknownKindError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("unknown kind; expected icd10, icd11, icf or ichi")
    }
}

impl std::error::Error for UnknownKindError {}
