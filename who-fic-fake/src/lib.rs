//! Fake data for the WHO Family of International Classifications (FIC):
//! syntactically valid codes paired with invented titles.
//!
//! No WHO content is included. A generated code may happen to equal one WHO
//! has assigned; its invented title says nothing about that code. See
//! `specs/who-fic-fake.md` in the repository.
//!
//! ```
//! use who_fic_fake::{Fake, Kind};
//!
//! let records = Fake::from_seed(42).records(Kind::Icd11, 3).unwrap();
//! assert_eq!(records.len(), 3);
//! assert!(records[0].title().starts_with("Fake "));
//! ```

#![cfg_attr(docsrs, feature(doc_cfg))]
#![warn(missing_docs)]

mod error;
mod kind;

pub use error::{FakeError, UnknownKindError};
pub use kind::Kind;

use std::collections::BTreeSet;
use std::str::FromStr;

use rand::rngs::ChaCha8Rng;
use rand::seq::IndexedRandom;
use rand::{RngExt, SeedableRng};
use who_fic_icd::icd10::Icd10Code;
use who_fic_icd::icd11::{Icd11Chapter, Icd11Code};
use who_fic_icf::IcfCode;
use who_fic_ichi::IchiCode;

/// The largest batch [`Fake::records`] accepts.
pub const MAX_COUNT: u32 = 10_000;

/// Draws allowed per wanted code before giving up. Every code space is far
/// larger than [`MAX_COUNT`], so reaching this means something is wrong.
const ATTEMPTS: u32 = 100;

const DIGITS: &[char] = &['0', '1', '2', '3', '4', '5', '6', '7', '8', '9'];
const ICF_CHAPTERS: &[char] = &['1', '2', '3', '4', '5', '6', '7', '8'];
const ICF_COMPONENTS: &[char] = &['b', 's', 'd', 'e'];
/// Digits that follow the ICF chapter digit at levels 1 to 4.
const ICF_EXTRA_DIGITS: &[u8] = &[0, 2, 3, 4];
const LETTERS: &[char] = &[
    'A', 'B', 'C', 'D', 'E', 'F', 'G', 'H', 'I', 'J', 'K', 'L', 'M', 'N', 'O', 'P', 'Q', 'R', 'S',
    'T', 'U', 'V', 'W', 'X', 'Y', 'Z',
];
/// ICD-11 letters: `I` and `O` never appear.
const ICD11_LETTERS: &[char] = &[
    'A', 'B', 'C', 'D', 'E', 'F', 'G', 'H', 'J', 'K', 'L', 'M', 'N', 'P', 'Q', 'R', 'S', 'T', 'U',
    'V', 'W', 'X', 'Y', 'Z',
];
const ICD11_BASE34: &[char] = &[
    '0', '1', '2', '3', '4', '5', '6', '7', '8', '9', 'A', 'B', 'C', 'D', 'E', 'F', 'G', 'H', 'J',
    'K', 'L', 'M', 'N', 'P', 'Q', 'R', 'S', 'T', 'U', 'V', 'W', 'X', 'Y', 'Z',
];

const ADJECTIVES: &[&str] = &[
    "amber", "brisk", "cobalt", "dappled", "eager", "fuzzy", "gentle", "hollow", "ivory", "jolly",
    "lumpy", "mellow", "nimble", "plaid", "quiet", "rusty",
];
const OBJECTS: &[&str] = &[
    "acorn", "bobbin", "compass", "doorknob", "easel", "funnel", "gadget", "kettle", "lantern",
    "marble", "noodle", "otter", "pebble", "saucer", "thimble", "widget",
];

/// A seed from the operating system's randomness.
///
/// ```
/// let seed = who_fic_fake::random_seed();
/// let _fake = who_fic_fake::Fake::from_seed(seed);
/// ```
#[must_use]
pub fn random_seed() -> u64 {
    rand::random()
}

/// One fake entry: a code and an invented title.
///
/// ```
/// use who_fic_fake::{Fake, Kind};
///
/// let record = Fake::from_seed(1).record(Kind::Ichi).unwrap();
/// assert_eq!(record.kind(), Kind::Ichi);
/// assert_eq!(record.code().len(), 9);
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize))]
pub struct Record {
    kind: Kind,
    code: String,
    title: String,
}

impl Record {
    /// Which classification the code belongs to.
    ///
    /// ```
    /// # use who_fic_fake::{Fake, Kind};
    /// let record = Fake::from_seed(1).record(Kind::Icf).unwrap();
    /// assert_eq!(record.kind(), Kind::Icf);
    /// ```
    #[must_use]
    pub fn kind(&self) -> Kind {
        self.kind
    }

    /// The code in canonical form.
    ///
    /// ```
    /// # use who_fic_fake::{Fake, Kind};
    /// let record = Fake::from_seed(1).record(Kind::Icd10).unwrap();
    /// assert!(record.code().len() >= 3);
    /// ```
    #[must_use]
    pub fn code(&self) -> &str {
        &self.code
    }

    /// The invented title.
    ///
    /// ```
    /// # use who_fic_fake::{Fake, Kind};
    /// let record = Fake::from_seed(1).record(Kind::Icd10).unwrap();
    /// assert!(record.title().starts_with("Fake condition "));
    /// ```
    #[must_use]
    pub fn title(&self) -> &str {
        &self.title
    }
}

/// A seeded generator of fake codes, titles and records.
///
/// Equal seeds and equal calls give equal output within one version.
///
/// ```
/// use who_fic_fake::Fake;
///
/// let a = Fake::from_seed(7).icd10().unwrap();
/// let b = Fake::from_seed(7).icd10().unwrap();
/// assert_eq!(a, b);
/// ```
#[derive(Debug)]
pub struct Fake {
    rng: ChaCha8Rng,
}

impl Fake {
    /// Creates a generator from a seed.
    ///
    /// ```
    /// let fake = who_fic_fake::Fake::from_seed(0);
    /// ```
    #[must_use]
    pub fn from_seed(seed: u64) -> Self {
        Self {
            rng: ChaCha8Rng::seed_from_u64(seed),
        }
    }

    fn pick<T: Copy>(&mut self, items: &[T], kind: Kind) -> Result<T, FakeError> {
        items
            .choose(&mut self.rng)
            .copied()
            .ok_or(FakeError::Generation { kind })
    }

    /// An ICD-10 code whose category lies in a chapter.
    ///
    /// ```
    /// let code = who_fic_fake::Fake::from_seed(3).icd10().unwrap();
    /// assert!(code.chapter().is_some());
    /// ```
    pub fn icd10(&mut self) -> Result<Icd10Code, FakeError> {
        let kind = Kind::Icd10;
        // Some category ranges are unassigned, so draw again for those.
        for _ in 0..ATTEMPTS {
            let mut text = String::new();
            text.push(self.pick(LETTERS, kind)?);
            text.push(self.pick(DIGITS, kind)?);
            text.push(self.pick(DIGITS, kind)?);
            if self.rng.random::<bool>() {
                text.push('.');
                text.push(self.pick(DIGITS, kind)?);
            }
            let code = Icd10Code::from_str(&text).map_err(|_| FakeError::Generation { kind })?;
            if code.chapter().is_some() {
                return Ok(code);
            }
        }
        Err(FakeError::Exhausted { kind })
    }

    /// An ICD-11 stem code in an assigned chapter.
    ///
    /// ```
    /// let code = who_fic_fake::Fake::from_seed(3).icd11().unwrap();
    /// assert!(code.chapter().is_some());
    /// ```
    pub fn icd11(&mut self) -> Result<Icd11Code, FakeError> {
        let kind = Kind::Icd11;
        let chapters: Vec<char> = ICD11_BASE34
            .iter()
            .copied()
            .filter(|&c| c != 'X' && Icd11Chapter::from_leading_char(c).is_some())
            .collect();
        let mut text = String::new();
        text.push(self.pick(&chapters, kind)?);
        text.push(self.pick(ICD11_LETTERS, kind)?);
        text.push(self.pick(DIGITS, kind)?);
        text.push(self.pick(ICD11_BASE34, kind)?);
        if self.rng.random::<bool>() {
            text.push('.');
            text.push(self.pick(ICD11_BASE34, kind)?);
        }
        Icd11Code::from_str(&text).map_err(|_| FakeError::Generation { kind })
    }

    /// An ICF code at any component and level, without qualifiers.
    ///
    /// ```
    /// let code = who_fic_fake::Fake::from_seed(3).icf().unwrap();
    /// assert!(code.as_str().len() >= 2);
    /// ```
    pub fn icf(&mut self) -> Result<IcfCode, FakeError> {
        let kind = Kind::Icf;
        let mut text = String::new();
        text.push(self.pick(ICF_COMPONENTS, kind)?);
        text.push(self.pick(ICF_CHAPTERS, kind)?);
        for _ in 0..self.pick(ICF_EXTRA_DIGITS, kind)? {
            text.push(self.pick(DIGITS, kind)?);
        }
        IcfCode::from_str(&text).map_err(|_| FakeError::Generation { kind })
    }

    /// An ICHI code with letters on all three axes.
    ///
    /// ```
    /// let code = who_fic_fake::Fake::from_seed(3).ichi().unwrap();
    /// assert_eq!(code.as_str().len(), 9);
    /// ```
    pub fn ichi(&mut self) -> Result<IchiCode, FakeError> {
        let kind = Kind::Ichi;
        let mut text = String::new();
        for (axis, length) in [3_u8, 2, 2].into_iter().enumerate() {
            if axis > 0 {
                text.push('.');
            }
            for _ in 0..length {
                text.push(self.pick(LETTERS, kind)?);
            }
        }
        IchiCode::from_str(&text).map_err(|_| FakeError::Generation { kind })
    }

    /// An invented title, such as `Fake condition amber kettle`.
    ///
    /// ```
    /// # use who_fic_fake::{Fake, Kind};
    /// let title = Fake::from_seed(3).title(Kind::Ichi).unwrap();
    /// assert!(title.starts_with("Fake intervention "));
    /// ```
    pub fn title(&mut self, kind: Kind) -> Result<String, FakeError> {
        let noun = match kind {
            Kind::Icd10 | Kind::Icd11 => "condition",
            Kind::Icf => "functioning item",
            Kind::Ichi => "intervention",
        };
        let adjective = self.pick(ADJECTIVES, kind)?;
        let object = self.pick(OBJECTS, kind)?;
        Ok(format!("Fake {noun} {adjective} {object}"))
    }

    /// One record of the given kind.
    ///
    /// ```
    /// # use who_fic_fake::{Fake, Kind};
    /// let record = Fake::from_seed(3).record(Kind::Icd11).unwrap();
    /// assert_eq!(record.kind(), Kind::Icd11);
    /// ```
    pub fn record(&mut self, kind: Kind) -> Result<Record, FakeError> {
        let code = match kind {
            Kind::Icd10 => self.icd10()?.to_string(),
            Kind::Icd11 => self.icd11()?.to_string(),
            Kind::Icf => self.icf()?.to_string(),
            Kind::Ichi => self.ichi()?.to_string(),
        };
        let title = self.title(kind)?;
        Ok(Record { kind, code, title })
    }

    /// `count` records with distinct codes, at most [`MAX_COUNT`].
    ///
    /// ```
    /// # use who_fic_fake::{Fake, FakeError, Kind, MAX_COUNT};
    /// let mut fake = Fake::from_seed(3);
    /// assert_eq!(fake.records(Kind::Icf, 5).unwrap().len(), 5);
    /// let count = MAX_COUNT + 1;
    /// assert_eq!(
    ///     fake.records(Kind::Icf, count),
    ///     Err(FakeError::CountOutOfRange { count })
    /// );
    /// ```
    pub fn records(&mut self, kind: Kind, count: u32) -> Result<Vec<Record>, FakeError> {
        if count > MAX_COUNT {
            return Err(FakeError::CountOutOfRange { count });
        }
        let mut seen = BTreeSet::new();
        let mut records = Vec::new();
        for _ in 0..count {
            let mut fresh = None;
            for _ in 0..ATTEMPTS {
                let record = self.record(kind)?;
                if seen.insert(record.code.clone()) {
                    fresh = Some(record);
                    break;
                }
            }
            records.push(fresh.ok_or(FakeError::Exhausted { kind })?);
        }
        Ok(records)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn largest_batches_are_distinct_and_valid() {
        for kind in Kind::ALL {
            let records = Fake::from_seed(11).records(kind, MAX_COUNT).unwrap();
            let codes: BTreeSet<&str> = records.iter().map(Record::code).collect();
            assert_eq!(codes.len(), records.len(), "{kind}");
            assert_eq!(u32::try_from(records.len()).unwrap(), MAX_COUNT);
            for record in &records {
                let code = record.code();
                let canonical = match kind {
                    Kind::Icd10 => Icd10Code::from_str(code).unwrap().to_string(),
                    Kind::Icd11 => Icd11Code::from_str(code).unwrap().to_string(),
                    Kind::Icf => IcfCode::from_str(code).unwrap().to_string(),
                    Kind::Ichi => IchiCode::from_str(code).unwrap().to_string(),
                };
                assert_eq!(canonical, code);
                assert!(record.title().starts_with("Fake "));
            }
        }
    }

    #[test]
    fn equal_seeds_give_equal_output() {
        for kind in Kind::ALL {
            let a = Fake::from_seed(5).records(kind, 20).unwrap();
            assert_eq!(a, Fake::from_seed(5).records(kind, 20).unwrap());
            assert_ne!(a, Fake::from_seed(6).records(kind, 20).unwrap());
        }
    }

    #[test]
    fn count_boundaries() {
        let mut fake = Fake::from_seed(0);
        assert!(fake.records(Kind::Icd10, 0).unwrap().is_empty());
        for count in [MAX_COUNT + 1, u32::MAX] {
            assert_eq!(
                fake.records(Kind::Icd10, count),
                Err(FakeError::CountOutOfRange { count })
            );
        }
    }

    #[test]
    fn kind_round_trips() {
        for kind in Kind::ALL {
            assert_eq!(kind.as_str().parse::<Kind>(), Ok(kind));
        }
        assert_eq!("ICD10".parse::<Kind>(), Err(UnknownKindError));
    }

    #[cfg(feature = "serde")]
    #[test]
    fn serializes_record_fields() {
        let record = Fake::from_seed(1).record(Kind::Icf).unwrap();
        assert_eq!(
            serde_json::to_value(&record).unwrap(),
            serde_json::json!({"kind": "icf", "code": record.code(), "title": record.title()})
        );
    }
}
