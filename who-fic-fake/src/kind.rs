use std::fmt;
use std::str::FromStr;

use crate::UnknownKindError;

/// Which classification to generate.
///
/// ```
/// use who_fic_fake::Kind;
///
/// assert_eq!("icd11".parse(), Ok(Kind::Icd11));
/// assert_eq!(Kind::Icd11.to_string(), "icd11");
/// ```
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
#[cfg_attr(feature = "serde", serde(rename_all = "lowercase"))]
pub enum Kind {
    /// ICD-10
    Icd10,
    /// ICD-11
    Icd11,
    /// ICF
    Icf,
    /// ICHI
    Ichi,
}

impl Kind {
    /// Every kind, in order.
    pub const ALL: [Kind; 4] = [Kind::Icd10, Kind::Icd11, Kind::Icf, Kind::Ichi];

    /// The lowercase name.
    ///
    /// ```
    /// assert_eq!(who_fic_fake::Kind::Ichi.as_str(), "ichi");
    /// ```
    #[must_use]
    pub fn as_str(&self) -> &'static str {
        match self {
            Kind::Icd10 => "icd10",
            Kind::Icd11 => "icd11",
            Kind::Icf => "icf",
            Kind::Ichi => "ichi",
        }
    }
}

impl fmt::Display for Kind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

impl FromStr for Kind {
    type Err = UnknownKindError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Kind::ALL
            .into_iter()
            .find(|kind| kind.as_str() == s)
            .ok_or(UnknownKindError)
    }
}
