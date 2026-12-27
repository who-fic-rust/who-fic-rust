//! ICD-11: the Eleventh Revision of the International Classification of
//! Diseases, in effect since 2022.
//!
//! ICD-11 distinguishes the *Foundation* (a semantic network of entities
//! with URIs) from *linearizations*, chiefly the MMS (Mortality and
//! Morbidity Statistics), which is where codes live. This module models
//! MMS codes. Foundation URIs/entity IDs are out of scope for this crate.
//!
//! # Code syntax
//!
//! ```text
//! stem        = chapterchar letter digit base34 [ "." 1*2base34 ]
//! extension   = "X" letter digit 1*3base34       ; 4 to 6 characters, no "."
//! chapterchar = digit / letter, not "X"          ; identifies the chapter
//! base34      = digit / letter
//! letter      = A–Z excluding "I" and "O"        ; excluded to avoid 1/0 confusion
//! ```
//!
//! - Stem codes are 4 characters before any subdivision, e.g. `8B20`,
//!   `CA40`, with subdivisions like `CA40.0`.
//! - The letters `I` and `O` never appear anywhere in an ICD-11 code.
//! - The second character is always a letter — this distinguishes ICD-11
//!   codes from ICD-10 codes (`letter digit digit`) at a glance.
//! - The third character is always a digit (WHO's "forced number").
//! - Codes beginning with `X` are [`ExtensionCode`]s, used only in
//!   postcoordination ([`Cluster`]); [`Icd11Code`] rejects them.
//!
//! Parsing validates syntax and structure only, not whether WHO has
//! actually assigned a given code.

use std::fmt;
use std::str::FromStr;

/// An ICD-11 MMS stem code, e.g. `8B20` or `CA40.0`.
///
/// Wraps a validated, canonical (uppercase) string form. The only way to
/// construct one is by parsing (`FromStr`/`TryFrom<&str>`).
///
/// Codes beginning with `X` are extension codes, not stem codes; use
/// [`ExtensionCode`] for those — [`Icd11Code::from_str`] rejects them.
///
/// ```
/// use who_fic_icd::icd11::Icd11Code;
///
/// let code: Icd11Code = "ca40.0".parse().unwrap();
/// assert_eq!(code.as_str(), "CA40.0");
/// ```
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Icd11Code(String);

impl Icd11Code {
    /// Returns the canonical (uppercase) string form of the code.
    ///
    /// ```
    /// use who_fic_icd::icd11::Icd11Code;
    ///
    /// let code: Icd11Code = "8b20".parse().unwrap();
    /// assert_eq!(code.as_str(), "8B20");
    /// ```
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Returns the 4-character stem, e.g. `"CA40"` for `CA40.0`.
    ///
    /// ```
    /// use who_fic_icd::icd11::Icd11Code;
    ///
    /// let code: Icd11Code = "CA40.0".parse().unwrap();
    /// assert_eq!(code.stem(), "CA40");
    /// ```
    pub fn stem(&self) -> &str {
        self.0
            .split_once('.')
            .map_or(self.0.as_str(), |(head, _)| head)
    }

    /// Returns the subdivision (the part after the `.`), if present.
    ///
    /// ```
    /// use who_fic_icd::icd11::Icd11Code;
    ///
    /// let with_sub: Icd11Code = "CA40.0".parse().unwrap();
    /// assert_eq!(with_sub.subdivision(), Some("0"));
    ///
    /// let without_sub: Icd11Code = "8B20".parse().unwrap();
    /// assert_eq!(without_sub.subdivision(), None);
    /// ```
    pub fn subdivision(&self) -> Option<&str> {
        self.0.split_once('.').map(|(_, tail)| tail)
    }

    /// Returns `true` if the code's subdivision is `Y` ("other specified").
    ///
    /// Checks only the `.Y` subdivision suffix. Per WHO's ICD-11 Reference
    /// Guide 1.2.4.1, 4-character block-level residuals end in `Y` without a
    /// dot, and chapters with more than 240 blocks also use `F` as a residual;
    /// because `F` is also an ordinary base-34 character in non-residual
    /// codes (e.g. `1C1F`, `CA0F`), authoritative residual status requires WHO
    /// data ([`linearization::Icd11ClassEntry::is_residual`]).
    ///
    /// ```
    /// use who_fic_icd::icd11::Icd11Code;
    ///
    /// let code: Icd11Code = "8B20.Y".parse().unwrap();
    /// assert!(code.is_residual_other());
    /// ```
    pub fn is_residual_other(&self) -> bool {
        self.0.ends_with(".Y")
    }

    /// Returns `true` if the code's subdivision is `Z` ("unspecified").
    ///
    /// Checks only the `.Z` subdivision suffix. Per WHO's ICD-11 Reference
    /// Guide 1.2.4.1, 4-character block-level residuals end in `Z` without a
    /// dot, and chapters with more than 240 blocks also use `G` as a residual;
    /// because `G` is also an ordinary base-34 character in non-residual
    /// codes, authoritative residual status requires WHO data
    /// ([`linearization::Icd11ClassEntry::is_residual`]).
    ///
    /// ```
    /// use who_fic_icd::icd11::Icd11Code;
    ///
    /// let code: Icd11Code = "8B20.Z".parse().unwrap();
    /// assert!(code.is_residual_unspecified());
    /// ```
    pub fn is_residual_unspecified(&self) -> bool {
        self.0.ends_with(".Z")
    }

    /// Returns the chapter identified by this code's leading character, or
    /// `None` if the leading character is not (yet) assigned to any
    /// chapter.
    ///
    /// ```
    /// use who_fic_icd::icd11::{Icd11Chapter, Icd11Code};
    ///
    /// let code: Icd11Code = "8B20".parse().unwrap();
    /// assert_eq!(code.chapter(), Some(Icd11Chapter::Chapter08));
    /// ```
    pub fn chapter(&self) -> Option<Icd11Chapter> {
        Icd11Chapter::from_leading_char(self.0.chars().next()?)
    }
}

impl AsRef<str> for Icd11Code {
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl fmt::Display for Icd11Code {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl FromStr for Icd11Code {
    type Err = Icd11ParseError;

    /// Parses an ICD-11 stem code. Case-insensitive; whitespace is not
    /// trimmed. Rejects `X`-prefixed input — use [`ExtensionCode`] instead.
    ///
    /// ```
    /// use who_fic_icd::icd11::Icd11Code;
    /// use std::str::FromStr;
    ///
    /// assert!(Icd11Code::from_str("8B20").is_ok());
    /// assert!(Icd11Code::from_str("XK9J").is_err());
    /// ```
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if s.starts_with(['X', 'x']) {
            return Err(Icd11ParseError::InvalidStructure {
                reason: "codes beginning with 'X' are extension codes; use ExtensionCode::from_str instead",
            });
        }
        parse_stem_shape(s).map(Icd11Code)
    }
}

impl TryFrom<&str> for Icd11Code {
    type Error = Icd11ParseError;

    /// ```
    /// use who_fic_icd::icd11::Icd11Code;
    ///
    /// let code = Icd11Code::try_from("1A00").unwrap();
    /// assert_eq!(code.as_str(), "1A00");
    /// ```
    fn try_from(s: &str) -> Result<Self, Self::Error> {
        s.parse()
    }
}

#[cfg(feature = "serde")]
impl serde::Serialize for Icd11Code {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.collect_str(self)
    }
}

#[cfg(feature = "serde")]
impl<'de> serde::Deserialize<'de> for Icd11Code {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let s = String::deserialize(deserializer)?;
        s.parse().map_err(serde::de::Error::custom)
    }
}

/// An ICD-11 extension code, e.g. `XK8G` or `XA9HN5`.
///
/// Grammar (WHO ICD-11 Reference Guide, 1.2.4.1 and 2.10.2 examples):
/// `"X" letter digit 1*3base34` — 4 to 6 characters, no `.`.
///
/// Extension codes (severity, anatomy, temporality, etc.) are used only in
/// postcoordination — attached to a stem code via `&` in a [`Cluster`] —
/// never alone. They are a separate type from [`Icd11Code`] so that
/// stem-only APIs are type-enforced: an `ExtensionCode` cannot be passed
/// where an `Icd11Code` is expected, and vice versa.
///
/// ```
/// use who_fic_icd::icd11::ExtensionCode;
///
/// let ext: ExtensionCode = "xk9j".parse().unwrap();
/// assert_eq!(ext.as_str(), "XK9J");
/// ```
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ExtensionCode(String);

impl ExtensionCode {
    /// Returns the canonical (uppercase) string form of the extension code.
    ///
    /// ```
    /// use who_fic_icd::icd11::ExtensionCode;
    ///
    /// let ext: ExtensionCode = "XK9J".parse().unwrap();
    /// assert_eq!(ext.as_str(), "XK9J");
    /// ```
    pub fn as_str(&self) -> &str {
        &self.0
    }

    /// Returns the whole extension code, e.g. `"XA9HN5"`.
    ///
    /// Before 0.5.1 extension codes were parsed with the stem grammar and
    /// this returned the first four characters. WHO extension codes are
    /// flat (4 to 6 characters, no `.`), so there is no separate stem.
    ///
    /// ```
    /// # #![allow(deprecated)]
    /// use who_fic_icd::icd11::ExtensionCode;
    ///
    /// let ext: ExtensionCode = "XA9HN5".parse().unwrap();
    /// assert_eq!(ext.stem(), "XA9HN5");
    /// ```
    #[deprecated(
        since = "0.5.1",
        note = "extension codes are flat (no stem/subdivision split); use as_str()"
    )]
    pub fn stem(&self) -> &str {
        &self.0
    }

    /// Always `None`: WHO extension codes have no `.` subdivision.
    ///
    /// ```
    /// # #![allow(deprecated)]
    /// use who_fic_icd::icd11::ExtensionCode;
    ///
    /// let ext: ExtensionCode = "XA9HN5".parse().unwrap();
    /// assert_eq!(ext.subdivision(), None);
    /// ```
    #[deprecated(
        since = "0.5.1",
        note = "extension codes have no subdivision; this always returns None"
    )]
    pub fn subdivision(&self) -> Option<&str> {
        None
    }

    /// Returns the chapter for an extension code, which is always
    /// [`Icd11Chapter::ChapterX`].
    ///
    /// ```
    /// use who_fic_icd::icd11::{ExtensionCode, Icd11Chapter};
    ///
    /// let ext: ExtensionCode = "XA9HN5".parse().unwrap();
    /// assert_eq!(ext.chapter(), Icd11Chapter::ChapterX);
    /// ```
    pub fn chapter(&self) -> Icd11Chapter {
        Icd11Chapter::ChapterX
    }
}

impl AsRef<str> for ExtensionCode {
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl fmt::Display for ExtensionCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl FromStr for ExtensionCode {
    type Err = Icd11ParseError;

    /// Parses an ICD-11 extension code. Case-insensitive; whitespace is not
    /// trimmed. Requires an `X` prefix — use [`Icd11Code`] for stem codes.
    ///
    /// ```
    /// use who_fic_icd::icd11::ExtensionCode;
    /// use std::str::FromStr;
    ///
    /// assert!(ExtensionCode::from_str("XK9J").is_ok());
    /// assert!(ExtensionCode::from_str("8B20").is_err());
    /// ```
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if s.is_empty() {
            return Err(Icd11ParseError::Empty);
        }
        if !s.starts_with(['X', 'x']) {
            return Err(Icd11ParseError::InvalidStructure {
                reason: "extension codes must begin with 'X'; use Icd11Code::from_str for stem codes",
            });
        }
        parse_extension_shape(s).map(ExtensionCode)
    }
}

impl TryFrom<&str> for ExtensionCode {
    type Error = Icd11ParseError;

    /// ```
    /// use who_fic_icd::icd11::ExtensionCode;
    ///
    /// let ext = ExtensionCode::try_from("XK9J").unwrap();
    /// assert_eq!(ext.as_str(), "XK9J");
    /// ```
    fn try_from(s: &str) -> Result<Self, Self::Error> {
        s.parse()
    }
}

#[cfg(feature = "serde")]
impl serde::Serialize for ExtensionCode {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.collect_str(self)
    }
}

#[cfg(feature = "serde")]
impl<'de> serde::Deserialize<'de> for ExtensionCode {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let s = String::deserialize(deserializer)?;
        s.parse().map_err(serde::de::Error::custom)
    }
}

/// Parses the stem shape `chapterchar letter digit base34 [ "." 1*2base34 ]`
/// (WHO ICD-11 Reference Guide 1.2.4.1: a letter in the second position and
/// a "forced number" in the third). The caller has already rejected an `X`
/// prefix. Returns the canonical (uppercase) string form.
fn parse_stem_shape(s: &str) -> Result<String, Icd11ParseError> {
    if s.is_empty() {
        return Err(Icd11ParseError::Empty);
    }
    let len = s.chars().count();
    if !(4..=7).contains(&len) {
        return Err(Icd11ParseError::InvalidLength { found: len });
    }
    for (position, c) in s.chars().enumerate() {
        match position {
            1 => check_letter_no_io(c, position)?,
            2 => check_digit(c, position)?,
            4 if c != '.' => return Err(Icd11ParseError::InvalidCharacter { position, found: c }),
            4 if len == 5 => {
                return Err(Icd11ParseError::InvalidStructure {
                    reason: "subdivision must have 1 to 2 characters after '.'",
                });
            }
            4 => (),
            _ => check_alnum_no_io(c, position)?,
        }
    }
    Ok(s.to_ascii_uppercase())
}

/// The caller has already checked the X prefix.
fn parse_extension_shape(s: &str) -> Result<String, Icd11ParseError> {
    let len = s.chars().count();
    if !(4..=6).contains(&len) {
        return Err(Icd11ParseError::InvalidLength { found: len });
    }
    for (position, c) in s.chars().enumerate().skip(1) {
        match position {
            1 => check_letter_no_io(c, position)?,
            2 => check_digit(c, position)?,
            _ => check_alnum_no_io(c, position)?,
        }
    }
    Ok(s.to_ascii_uppercase())
}

fn check_digit(c: char, position: usize) -> Result<(), Icd11ParseError> {
    if c.is_ascii_digit() {
        Ok(())
    } else {
        Err(Icd11ParseError::InvalidCharacter { position, found: c })
    }
}

fn check_alnum_no_io(c: char, position: usize) -> Result<(), Icd11ParseError> {
    if !c.is_ascii_alphanumeric() {
        return Err(Icd11ParseError::InvalidCharacter { position, found: c });
    }
    check_not_i_or_o(c, position)
}

fn check_letter_no_io(c: char, position: usize) -> Result<(), Icd11ParseError> {
    if !c.is_ascii_alphabetic() {
        return Err(Icd11ParseError::InvalidCharacter { position, found: c });
    }
    check_not_i_or_o(c, position)
}

fn check_not_i_or_o(c: char, position: usize) -> Result<(), Icd11ParseError> {
    match c.to_ascii_uppercase() {
        'I' | 'O' => Err(Icd11ParseError::InvalidCharacter { position, found: c }),
        _ => Ok(()),
    }
}

/// The chapters of the ICD-11 MMS linearization: chapters 01–26, plus `V`
/// (supplementary section for functioning assessment) and `X` (extension
/// codes).
///
/// The leading character of a code always identifies its chapter — see the
/// [ICD-11 MMS reference guide](https://icdcdn.who.int/icd11referenceguide/en/html/index.html).
/// This is WHO's official chapter-to-leading-character table (a structural
/// fact, not copyrighted classification content):
///
/// | Chapter | Char | Chapter | Char | Chapter | Char |
/// |---------|------|---------|------|---------|------|
/// | 01      | `1`  | 10      | `A`  | 19      | `K`  |
/// | 02      | `2`  | 11      | `B`  | 20      | `L`  |
/// | 03      | `3`  | 12      | `C`  | 21      | `M`  |
/// | 04      | `4`  | 13      | `D`  | 22      | `N`  |
/// | 05      | `5`  | 14      | `E`  | 23      | `P`  |
/// | 06      | `6`  | 15      | `F`  | 24      | `Q`  |
/// | 07      | `7`  | 16      | `G`  | 25      | `R`  |
/// | 08      | `8`  | 17      | `H`  | 26      | `S`  |
/// | 09      | `9`  | 18      | `J`  | V       | `V`  |
/// |         |      |         |      | X       | `X`  |
///
/// Note chapters 18 and 23 use `J` and `P` respectively, skipping `I` and
/// `O` (never valid in ICD-11 codes). The leading characters `0`, `T`, `U`,
/// `W`, `Y`, `Z` are not (yet) assigned to any chapter;
/// [`Icd11Code::chapter`] returns `None` for those.
///
/// ```
/// use who_fic_icd::icd11::{Icd11Chapter, Icd11Code};
///
/// let code: Icd11Code = "CA40.0".parse().unwrap();
/// assert_eq!(code.chapter(), Some(Icd11Chapter::Chapter12));
/// assert_eq!(Icd11Chapter::Chapter12.leading_char(), 'C');
/// ```
#[non_exhaustive]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Icd11Chapter {
    /// Chapter 01 (leading char `1`).
    Chapter01,
    /// Chapter 02 (leading char `2`).
    Chapter02,
    /// Chapter 03 (leading char `3`).
    Chapter03,
    /// Chapter 04 (leading char `4`).
    Chapter04,
    /// Chapter 05 (leading char `5`).
    Chapter05,
    /// Chapter 06 (leading char `6`).
    Chapter06,
    /// Chapter 07 (leading char `7`).
    Chapter07,
    /// Chapter 08 (leading char `8`).
    Chapter08,
    /// Chapter 09 (leading char `9`).
    Chapter09,
    /// Chapter 10 (leading char `A`).
    Chapter10,
    /// Chapter 11 (leading char `B`).
    Chapter11,
    /// Chapter 12 (leading char `C`).
    Chapter12,
    /// Chapter 13 (leading char `D`).
    Chapter13,
    /// Chapter 14 (leading char `E`).
    Chapter14,
    /// Chapter 15 (leading char `F`).
    Chapter15,
    /// Chapter 16 (leading char `G`).
    Chapter16,
    /// Chapter 17 (leading char `H`).
    Chapter17,
    /// Chapter 18 (leading char `J`).
    Chapter18,
    /// Chapter 19 (leading char `K`).
    Chapter19,
    /// Chapter 20 (leading char `L`).
    Chapter20,
    /// Chapter 21 (leading char `M`).
    Chapter21,
    /// Chapter 22 (leading char `N`).
    Chapter22,
    /// Chapter 23 (leading char `P`).
    Chapter23,
    /// Chapter 24 (leading char `Q`).
    Chapter24,
    /// Chapter 25 (leading char `R`).
    Chapter25,
    /// Chapter 26 (leading char `S`).
    Chapter26,
    /// Supplementary section V (leading char `V`).
    ChapterV,
    /// Extension codes, used only in postcoordination (leading char `X`).
    ChapterX,
}

impl Icd11Chapter {
    /// Returns the chapter identified by the given leading character
    /// (case-insensitive), or `None` if it is not assigned to any chapter.
    ///
    /// ```
    /// use who_fic_icd::icd11::Icd11Chapter;
    ///
    /// assert_eq!(Icd11Chapter::from_leading_char('8'), Some(Icd11Chapter::Chapter08));
    /// assert_eq!(Icd11Chapter::from_leading_char('x'), Some(Icd11Chapter::ChapterX));
    /// assert_eq!(Icd11Chapter::from_leading_char('T'), None); // unassigned
    /// ```
    pub fn from_leading_char(c: char) -> Option<Self> {
        use Icd11Chapter::*;
        match c.to_ascii_uppercase() {
            '1' => Some(Chapter01),
            '2' => Some(Chapter02),
            '3' => Some(Chapter03),
            '4' => Some(Chapter04),
            '5' => Some(Chapter05),
            '6' => Some(Chapter06),
            '7' => Some(Chapter07),
            '8' => Some(Chapter08),
            '9' => Some(Chapter09),
            'A' => Some(Chapter10),
            'B' => Some(Chapter11),
            'C' => Some(Chapter12),
            'D' => Some(Chapter13),
            'E' => Some(Chapter14),
            'F' => Some(Chapter15),
            'G' => Some(Chapter16),
            'H' => Some(Chapter17),
            'J' => Some(Chapter18),
            'K' => Some(Chapter19),
            'L' => Some(Chapter20),
            'M' => Some(Chapter21),
            'N' => Some(Chapter22),
            'P' => Some(Chapter23),
            'Q' => Some(Chapter24),
            'R' => Some(Chapter25),
            'S' => Some(Chapter26),
            'V' => Some(ChapterV),
            'X' => Some(ChapterX),
            _ => None,
        }
    }

    /// Returns the canonical leading character for this chapter.
    ///
    /// ```
    /// use who_fic_icd::icd11::Icd11Chapter;
    ///
    /// assert_eq!(Icd11Chapter::Chapter01.leading_char(), '1');
    /// assert_eq!(Icd11Chapter::ChapterX.leading_char(), 'X');
    /// ```
    pub fn leading_char(&self) -> char {
        use Icd11Chapter::*;
        match self {
            Chapter01 => '1',
            Chapter02 => '2',
            Chapter03 => '3',
            Chapter04 => '4',
            Chapter05 => '5',
            Chapter06 => '6',
            Chapter07 => '7',
            Chapter08 => '8',
            Chapter09 => '9',
            Chapter10 => 'A',
            Chapter11 => 'B',
            Chapter12 => 'C',
            Chapter13 => 'D',
            Chapter14 => 'E',
            Chapter15 => 'F',
            Chapter16 => 'G',
            Chapter17 => 'H',
            Chapter18 => 'J',
            Chapter19 => 'K',
            Chapter20 => 'L',
            Chapter21 => 'M',
            Chapter22 => 'N',
            Chapter23 => 'P',
            Chapter24 => 'Q',
            Chapter25 => 'R',
            Chapter26 => 'S',
            ChapterV => 'V',
            ChapterX => 'X',
        }
    }

    /// Returns WHO's MMS chapter number label (`"01"`–`"26"`, `"V"`, or `"X"`).
    ///
    /// ```
    /// use who_fic_icd::icd11::Icd11Chapter;
    ///
    /// assert_eq!(Icd11Chapter::Chapter01.as_str(), "01");
    /// assert_eq!(Icd11Chapter::Chapter08.as_ref(), "08");
    /// assert_eq!(Icd11Chapter::ChapterV.to_string(), "V");
    /// assert_eq!(Icd11Chapter::ChapterX.as_str(), "X");
    /// ```
    pub fn as_str(&self) -> &'static str {
        use Icd11Chapter::*;
        match self {
            Chapter01 => "01",
            Chapter02 => "02",
            Chapter03 => "03",
            Chapter04 => "04",
            Chapter05 => "05",
            Chapter06 => "06",
            Chapter07 => "07",
            Chapter08 => "08",
            Chapter09 => "09",
            Chapter10 => "10",
            Chapter11 => "11",
            Chapter12 => "12",
            Chapter13 => "13",
            Chapter14 => "14",
            Chapter15 => "15",
            Chapter16 => "16",
            Chapter17 => "17",
            Chapter18 => "18",
            Chapter19 => "19",
            Chapter20 => "20",
            Chapter21 => "21",
            Chapter22 => "22",
            Chapter23 => "23",
            Chapter24 => "24",
            Chapter25 => "25",
            Chapter26 => "26",
            ChapterV => "V",
            ChapterX => "X",
        }
    }
}

impl AsRef<str> for Icd11Chapter {
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl fmt::Display for Icd11Chapter {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// An error parsing an [`Icd11Code`], [`ExtensionCode`], or [`Cluster`].
///
/// Follows the shared error shape used across `who-fic` crates (see
/// `specs/architecture.md`): empty input, invalid length, an invalid
/// character at a known position, or a structural problem that isn't
/// reducible to a single bad character or length.
///
/// ```
/// use who_fic_icd::icd11::{Icd11Code, Icd11ParseError};
/// use std::str::FromStr;
///
/// assert_eq!(Icd11Code::from_str(""), Err(Icd11ParseError::Empty));
/// ```
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Icd11ParseError {
    /// The input was empty.
    Empty,
    /// The input's overall length is not valid for any ICD-11 code shape.
    InvalidLength {
        /// The number of characters found.
        found: usize,
    },
    /// A specific character was not valid at its position.
    InvalidCharacter {
        /// The zero-based character position in the complete input, including
        /// earlier stems, extensions and separators in a cluster.
        position: usize,
        /// The offending character.
        found: char,
    },
    /// The input had a structural problem not reducible to a single bad
    /// character or an invalid overall length.
    InvalidStructure {
        /// A human-readable explanation.
        reason: &'static str,
    },
}

impl fmt::Display for Icd11ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => write!(f, "ICD-11 code is empty"),
            Self::InvalidLength { found } => {
                write!(f, "invalid ICD-11 code length: {found}")
            }
            Self::InvalidCharacter { position, found } => {
                write!(f, "invalid character {found:?} at position {position}")
            }
            Self::InvalidStructure { reason } => {
                write!(f, "invalid ICD-11 code structure: {reason}")
            }
        }
    }
}

impl std::error::Error for Icd11ParseError {}

/// One stem code together with any extension codes attached to it via `&`
/// in a postcoordination [`Cluster`].
///
/// ```
/// use who_fic_icd::icd11::Cluster;
/// use std::str::FromStr;
///
/// let cluster = Cluster::from_str("8B20&XK9J").unwrap();
/// let group = &cluster.groups()[0];
/// assert_eq!(group.stem().as_str(), "8B20");
/// assert_eq!(group.extensions()[0].as_str(), "XK9J");
/// ```
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ClusterStem {
    stem: Icd11Code,
    extensions: Vec<ExtensionCode>,
}

impl ClusterStem {
    /// Returns the stem code of this group.
    ///
    /// ```
    /// use who_fic_icd::icd11::Cluster;
    /// use std::str::FromStr;
    ///
    /// let cluster = Cluster::from_str("8B20&XK9J").unwrap();
    /// assert_eq!(cluster.groups()[0].stem().as_str(), "8B20");
    /// ```
    pub fn stem(&self) -> &Icd11Code {
        &self.stem
    }

    /// Returns the extension codes attached to this group's stem, in the
    /// order they appeared in the cluster string.
    ///
    /// ```
    /// use who_fic_icd::icd11::Cluster;
    /// use std::str::FromStr;
    ///
    /// let cluster = Cluster::from_str("8B20&XK9J").unwrap();
    /// assert_eq!(cluster.groups()[0].extensions().len(), 1);
    /// ```
    pub fn extensions(&self) -> &[ExtensionCode] {
        &self.extensions
    }
}

impl fmt::Display for ClusterStem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.stem)?;
        for extension in &self.extensions {
            write!(f, "&{extension}")?;
        }
        Ok(())
    }
}

#[cfg(feature = "serde")]
impl serde::Serialize for ClusterStem {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.collect_str(self)
    }
}

#[cfg(feature = "serde")]
impl<'de> serde::Deserialize<'de> for ClusterStem {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let s = String::deserialize(deserializer)?;
        if s.is_empty() {
            return Err(serde::de::Error::custom(Icd11ParseError::Empty));
        }
        if s.contains('/') {
            return Err(serde::de::Error::custom(
                Icd11ParseError::InvalidStructure {
                    reason: "cluster stem group must not contain '/'; deserialize Cluster instead",
                },
            ));
        }
        parse_cluster_stem_segment(&s, &s).map_err(serde::de::Error::custom)
    }
}

// The preceding components have already passed ASCII validation, so
// the byte offset of the component is also its character offset.
fn cluster_error(input: &str, part: &str, error: Icd11ParseError) -> Icd11ParseError {
    let Icd11ParseError::InvalidCharacter { position, found } = error else {
        return error;
    };
    match input
        .as_bytes()
        .subslice_range(part.as_bytes())
        .and_then(|range| range.start.checked_add(position))
    {
        Some(position) => Icd11ParseError::InvalidCharacter { position, found },
        None => Icd11ParseError::InvalidStructure {
            reason: "cannot compute cluster character position",
        },
    }
}

fn parse_cluster_stem_segment(input: &str, segment: &str) -> Result<ClusterStem, Icd11ParseError> {
    let mut parts = segment.split('&');
    let Some(stem_str) = parts.next().filter(|s| !s.is_empty()) else {
        return Err(Icd11ParseError::InvalidStructure {
            reason: "cluster stem before '&' separator must not be empty",
        });
    };
    let stem = Icd11Code::from_str(stem_str).map_err(|e| cluster_error(input, stem_str, e))?;
    let mut extensions = Vec::new();
    for extension_str in parts {
        if extension_str.is_empty() {
            return Err(Icd11ParseError::InvalidStructure {
                reason: "cluster extension after '&' separator must not be empty",
            });
        }
        extensions.push(
            ExtensionCode::from_str(extension_str)
                .map_err(|e| cluster_error(input, extension_str, e))?,
        );
    }
    Ok(ClusterStem { stem, extensions })
}

/// A parsed ICD-11 postcoordination cluster string.
///
/// ICD-11 codes combine into clusters using two separators:
///
/// - `&` joins a stem code with one or more extension codes, e.g.
///   `8B20&XK9J`.
/// - `/` joins multiple stem groups into one clinical concept, e.g.
///   `NA07.1/8B20`.
///
/// **Representation choice** (the spec leaves this open — documented here):
/// a cluster is modeled as an ordered list of [`ClusterStem`] groups, one
/// per `/`-separated segment, each holding one required stem code and zero
/// or more `&`-attached extension codes. This directly mirrors the two
/// separators' precedence (`/` splits the whole string into groups, `&`
/// splits each group into a stem plus its extensions) and supports both
/// example forms — and their combination, e.g. `NA07.1/8B20&XK9J` — without
/// a special case.
///
/// This parses **syntax only**: whether a given extension is actually
/// permitted on a given stem requires WHO data and is out of scope.
///
/// ```
/// use who_fic_icd::icd11::Cluster;
/// use std::str::FromStr;
///
/// let cluster = Cluster::from_str("NA07.1/8B20").unwrap();
/// assert_eq!(cluster.groups().len(), 2);
/// assert_eq!(cluster.to_string(), "NA07.1/8B20");
/// ```
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Cluster {
    groups: Vec<ClusterStem>,
}

impl Cluster {
    /// Returns the parsed `/`-separated groups, in order.
    ///
    /// ```
    /// use who_fic_icd::icd11::Cluster;
    /// use std::str::FromStr;
    ///
    /// let cluster = Cluster::from_str("8B20&XK9J").unwrap();
    /// assert_eq!(cluster.groups().len(), 1);
    /// ```
    pub fn groups(&self) -> &[ClusterStem] {
        &self.groups
    }

    /// Iterates over every stem code in the cluster, one per group.
    ///
    /// ```
    /// use who_fic_icd::icd11::Cluster;
    /// use std::str::FromStr;
    ///
    /// let cluster = Cluster::from_str("NA07.1/8B20").unwrap();
    /// let stems: Vec<&str> = cluster.stems().map(|s| s.as_str()).collect();
    /// assert_eq!(stems, vec!["NA07.1", "8B20"]);
    /// ```
    pub fn stems(&self) -> impl Iterator<Item = &Icd11Code> + '_ {
        self.groups.iter().map(|group| &group.stem)
    }

    /// Iterates over every extension code in the cluster, across all
    /// groups, in order.
    ///
    /// ```
    /// use who_fic_icd::icd11::Cluster;
    /// use std::str::FromStr;
    ///
    /// let cluster = Cluster::from_str("8B20&XK9J").unwrap();
    /// let extensions: Vec<&str> = cluster.extensions().map(|e| e.as_str()).collect();
    /// assert_eq!(extensions, vec!["XK9J"]);
    /// ```
    pub fn extensions(&self) -> impl Iterator<Item = &ExtensionCode> + '_ {
        self.groups.iter().flat_map(|group| group.extensions.iter())
    }
}

impl fmt::Display for Cluster {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (i, group) in self.groups.iter().enumerate() {
            if i > 0 {
                write!(f, "/")?;
            }
            write!(f, "{group}")?;
        }
        Ok(())
    }
}

impl From<Icd11Code> for Cluster {
    /// Promotes a validated [`Icd11Code`] into a single-stem [`Cluster`]
    /// without re-parsing.
    ///
    /// ```
    /// use who_fic_icd::icd11::{Cluster, Icd11Code};
    ///
    /// let code: Icd11Code = "8B20".parse().unwrap();
    /// let cluster = Cluster::from(code);
    /// assert_eq!(cluster.to_string(), "8B20");
    /// ```
    fn from(stem: Icd11Code) -> Self {
        Self {
            groups: vec![ClusterStem {
                stem,
                extensions: Vec::new(),
            }],
        }
    }
}

impl<'a> IntoIterator for &'a Cluster {
    type Item = &'a ClusterStem;
    type IntoIter = std::slice::Iter<'a, ClusterStem>;

    fn into_iter(self) -> Self::IntoIter {
        self.groups.iter()
    }
}

impl IntoIterator for Cluster {
    type Item = ClusterStem;
    type IntoIter = std::vec::IntoIter<ClusterStem>;

    fn into_iter(self) -> Self::IntoIter {
        self.groups.into_iter()
    }
}

impl FromStr for Cluster {
    type Err = Icd11ParseError;

    /// Parses a postcoordination cluster string.
    ///
    /// ```
    /// use who_fic_icd::icd11::Cluster;
    /// use std::str::FromStr;
    ///
    /// assert!(Cluster::from_str("8B20&XK9J").is_ok());
    /// assert!(Cluster::from_str("NA07.1/8B20").is_ok());
    /// assert!(Cluster::from_str("").is_err());
    /// ```
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if s.is_empty() {
            return Err(Icd11ParseError::Empty);
        }
        let mut groups = Vec::new();
        for segment in s.split('/') {
            if segment.is_empty() {
                return Err(Icd11ParseError::InvalidStructure {
                    reason: "cluster segment between '/' separators must not be empty",
                });
            }
            groups.push(parse_cluster_stem_segment(s, segment)?);
        }
        Ok(Cluster { groups })
    }
}

impl TryFrom<&str> for Cluster {
    type Error = Icd11ParseError;

    /// ```
    /// use who_fic_icd::icd11::Cluster;
    ///
    /// let cluster = Cluster::try_from("8B20&XK9J").unwrap();
    /// assert_eq!(cluster.groups().len(), 1);
    /// ```
    fn try_from(s: &str) -> Result<Self, Self::Error> {
        s.parse()
    }
}

#[cfg(feature = "serde")]
impl serde::Serialize for Cluster {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        serializer.collect_str(self)
    }
}

#[cfg(feature = "serde")]
impl<'de> serde::Deserialize<'de> for Cluster {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let s = String::deserialize(deserializer)?;
        s.parse().map_err(serde::de::Error::custom)
    }
}

/// Adapts rows from a parsed WHO Simplified Linearization Output export
/// (`who-fic-linearization`) into [`Icd11Code`]-keyed title lookups.
///
/// Requires the `linearization` feature. WHO distributes the ICD-11 MMS as
/// this TSV export; per this workspace's licensing constraint
/// (`specs/architecture.md`), this crate never bundles or fetches that
/// content — the caller reads an export file they obtained themselves
/// through a [`who_fic_linearization::LinearizationReader`], and
/// [`linearization::Icd11LinearizationIndex::from_rows`] adapts its generic
/// row iterator into typed [`Icd11Code`] lookups.
///
/// A real MMS export mixes category rows (which carry a `Code`) with
/// chapter and block rows (which do not — [`who_fic_linearization::LinearizationRow::code`]
/// is `None` for those). Rows without a code are expected and are silently
/// skipped, not treated as an error.
#[cfg(feature = "linearization")]
pub mod linearization {
    use super::{ExtensionCode, Icd11Code};
    use std::collections::BTreeMap;
    use std::fmt;
    pub use who_fic_linearization::IndexIssue;
    use who_fic_linearization::{LinearizationError, LinearizationRow};

    /// One MMS row indexed by [`Icd11LinearizationIndex`], adapted to a
    /// typed [`Icd11Code`].
    ///
    /// ```
    /// use who_fic_linearization::LinearizationReader;
    /// use who_fic_icd::icd11::linearization::Icd11LinearizationIndex;
    /// use who_fic_icd::icd11::Icd11Code;
    /// use std::str::FromStr;
    ///
    /// let tsv = "Foundation URI\tLinearization (release) URI\tCode\tBlockId\tTitle\tClassKind\tDepthInKind\tIsResidual\tPrimaryLocation\tChapterNo\tBrowserLink\tisLeaf\tnoOfNonResidualChildren\tVersion:x\n\
    ///            uri\turi\t1A00\t\t\"Example category\"\tcategory\t1\tFalse\tTrue\t01\t\"link\"\tTrue\t0\n";
    /// let reader = LinearizationReader::from_str(tsv);
    /// let index = Icd11LinearizationIndex::from_rows(reader).unwrap();
    /// let entry = index.get(&Icd11Code::from_str("1A00").unwrap()).unwrap();
    /// assert_eq!(entry.code().as_str(), "1A00");
    /// assert_eq!(entry.title(), "Example category");
    /// assert_eq!(entry.class_kind(), "category");
    /// assert_eq!(entry.chapter_no(), Some("01"));
    /// assert!(!entry.is_residual());
    /// ```
    #[derive(Clone, Debug, PartialEq, Eq)]
    #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
    pub struct Icd11ClassEntry {
        code: Icd11Code,
        title: String,
        class_kind: String,
        is_residual: bool,
        chapter_no: Option<String>,
        groupings: Vec<String>,
    }

    impl Icd11ClassEntry {
        /// The entry's ICD-11 code.
        ///
        /// ```
        /// # use who_fic_linearization::LinearizationReader;
        /// # use who_fic_icd::icd11::linearization::Icd11LinearizationIndex;
        /// # let tsv = "Foundation URI\tLinearization (release) URI\tCode\tBlockId\tTitle\tClassKind\tDepthInKind\tIsResidual\tPrimaryLocation\tChapterNo\tBrowserLink\tisLeaf\tnoOfNonResidualChildren\tPrimary tabulation\tGrouping1\tGrouping2\tGrouping3\tGrouping4\tGrouping5\n\
        /// #            uri\turi\t1A00\t\t- Example category\tcategory\t1\tFalse\tTrue\t01\tlink\tTrue\t0\tTrue\tExampleBlock\n";
        /// # let index = Icd11LinearizationIndex::from_rows(LinearizationReader::from_str(tsv)).unwrap();
        /// let entry = index.get(&"1A00".parse().unwrap()).unwrap();
        /// assert_eq!(entry.code().as_str(), "1A00");
        /// ```
        pub fn code(&self) -> &Icd11Code {
            &self.code
        }

        /// The row's `Title` column (depth markers already stripped by
        /// `who-fic-linearization`).
        ///
        /// ```
        /// # use who_fic_linearization::LinearizationReader;
        /// # use who_fic_icd::icd11::linearization::Icd11LinearizationIndex;
        /// # let tsv = "Foundation URI\tLinearization (release) URI\tCode\tBlockId\tTitle\tClassKind\tDepthInKind\tIsResidual\tPrimaryLocation\tChapterNo\tBrowserLink\tisLeaf\tnoOfNonResidualChildren\tPrimary tabulation\tGrouping1\tGrouping2\tGrouping3\tGrouping4\tGrouping5\n\
        /// #            uri\turi\t1A00\t\t- Example category\tcategory\t1\tFalse\tTrue\t01\tlink\tTrue\t0\tTrue\tExampleBlock\n";
        /// # let index = Icd11LinearizationIndex::from_rows(LinearizationReader::from_str(tsv)).unwrap();
        /// let entry = index.get(&"1A00".parse().unwrap()).unwrap();
        /// assert_eq!(entry.title(), "Example category");
        /// ```
        pub fn title(&self) -> &str {
            &self.title
        }

        /// The row's `ClassKind` column, e.g. `"category"`.
        ///
        /// Every entry in this index came from a row that had a `Code`, so
        /// in practice this is always `"category"` — but it is captured
        /// verbatim as a string, not assumed, matching
        /// `who_fic_linearization::LinearizationRow::class_kind`.
        ///
        /// ```
        /// # use who_fic_linearization::LinearizationReader;
        /// # use who_fic_icd::icd11::linearization::Icd11LinearizationIndex;
        /// # let tsv = "Foundation URI\tLinearization (release) URI\tCode\tBlockId\tTitle\tClassKind\tDepthInKind\tIsResidual\tPrimaryLocation\tChapterNo\tBrowserLink\tisLeaf\tnoOfNonResidualChildren\tPrimary tabulation\tGrouping1\tGrouping2\tGrouping3\tGrouping4\tGrouping5\n\
        /// #            uri\turi\t1A00\t\t- Example category\tcategory\t1\tFalse\tTrue\t01\tlink\tTrue\t0\tTrue\tExampleBlock\n";
        /// # let index = Icd11LinearizationIndex::from_rows(LinearizationReader::from_str(tsv)).unwrap();
        /// let entry = index.get(&"1A00".parse().unwrap()).unwrap();
        /// assert_eq!(entry.class_kind(), "category");
        /// ```
        pub fn class_kind(&self) -> &str {
            &self.class_kind
        }

        /// The row's `IsResidual` column: whether this is a residual
        /// (`.Y`/`.Z`, "other"/"unspecified") category.
        ///
        /// ```
        /// # use who_fic_linearization::LinearizationReader;
        /// # use who_fic_icd::icd11::linearization::Icd11LinearizationIndex;
        /// # let tsv = "Foundation URI\tLinearization (release) URI\tCode\tBlockId\tTitle\tClassKind\tDepthInKind\tIsResidual\tPrimaryLocation\tChapterNo\tBrowserLink\tisLeaf\tnoOfNonResidualChildren\tPrimary tabulation\tGrouping1\tGrouping2\tGrouping3\tGrouping4\tGrouping5\n\
        /// #            uri\turi\t1A03.Y\t\t- Example category\tcategory\t1\tTrue\tTrue\t01\tlink\tTrue\t0\tTrue\tExampleBlock\n";
        /// # let index = Icd11LinearizationIndex::from_rows(LinearizationReader::from_str(tsv)).unwrap();
        /// let entry = index.get(&"1A03.Y".parse().unwrap()).unwrap();
        /// assert!(entry.is_residual());
        /// ```
        pub fn is_residual(&self) -> bool {
            self.is_residual
        }

        /// The row's `ChapterNo` column, e.g. `"01"`, if present.
        ///
        /// ```
        /// # use who_fic_linearization::LinearizationReader;
        /// # use who_fic_icd::icd11::linearization::Icd11LinearizationIndex;
        /// # let tsv = "Foundation URI\tLinearization (release) URI\tCode\tBlockId\tTitle\tClassKind\tDepthInKind\tIsResidual\tPrimaryLocation\tChapterNo\tBrowserLink\tisLeaf\tnoOfNonResidualChildren\tPrimary tabulation\tGrouping1\tGrouping2\tGrouping3\tGrouping4\tGrouping5\n\
        /// #            uri\turi\t1A00\t\t- Example category\tcategory\t1\tFalse\tTrue\t01\tlink\tTrue\t0\tTrue\tExampleBlock\n";
        /// # let index = Icd11LinearizationIndex::from_rows(LinearizationReader::from_str(tsv)).unwrap();
        /// let entry = index.get(&"1A00".parse().unwrap()).unwrap();
        /// assert_eq!(entry.chapter_no(), Some("01"));
        /// ```
        pub fn chapter_no(&self) -> Option<&str> {
            self.chapter_no.as_deref()
        }

        /// The row's block-grouping path (`Grouping1`..`Grouping5`), in
        /// column order.
        ///
        /// Empty for non-MMS layouts, which have no `Grouping` columns.
        ///
        /// ```
        /// # use who_fic_linearization::LinearizationReader;
        /// # use who_fic_icd::icd11::linearization::Icd11LinearizationIndex;
        /// # let tsv = "Foundation URI\tLinearization (release) URI\tCode\tBlockId\tTitle\tClassKind\tDepthInKind\tIsResidual\tPrimaryLocation\tChapterNo\tBrowserLink\tisLeaf\tnoOfNonResidualChildren\tPrimary tabulation\tGrouping1\tGrouping2\tGrouping3\tGrouping4\tGrouping5\n\
        /// #            uri\turi\t1A00\t\t- Example category\tcategory\t1\tFalse\tTrue\t01\tlink\tTrue\t0\tTrue\tExampleBlock\n";
        /// # let index = Icd11LinearizationIndex::from_rows(LinearizationReader::from_str(tsv)).unwrap();
        /// let entry = index.get(&"1A00".parse().unwrap()).unwrap();
        /// assert_eq!(entry.groupings(), ["ExampleBlock"]);
        /// ```
        pub fn groupings(&self) -> &[String] {
            &self.groupings
        }
    }

    /// A read-only, in-memory lookup from [`Icd11Code`] to its MMS title
    /// and row metadata, built once from a user-supplied linearization
    /// export.
    ///
    /// This is not a live query against WHO's API — it indexes whatever
    /// rows were yielded by the iterator passed to
    /// [`Icd11LinearizationIndex::from_rows`].
    ///
    /// ```
    /// use who_fic_linearization::LinearizationReader;
    /// use who_fic_icd::icd11::linearization::Icd11LinearizationIndex;
    /// use who_fic_icd::icd11::Icd11Code;
    /// use std::str::FromStr;
    ///
    /// let tsv = "Foundation URI\tLinearization (release) URI\tCode\tBlockId\tTitle\tClassKind\tDepthInKind\tIsResidual\tPrimaryLocation\tChapterNo\tBrowserLink\tisLeaf\tnoOfNonResidualChildren\tVersion:x\n\
    ///            uri\turi\t\t\t\"Example chapter\"\tchapter\t1\tFalse\tTrue\t01\t\"link\"\tFalse\t22\n\
    ///            uri\turi\t1A00\t\t\"Example category\"\tcategory\t1\tFalse\tTrue\t01\t\"link\"\tTrue\t0\n";
    /// let reader = LinearizationReader::from_str(tsv);
    /// let index = Icd11LinearizationIndex::from_rows(reader).unwrap();
    ///
    /// // The chapter row has no `Code` and is silently skipped; only the
    /// // category row is indexed.
    /// assert_eq!(index.len(), 1);
    /// assert_eq!(index.title(&Icd11Code::from_str("1A00").unwrap()), Some("Example category"));
    /// ```
    #[derive(Clone, Debug, Default, PartialEq, Eq)]
    pub struct Icd11LinearizationIndex {
        entries: BTreeMap<Icd11Code, Icd11ClassEntry>,
    }

    impl Icd11LinearizationIndex {
        /// Builds an index from a linearization row iterator, typically a
        /// [`who_fic_linearization::LinearizationReader`].
        ///
        /// For each `Ok` row: if [`LinearizationRow::code`] is `None`
        /// (chapter/block rows), the row is silently skipped — expected,
        /// not an error. If it is `Some(s)` but `s` does not parse as an
        /// [`Icd11Code`], that is a genuine anomaly (a row claiming a code
        /// that isn't ICD-11-shaped); this method is deliberately lenient
        /// about it — it skips the row and continues, rather than failing
        /// the whole build, to stay robust against real-world export
        /// quirks. If the iterator itself yields an `Err`, that error is
        /// propagated (wrapped in [`Icd11LinearizationError`]) since it
        /// means the source file itself was malformed.
        ///
        /// ```
        /// use who_fic_icd::icd11::linearization::Icd11LinearizationIndex;
        /// use who_fic_linearization::LinearizationReader;
        ///
        /// let tsv = "Foundation URI\tLinearization (release) URI\tCode\tBlockId\tTitle\tClassKind\tDepthInKind\tIsResidual\tPrimaryLocation\tChapterNo\tBrowserLink\tisLeaf\tnoOfNonResidualChildren\tVersion:x\n\
        ///            uri\turi\t1A00\t\t\"Example category\"\tcategory\t1\tFalse\tTrue\t01\t\"link\"\tTrue\t0\n";
        /// let index = Icd11LinearizationIndex::from_rows(LinearizationReader::from_str(tsv)).unwrap();
        /// assert_eq!(index.len(), 1);
        /// ```
        pub fn from_rows(
            rows: impl Iterator<Item = Result<LinearizationRow, LinearizationError>>,
        ) -> Result<Self, Icd11LinearizationError> {
            Self::from_rows_checked(rows, |_, _| {})
        }

        /// Builds the same index as [`Self::from_rows`] and reports each skipped
        /// or replacing row in input order. The last valid row for a code wins.
        /// A valid extension code such as `XK9J` is reported as
        /// [`IndexIssue::ExtensionCode`], because this index holds stem codes only;
        /// any other unusable code is [`IndexIssue::InvalidCode`].
        /// A reader error stops the build, even after reports have been delivered.
        ///
        /// ```
        /// use who_fic_icd::icd11::linearization::Icd11LinearizationIndex;
        /// use who_fic_linearization::LinearizationReader;
        /// let reader = LinearizationReader::from_str("");
        /// let index = Icd11LinearizationIndex::from_rows_checked(reader, |issue, row| {
        ///     eprintln!("{issue:?} for {}", row.linearization_uri());
        /// }).unwrap();
        /// assert!(index.is_empty());
        /// ```
        pub fn from_rows_checked(
            rows: impl Iterator<Item = Result<LinearizationRow, LinearizationError>>,
            mut report: impl FnMut(IndexIssue, &LinearizationRow),
        ) -> Result<Self, Icd11LinearizationError> {
            let mut entries = BTreeMap::new();
            for result in rows {
                let row = result?;
                let Some(raw) = row.code() else {
                    report(IndexIssue::MissingCode, &row);
                    continue;
                };
                let Ok(code) = raw.parse::<Icd11Code>() else {
                    let issue = if raw.parse::<ExtensionCode>().is_ok() {
                        IndexIssue::ExtensionCode
                    } else {
                        IndexIssue::InvalidCode
                    };
                    report(issue, &row);
                    continue;
                };
                let entry = Icd11ClassEntry {
                    code: code.clone(),
                    title: row.title().to_owned(),
                    class_kind: row.class_kind().to_owned(),
                    is_residual: row.is_residual(),
                    chapter_no: row.chapter_no().map(str::to_string),
                    groupings: row.groupings().to_vec(),
                };
                if entries.insert(code, entry).is_some() {
                    report(IndexIssue::DuplicateCode, &row);
                }
            }
            Ok(Self { entries })
        }

        /// Returns `true` if `code` is present in the index.
        ///
        /// ```
        /// use who_fic_linearization::LinearizationReader;
        /// use who_fic_icd::icd11::linearization::Icd11LinearizationIndex;
        /// use who_fic_icd::icd11::Icd11Code;
        /// use std::str::FromStr;
        ///
        /// let tsv = "Foundation URI\tLinearization (release) URI\tCode\tBlockId\tTitle\tClassKind\tDepthInKind\tIsResidual\tPrimaryLocation\tChapterNo\tBrowserLink\tisLeaf\tnoOfNonResidualChildren\tVersion:x\n\
        ///            uri\turi\t1A00\t\t\"Example category\"\tcategory\t1\tFalse\tTrue\t01\t\"link\"\tTrue\t0\n";
        /// let index = Icd11LinearizationIndex::from_rows(LinearizationReader::from_str(tsv)).unwrap();
        /// assert!(index.contains(&Icd11Code::from_str("1A00").unwrap()));
        /// assert!(!index.contains(&Icd11Code::from_str("CA40").unwrap()));
        /// ```
        pub fn contains(&self, code: &Icd11Code) -> bool {
            self.entries.contains_key(code)
        }

        /// The title of the given code, if it is in the index.
        ///
        /// ```
        /// use who_fic_linearization::LinearizationReader;
        /// use who_fic_icd::icd11::linearization::Icd11LinearizationIndex;
        /// use who_fic_icd::icd11::Icd11Code;
        /// use std::str::FromStr;
        ///
        /// let tsv = "Foundation URI\tLinearization (release) URI\tCode\tBlockId\tTitle\tClassKind\tDepthInKind\tIsResidual\tPrimaryLocation\tChapterNo\tBrowserLink\tisLeaf\tnoOfNonResidualChildren\tVersion:x\n\
        ///            uri\turi\t1A00\t\t\"Example category\"\tcategory\t1\tFalse\tTrue\t01\t\"link\"\tTrue\t0\n";
        /// let reader = LinearizationReader::from_str(tsv);
        /// let index = Icd11LinearizationIndex::from_rows(reader).unwrap();
        /// assert_eq!(index.title(&Icd11Code::from_str("1A00").unwrap()), Some("Example category"));
        /// assert_eq!(index.title(&Icd11Code::from_str("CA40").unwrap()), None);
        /// ```
        pub fn title(&self, code: &Icd11Code) -> Option<&str> {
            self.entries.get(code).map(|entry| entry.title.as_str())
        }

        /// The full entry for the given code, if it is in the index.
        ///
        /// ```
        /// use who_fic_linearization::LinearizationReader;
        /// use who_fic_icd::icd11::linearization::Icd11LinearizationIndex;
        /// use who_fic_icd::icd11::Icd11Code;
        /// use std::str::FromStr;
        ///
        /// let tsv = "Foundation URI\tLinearization (release) URI\tCode\tBlockId\tTitle\tClassKind\tDepthInKind\tIsResidual\tPrimaryLocation\tChapterNo\tBrowserLink\tisLeaf\tnoOfNonResidualChildren\tVersion:x\n\
        ///            uri\turi\t1A00\t\t\"Example category\"\tcategory\t1\tFalse\tTrue\t01\t\"link\"\tTrue\t0\n";
        /// let reader = LinearizationReader::from_str(tsv);
        /// let index = Icd11LinearizationIndex::from_rows(reader).unwrap();
        /// assert!(index.get(&Icd11Code::from_str("1A00").unwrap()).is_some());
        /// assert!(index.get(&Icd11Code::from_str("CA40").unwrap()).is_none());
        /// ```
        pub fn get(&self, code: &Icd11Code) -> Option<&Icd11ClassEntry> {
            self.entries.get(code)
        }

        /// Iterates every indexed entry, in ascending code order.
        ///
        /// ```
        /// use who_fic_linearization::LinearizationReader;
        /// use who_fic_icd::icd11::linearization::Icd11LinearizationIndex;
        ///
        /// let tsv = "Foundation URI\tLinearization (release) URI\tCode\tBlockId\tTitle\tClassKind\tDepthInKind\tIsResidual\tPrimaryLocation\tChapterNo\tBrowserLink\tisLeaf\tnoOfNonResidualChildren\tVersion:x\n\
        ///            uri\turi\t1A00\t\t\"Example category\"\tcategory\t1\tFalse\tTrue\t01\t\"link\"\tTrue\t0\n";
        /// let reader = LinearizationReader::from_str(tsv);
        /// let index = Icd11LinearizationIndex::from_rows(reader).unwrap();
        /// assert_eq!(index.iter().count(), 1);
        /// ```
        pub fn iter(&self) -> impl Iterator<Item = &Icd11ClassEntry> {
            self.entries.values()
        }

        /// The number of indexed entries.
        ///
        /// ```
        /// use who_fic_linearization::LinearizationReader;
        /// use who_fic_icd::icd11::linearization::Icd11LinearizationIndex;
        ///
        /// let tsv = "Foundation URI\tLinearization (release) URI\tCode\tBlockId\tTitle\tClassKind\tDepthInKind\tIsResidual\tPrimaryLocation\tChapterNo\tBrowserLink\tisLeaf\tnoOfNonResidualChildren\tVersion:x\n";
        /// let reader = LinearizationReader::from_str(tsv);
        /// let index = Icd11LinearizationIndex::from_rows(reader).unwrap();
        /// assert_eq!(index.len(), 0);
        /// ```
        pub fn len(&self) -> usize {
            self.entries.len()
        }

        /// Returns `true` if the index has no entries.
        ///
        /// ```
        /// use who_fic_linearization::LinearizationReader;
        /// use who_fic_icd::icd11::linearization::Icd11LinearizationIndex;
        ///
        /// let tsv = "Foundation URI\tLinearization (release) URI\tCode\tBlockId\tTitle\tClassKind\tDepthInKind\tIsResidual\tPrimaryLocation\tChapterNo\tBrowserLink\tisLeaf\tnoOfNonResidualChildren\tVersion:x\n";
        /// let reader = LinearizationReader::from_str(tsv);
        /// let index = Icd11LinearizationIndex::from_rows(reader).unwrap();
        /// assert!(index.is_empty());
        /// ```
        pub fn is_empty(&self) -> bool {
            self.entries.is_empty()
        }
    }

    impl<'a> IntoIterator for &'a Icd11LinearizationIndex {
        type Item = &'a Icd11ClassEntry;
        type IntoIter = std::collections::btree_map::Values<'a, Icd11Code, Icd11ClassEntry>;

        fn into_iter(self) -> Self::IntoIter {
            self.entries.values()
        }
    }

    impl IntoIterator for Icd11LinearizationIndex {
        type Item = Icd11ClassEntry;
        type IntoIter = std::collections::btree_map::IntoValues<Icd11Code, Icd11ClassEntry>;

        fn into_iter(self) -> Self::IntoIter {
            self.entries.into_values()
        }
    }

    /// An error building an [`Icd11LinearizationIndex`].
    ///
    /// `#[non_exhaustive]` so new variants can be added without a breaking
    /// change.
    ///
    /// ```
    /// use who_fic_icd::icd11::linearization::Icd11LinearizationError;
    ///
    /// fn assert_error_trait<E: std::error::Error>() {}
    /// assert_error_trait::<Icd11LinearizationError>();
    /// ```
    #[non_exhaustive]
    #[derive(Clone, Debug, PartialEq, Eq)]
    pub enum Icd11LinearizationError {
        /// The underlying [`who_fic_linearization::LinearizationReader`]
        /// failed to read or parse a row (e.g. malformed TSV) — the source
        /// file itself was malformed, a genuine error.
        Linearization(LinearizationError),
    }

    impl From<LinearizationError> for Icd11LinearizationError {
        fn from(source: LinearizationError) -> Self {
            Self::Linearization(source)
        }
    }

    impl fmt::Display for Icd11LinearizationError {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            match self {
                Self::Linearization(source) => {
                    write!(f, "linearization reader error: {source}")
                }
            }
        }
    }

    impl std::error::Error for Icd11LinearizationError {
        fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
            match self {
                Self::Linearization(source) => Some(source),
            }
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;
        use std::str::FromStr;
        use who_fic_linearization::LinearizationReader;

        #[cfg(feature = "serde")]
        #[test]
        fn forwards_serde_to_parser() {
            fn check<T: serde::Serialize + serde::de::DeserializeOwned>() {}
            check::<LinearizationRow>();
        }

        /// A tiny MMS-layout fixture: a chapter row (no code), a category
        /// row with a real code, and a residual (`.Y`) category row — the
        /// normal shape of a real MMS export.
        const MMS_TSV: &str = "Foundation URI\tLinearization (release) URI\tCode\tBlockId\tTitle\tClassKind\tDepthInKind\tIsResidual\tPrimaryLocation\tChapterNo\tBrowserLink\tisLeaf\tnoOfNonResidualChildren\tPrimary tabulation\tGrouping1\tGrouping2\tGrouping3\tGrouping4\tGrouping5\tVersion:2026 Apr 15 - 14:33 UTC\n\
http://id.who.int/icd/entity/900000001\thttp://id.who.int/icd/release/11/beta/mms/900000001\t\t\t\"Example chapter\"\tchapter\t1\tFalse\tTrue\t01\t\"link\"\tFalse\t22\n\
http://id.who.int/icd/entity/900000003\thttp://id.who.int/icd/release/11/beta/mms/900000003\t1A00\t\t\"- - - Example category\"\tcategory\t1\tFalse\tTrue\t01\t\"link\"\tTrue\t0\tTrue\tBlockL1-1A0\n\
http://id.who.int/icd/entity/999999999\thttp://id.who.int/icd/release/11/beta/mms/999999999\t1A03.Y\t\t\"- - - Example category, other specified\"\tcategory\t1\tTrue\tTrue\t01\t\"link\"\tTrue\t0\tTrue\tBlockL1-1A0\n";

        fn fixture_index() -> Icd11LinearizationIndex {
            let reader = LinearizationReader::from_str(MMS_TSV);
            Icd11LinearizationIndex::from_rows(reader).expect("fixture should build")
        }

        #[test]
        fn checked_import_reports_skips_and_canonical_duplicates() {
            let tsv = "Foundation URI\tLinearization (release) URI\tCode\tBlockId\tTitle\tClassKind\tDepthInKind\tIsResidual\tPrimaryLocation\tChapterNo\tBrowserLink\tisLeaf\tnoOfNonResidualChildren\n\
                   a\tfirst\t1A00\t\tFirst\n\
                   b\tblock\t\t\tExample block\tblock\n\
                   c\tinvalid\t?\n\
                   e\textension\tXK9J\t\tExample extension\n\
                   d\tlast\t1a00\t\tLast\n";
            let mut issues = Vec::new();
            let index = Icd11LinearizationIndex::from_rows_checked(
                LinearizationReader::from_str(tsv),
                |issue, row| issues.push((issue, row.linearization_uri().to_owned())),
            )
            .unwrap();
            assert_eq!(
                issues,
                [
                    (IndexIssue::MissingCode, "block".to_owned()),
                    (IndexIssue::InvalidCode, "invalid".to_owned()),
                    (IndexIssue::ExtensionCode, "extension".to_owned()),
                    (IndexIssue::DuplicateCode, "last".to_owned()),
                ]
            );
            assert_eq!(index.len(), 1);
            assert_eq!(index.title(&"1A00".parse().unwrap()), Some("Last"));
            let lenient =
                Icd11LinearizationIndex::from_rows(LinearizationReader::from_str(tsv)).unwrap();
            assert!(index.iter().eq(lenient.iter()));
        }

        #[test]
        fn title_and_get_work_for_category_row() {
            let index = fixture_index();
            let category = Icd11Code::from_str("1A00").unwrap();
            assert!(index.contains(&category));
            assert!(!index.contains(&Icd11Code::from_str("CA40").unwrap()));
            assert_eq!(index.title(&category), Some("Example category"));
            let entry = index.get(&category).unwrap();
            assert_eq!(entry.title(), "Example category");
            assert_eq!(entry.class_kind(), "category");
            assert_eq!(entry.chapter_no(), Some("01"));
            assert!(!entry.is_residual());
            assert_eq!(entry.groupings(), &["BlockL1-1A0".to_string()]);
            assert!(!index.is_empty());
            assert_eq!(index, fixture_index());
            assert!(Icd11LinearizationIndex::default().is_empty());
        }

        #[test]
        fn chapter_row_without_code_is_excluded() {
            let index = fixture_index();
            // Only the 2 rows with a `Code` are indexed; the chapter row
            // has none.
            assert_eq!(index.len(), 2);
        }

        #[test]
        fn residual_flag_flows_through_to_entry() {
            let index = fixture_index();
            let residual = Icd11Code::from_str("1A03.Y").unwrap();
            let entry = index.get(&residual).unwrap();
            assert!(entry.is_residual());
        }

        #[test]
        fn skips_row_with_code_that_fails_to_parse_as_icd11() {
            // "A00" is ICD-10-shaped, not a valid ICD-11 code: a real-world
            // export anomaly this index is lenient about.
            let tsv = "Foundation URI\tLinearization (release) URI\tCode\tBlockId\tTitle\tClassKind\tDepthInKind\tIsResidual\tPrimaryLocation\tChapterNo\tBrowserLink\tisLeaf\tnoOfNonResidualChildren\tVersion:x\n\
uri\turi\tA00\t\t\"Bad code\"\tcategory\t1\tFalse\tTrue\t\t\"link\"\tTrue\t0\n";
            let reader = LinearizationReader::from_str(tsv);
            let index = Icd11LinearizationIndex::from_rows(reader).unwrap();
            assert!(index.is_empty());
        }

        #[test]
        fn propagates_reader_errors() {
            // An unterminated quoted `Title` field is a malformed source
            // file: a genuine error, not silently skipped.
            let tsv = "Foundation URI\tLinearization (release) URI\tCode\tBlockId\tTitle\tClassKind\tDepthInKind\tIsResidual\tPrimaryLocation\tChapterNo\tBrowserLink\tisLeaf\tnoOfNonResidualChildren\tVersion:x\n\
uri\turi\t\t\t\"Unterminated title\tcategory\t1\tFalse\tTrue\t\t\tTrue\t0\n";
            let reader = LinearizationReader::from_str(tsv);
            let err = Icd11LinearizationIndex::from_rows(reader).unwrap_err();
            assert!(matches!(err, Icd11LinearizationError::Linearization(_)));
            assert!(err.to_string().contains("linearization reader error"));
            assert!(std::error::Error::source(&err).is_some());
        }

        #[cfg(feature = "serde")]
        #[test]
        fn entry_serde_round_trip() {
            let index = fixture_index();
            let category = Icd11Code::from_str("1A00").unwrap();
            let entry = index.get(&category).unwrap();
            let json = serde_json::to_string(entry).unwrap();
            let back: Icd11ClassEntry = serde_json::from_str(&json).unwrap();
            assert_eq!(&back, entry);
        }

        #[test]
        fn iter_and_into_iter_agree_in_ascending_code_order() {
            let index = fixture_index();
            let via_iter: Vec<&str> = index.iter().map(|e| e.code().as_str()).collect();
            let via_into_iter: Vec<&str> =
                (&index).into_iter().map(|e| e.code().as_str()).collect();
            let via_owned_iter: Vec<String> = fixture_index()
                .into_iter()
                .map(|e| e.code().as_str().to_string())
                .collect();
            assert_eq!(via_iter, vec!["1A00", "1A03.Y"]);
            assert_eq!(via_iter, via_into_iter);
            assert_eq!(
                via_owned_iter,
                vec!["1A00".to_string(), "1A03.Y".to_string()]
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_known_good_stem_codes() {
        for good in ["8B20", "CA40.0", "1A00", "8b20", "bb1a.9k"] {
            assert!(
                Icd11Code::from_str(good).is_ok(),
                "expected {good:?} to parse"
            );
        }
    }

    #[test]
    fn accepts_known_good_extension_codes() {
        // Examples from WHO's ICD-11 Reference Guide (2.10.2): 4, 5 and 6
        // characters, never a dot.
        for good in ["XK8G", "xk8g", "XT5R", "XN6P4", "XA9HN5", "XM05B3"] {
            assert!(
                ExtensionCode::from_str(good).is_ok(),
                "expected {good:?} to parse"
            );
        }
    }

    #[test]
    fn round_trips_to_canonical_uppercase() {
        let code = Icd11Code::from_str("ca40.0").unwrap();
        assert_eq!(code.as_str(), "CA40.0");
        assert_eq!(code.as_ref(), "CA40.0");
        let formatted = code.to_string();
        assert_eq!(formatted, "CA40.0");
        assert_eq!(Icd11Code::from_str(&formatted).unwrap(), code);
    }

    #[test]
    fn stem_and_subdivision_accessors() {
        let code = Icd11Code::from_str("CA40.0").unwrap();
        assert_eq!(code.stem(), "CA40");
        assert_eq!(code.subdivision(), Some("0"));

        let no_sub = Icd11Code::from_str("8B20").unwrap();
        assert_eq!(no_sub.stem(), "8B20");
        assert_eq!(no_sub.subdivision(), None);
    }

    #[test]
    fn residual_flags() {
        let other: Icd11Code = "8B20.Y".parse().unwrap();
        assert!(other.is_residual_other());
        assert!(!other.is_residual_unspecified());

        let unspecified: Icd11Code = "8B20.Z".parse().unwrap();
        assert!(unspecified.is_residual_unspecified());
        assert!(!unspecified.is_residual_other());

        let neither: Icd11Code = "8B20.0".parse().unwrap();
        assert!(!neither.is_residual_other());
        assert!(!neither.is_residual_unspecified());
    }

    #[test]
    fn rejects_empty() {
        assert_eq!(Icd11Code::from_str(""), Err(Icd11ParseError::Empty));
    }

    #[test]
    fn rejects_too_short() {
        assert_eq!(
            Icd11Code::from_str("8B2"),
            Err(Icd11ParseError::InvalidLength { found: 3 })
        );
    }

    #[test]
    fn rejects_icd10_shaped_code() {
        // Second character is a digit, never valid for ICD-11.
        assert!(matches!(
            Icd11Code::from_str("A00"),
            Err(Icd11ParseError::InvalidLength { .. })
        ));
        assert!(matches!(
            Icd11Code::from_str("A63.9"),
            Err(Icd11ParseError::InvalidCharacter { position: 1, .. })
        ));
    }

    #[test]
    fn rejects_letter_i_and_o_anywhere() {
        for bad in ["IB20", "8I20", "8BI0", "8B2I", "OB20", "8O20"] {
            assert!(
                matches!(
                    Icd11Code::from_str(bad),
                    Err(Icd11ParseError::InvalidCharacter { .. })
                ),
                "expected {bad:?} to be rejected"
            );
        }
    }

    #[test]
    fn rejects_digit_in_second_position() {
        assert!(matches!(
            Icd11Code::from_str("8820"),
            Err(Icd11ParseError::InvalidCharacter { position: 1, .. })
        ));
    }

    #[test]
    fn rejects_wrong_separator() {
        assert!(matches!(
            Icd11Code::from_str("8B20,0"),
            Err(Icd11ParseError::InvalidCharacter { position: 4, .. })
        ));
    }

    #[test]
    fn rejects_empty_subdivision() {
        assert_eq!(
            Icd11Code::from_str("8B20."),
            Err(Icd11ParseError::InvalidStructure {
                reason: "subdivision must have 1 to 2 characters after '.'"
            })
        );
    }

    #[test]
    fn rejects_overlong_input() {
        assert!(matches!(
            Icd11Code::from_str("8B20.ABCDEFG"),
            Err(Icd11ParseError::InvalidLength { .. })
        ));
    }

    #[test]
    fn length_checks_count_characters_before_allocating() {
        let long = "é".repeat(100_000);
        assert_eq!(
            Icd11Code::from_str(&long),
            Err(Icd11ParseError::InvalidLength { found: 100_000 })
        );
        assert_eq!(
            ExtensionCode::from_str(&format!("X{long}")),
            Err(Icd11ParseError::InvalidLength { found: 100_001 })
        );
        assert_eq!(
            ExtensionCode::from_str("XK8é"),
            Err(Icd11ParseError::InvalidCharacter {
                position: 3,
                found: 'é'
            })
        );
    }

    #[test]
    fn stem_third_character_is_a_forced_digit() {
        assert_eq!(
            Icd11Code::from_str("1AA0"),
            Err(Icd11ParseError::InvalidCharacter {
                position: 2,
                found: 'A'
            })
        );
        assert!(Icd11Code::from_str("1A0A").is_ok());
        assert!(Icd11Code::try_from("ZZ9Z.ZZ").is_ok());
    }

    #[test]
    fn extension_code_grammar_is_flat() {
        // Previously accepted dotted form: rejected since 0.5.1.
        assert_eq!(
            ExtensionCode::from_str("XA00.6"),
            Err(Icd11ParseError::InvalidCharacter {
                position: 4,
                found: '.'
            })
        );
        assert_eq!(
            ExtensionCode::from_str("XAA0"),
            Err(Icd11ParseError::InvalidCharacter {
                position: 2,
                found: 'A'
            })
        );
        assert_eq!(
            ExtensionCode::from_str("X1A0"),
            Err(Icd11ParseError::InvalidCharacter {
                position: 1,
                found: '1'
            })
        );
        assert_eq!(
            ExtensionCode::from_str("XK8"),
            Err(Icd11ParseError::InvalidLength { found: 3 })
        );
        assert_eq!(
            ExtensionCode::from_str("XM05B3A"),
            Err(Icd11ParseError::InvalidLength { found: 7 })
        );
        assert!(matches!(
            ExtensionCode::from_str("XK8I"),
            Err(Icd11ParseError::InvalidCharacter { position: 3, .. })
        ));
        assert_eq!(ExtensionCode::from_str(""), Err(Icd11ParseError::Empty));
    }

    #[test]
    #[expect(deprecated, reason = "test the legacy accessors")]
    fn deprecated_extension_accessors() {
        let ext = ExtensionCode::from_str("XA9HN5").unwrap();
        assert_eq!(ext.stem(), "XA9HN5");
        assert_eq!(ext.subdivision(), None);
    }

    #[test]
    fn icd11_code_rejects_x_prefixed_input() {
        assert_eq!(
            Icd11Code::from_str("XK9J"),
            Err(Icd11ParseError::InvalidStructure {
                reason: "codes beginning with 'X' are extension codes; use ExtensionCode::from_str instead",
            })
        );
    }

    #[test]
    fn extension_code_requires_x_prefix() {
        assert_eq!(
            ExtensionCode::from_str("8B20"),
            Err(Icd11ParseError::InvalidStructure {
                reason: "extension codes must begin with 'X'; use Icd11Code::from_str for stem codes",
            })
        );
    }

    #[test]
    fn chapter_leading_char_table() {
        use Icd11Chapter::*;
        let cases: &[(char, Option<Icd11Chapter>)] = &[
            ('0', None),
            ('1', Some(Chapter01)),
            ('2', Some(Chapter02)),
            ('3', Some(Chapter03)),
            ('4', Some(Chapter04)),
            ('5', Some(Chapter05)),
            ('6', Some(Chapter06)),
            ('7', Some(Chapter07)),
            ('8', Some(Chapter08)),
            ('9', Some(Chapter09)),
            ('A', Some(Chapter10)),
            ('B', Some(Chapter11)),
            ('C', Some(Chapter12)),
            ('D', Some(Chapter13)),
            ('E', Some(Chapter14)),
            ('F', Some(Chapter15)),
            ('G', Some(Chapter16)),
            ('H', Some(Chapter17)),
            ('J', Some(Chapter18)),
            ('K', Some(Chapter19)),
            ('L', Some(Chapter20)),
            ('M', Some(Chapter21)),
            ('N', Some(Chapter22)),
            ('P', Some(Chapter23)),
            ('Q', Some(Chapter24)),
            ('R', Some(Chapter25)),
            ('S', Some(Chapter26)),
            ('T', None),
            ('U', None),
            ('V', Some(ChapterV)),
            ('W', None),
            ('X', Some(ChapterX)),
            ('Y', None),
            ('Z', None),
        ];
        for (leading_char, expected) in cases {
            assert_eq!(
                Icd11Chapter::from_leading_char(*leading_char),
                *expected,
                "leading char {leading_char}"
            );
            if let Some(chapter) = expected {
                assert_eq!(chapter.leading_char(), leading_char.to_ascii_uppercase());
            }
        }
    }

    #[test]
    fn code_chapter_accessor_matches_leading_char_lookup() {
        let code = Icd11Code::from_str("8B20").unwrap();
        assert_eq!(code.chapter(), Some(Icd11Chapter::Chapter08));

        let unassigned = Icd11Code::from_str("0B20").unwrap();
        assert_eq!(unassigned.chapter(), None);
    }

    #[test]
    fn chapter_as_str_and_display_cover_all_variants() {
        use Icd11Chapter::*;
        let cases = [
            (Chapter01, "01"),
            (Chapter02, "02"),
            (Chapter03, "03"),
            (Chapter04, "04"),
            (Chapter05, "05"),
            (Chapter06, "06"),
            (Chapter07, "07"),
            (Chapter08, "08"),
            (Chapter09, "09"),
            (Chapter10, "10"),
            (Chapter11, "11"),
            (Chapter12, "12"),
            (Chapter13, "13"),
            (Chapter14, "14"),
            (Chapter15, "15"),
            (Chapter16, "16"),
            (Chapter17, "17"),
            (Chapter18, "18"),
            (Chapter19, "19"),
            (Chapter20, "20"),
            (Chapter21, "21"),
            (Chapter22, "22"),
            (Chapter23, "23"),
            (Chapter24, "24"),
            (Chapter25, "25"),
            (Chapter26, "26"),
            (ChapterV, "V"),
            (ChapterX, "X"),
        ];
        for (chapter, label) in cases {
            assert_eq!(
                Icd11Chapter::from_leading_char(chapter.leading_char()),
                Some(chapter)
            );
            assert_eq!(chapter.as_str(), label);
            assert_eq!(chapter.as_ref(), label);
            assert_eq!(chapter.to_string(), label);
        }
    }

    #[test]
    fn cluster_owned_into_iter_yields_groups_in_order() {
        let cluster = Cluster::from_str("NA07.1/8B20&XK9J").unwrap();
        let groups: Vec<String> = cluster.into_iter().map(|g| g.to_string()).collect();
        assert_eq!(groups, vec!["NA07.1", "8B20&XK9J"]);
    }

    #[test]
    fn cluster_parses_ampersand_form() {
        let cluster = Cluster::from_str("8B20&XK9J").unwrap();
        assert_eq!(cluster.groups().len(), 1);
        assert_eq!(cluster.groups()[0].stem().as_str(), "8B20");
        assert_eq!(cluster.groups()[0].extensions().len(), 1);
        assert_eq!(cluster.groups()[0].extensions()[0].as_str(), "XK9J");
        assert_eq!(cluster.to_string(), "8B20&XK9J");
    }

    #[test]
    fn cluster_parses_slash_form() {
        let cluster = Cluster::from_str("NA07.1/8B20").unwrap();
        assert_eq!(cluster.groups().len(), 2);
        assert_eq!(cluster.groups()[0].stem().as_str(), "NA07.1");
        assert!(cluster.groups()[0].extensions().is_empty());
        assert_eq!(cluster.groups()[1].stem().as_str(), "8B20");
        assert_eq!(cluster.to_string(), "NA07.1/8B20");
    }

    #[test]
    fn cluster_parses_combined_form() {
        let cluster = Cluster::from_str("NA07.1/8B20&XK9J&XA9HN5").unwrap();
        assert_eq!(cluster.groups().len(), 2);
        assert_eq!(cluster.groups()[1].extensions().len(), 2);
        let stems: Vec<&str> = cluster.stems().map(|s| s.as_str()).collect();
        assert_eq!(stems, vec!["NA07.1", "8B20"]);
        let extensions: Vec<&str> = cluster.extensions().map(|e| e.as_str()).collect();
        assert_eq!(extensions, vec!["XK9J", "XA9HN5"]);
        assert_eq!(cluster.to_string(), "NA07.1/8B20&XK9J&XA9HN5");
    }

    #[test]
    fn cluster_parses_who_reference_examples() {
        // WHO ICD-API release notes and ICD-11 Reference Guide 2.10.2.
        for s in [
            "2C25.Z&XK8G&XA9HN5",
            "BA41.0&XA7RE3&XA7NQ7",
            "GB51&XK8G&XN6P4",
            "5A11/5A23",
            "DD51&XK8G/ME24.2&XT5R",
        ] {
            let cluster = Cluster::from_str(s).unwrap_or_else(|e| panic!("{s}: {e}"));
            assert_eq!(cluster.to_string(), s);
        }
        let who = Cluster::from_str("2C25.Z&XK8G&XA9HN5").unwrap();
        assert_eq!(who.groups()[0].stem().as_str(), "2C25.Z");
        let exts: Vec<&str> = who.extensions().map(|e| e.as_str()).collect();
        assert_eq!(exts, ["XK8G", "XA9HN5"]);
    }

    #[test]
    fn cluster_rejects_empty() {
        assert_eq!(Cluster::from_str(""), Err(Icd11ParseError::Empty));
    }

    #[test]
    fn cluster_rejects_empty_segment() {
        for bad in [
            "8B20//CA40",
            "8B20/",
            "/8B20",
            "8B20&",
            "&XK8G",
            "8B20&&XK8G",
        ] {
            assert!(
                matches!(
                    Cluster::from_str(bad),
                    Err(Icd11ParseError::InvalidStructure { .. })
                ),
                "expected {bad:?} to fail with InvalidStructure, got {:?}",
                Cluster::from_str(bad)
            );
        }
    }

    #[test]
    fn cluster_positions_count_from_the_start_of_the_input() {
        for (input, position, found) in [
            ("8B20&XK!J", 7, '!'),
            ("NA07.1/8!20", 8, '!'),
            ("8B20&XK8G/NA07.1&XK8G&XAéH", 24, 'é'),
            ("8B20/8B20/8B!0", 12, '!'),
        ] {
            assert_eq!(
                input.parse::<Cluster>(),
                Err(Icd11ParseError::InvalidCharacter { position, found }),
                "{input}"
            );
        }
    }

    #[test]
    fn cluster_propagates_stem_and_extension_errors() {
        assert!(Cluster::from_str("XK9J").is_err()); // stem position needs a stem code, not an extension
        assert!(Cluster::from_str("8B20&8B20").is_err()); // second position needs an extension code
        let ext = ExtensionCode::try_from("xk9j").unwrap();
        assert_eq!(ext.as_ref(), "XK9J");
        assert_eq!(ext.chapter(), Icd11Chapter::ChapterX);
        assert_eq!(ext, ExtensionCode::from_str("XK9J").unwrap());
        let stem: Icd11Code = "8b20".parse().unwrap();
        let promoted = Cluster::from(stem.clone());
        assert_eq!(promoted, Cluster::from_str(stem.as_str()).unwrap());
        let iterated: Vec<&Icd11Code> = (&promoted).into_iter().map(ClusterStem::stem).collect();
        assert_eq!(iterated, vec![&stem]);
        assert_eq!(
            Cluster::try_from("8b20&xk9j").unwrap(),
            Cluster::from_str("8B20&XK9J").unwrap()
        );
    }

    #[test]
    fn parse_error_display_covers_all_variants() {
        assert_eq!(Icd11ParseError::Empty.to_string(), "ICD-11 code is empty");
        assert_eq!(
            Icd11ParseError::InvalidLength { found: 3 }.to_string(),
            "invalid ICD-11 code length: 3"
        );
        assert_eq!(
            Icd11ParseError::InvalidCharacter {
                position: 1,
                found: '8'
            }
            .to_string(),
            "invalid character '8' at position 1"
        );
        assert_eq!(
            Icd11ParseError::InvalidStructure { reason: "bad" }.to_string(),
            "invalid ICD-11 code structure: bad"
        );
    }

    #[cfg(feature = "serde")]
    #[test]
    fn serde_round_trip_cluster_and_cluster_stem() {
        let cluster: Cluster = "dd51&xk8g/me24.2&xt5r".parse().unwrap();
        let json = serde_json::to_string(&cluster).unwrap();
        assert_eq!(json, "\"DD51&XK8G/ME24.2&XT5R\"");
        let back: Cluster = serde_json::from_str(&json).unwrap();
        assert_eq!(back, cluster);

        let group = &cluster.groups()[0];
        let group_json = serde_json::to_string(group).unwrap();
        assert_eq!(group_json, "\"DD51&XK8G\"");
        let group_back: ClusterStem = serde_json::from_str("\"dd51&xk8g\"").unwrap();
        assert_eq!(&group_back, group);

        for bad in ["\"\"", "\"8B20&\"", "\"XK9J\""] {
            assert!(
                serde_json::from_str::<Cluster>(bad).is_err(),
                "Cluster {bad}"
            );
            assert!(
                serde_json::from_str::<ClusterStem>(bad).is_err(),
                "ClusterStem {bad}"
            );
        }
        assert!(serde_json::from_str::<ClusterStem>("\"NA07.1/8B20\"").is_err());
    }

    #[cfg(feature = "serde")]
    #[test]
    fn serde_round_trip_icd11_code() {
        let code = Icd11Code::from_str("CA40.0").unwrap();
        let json = serde_json::to_string(&code).unwrap();
        assert_eq!(json, "\"CA40.0\"");
        let back: Icd11Code = serde_json::from_str(&json).unwrap();
        assert_eq!(back, code);
    }

    #[cfg(feature = "serde")]
    #[test]
    fn serde_round_trip_extension_code() {
        let ext = ExtensionCode::from_str("XK9J").unwrap();
        let json = serde_json::to_string(&ext).unwrap();
        assert_eq!(json, "\"XK9J\"");
        let back: ExtensionCode = serde_json::from_str(&json).unwrap();
        assert_eq!(back, ext);
    }

    #[cfg(feature = "serde")]
    #[test]
    fn serde_rejects_invalid_string() {
        assert!(serde_json::from_str::<Icd11Code>("\"not a code\"").is_err());
    }

    #[cfg(feature = "serde")]
    #[test]
    fn serde_chapter_round_trip() {
        let chapter = Icd11Chapter::Chapter08;
        let s = serde_json::to_string(&chapter).unwrap();
        let back: Icd11Chapter = serde_json::from_str(&s).unwrap();
        assert_eq!(back, chapter);
    }
}

#[cfg(test)]
mod proptests {
    use super::*;
    use proptest::prelude::*;

    fn valid_stem_char() -> impl Strategy<Value = char> {
        prop_oneof![
            (b'0'..=b'9').prop_map(char::from),
            (b'A'..=b'Z')
                .prop_filter("no I/O", |c| *c != b'I' && *c != b'O')
                .prop_map(char::from),
        ]
    }

    fn valid_letter_no_io() -> impl Strategy<Value = char> {
        (b'A'..=b'Z')
            .prop_filter("no I/O", |c| *c != b'I' && *c != b'O')
            .prop_map(char::from)
    }

    fn valid_stem_code_strategy() -> impl Strategy<Value = String> {
        (
            valid_stem_char(),
            valid_letter_no_io(),
            (b'0'..=b'9').prop_map(char::from),
            valid_stem_char(),
            proptest::option::of((valid_stem_char(), proptest::option::of(valid_stem_char()))),
        )
            .prop_map(|(c0, c1, c2, c3, sub)| {
                let mut s = String::new();
                s.push(c0);
                s.push(c1);
                s.push(c2);
                s.push(c3);
                if let Some((s0, s1)) = sub {
                    s.push('.');
                    s.push(s0);
                    if let Some(s1) = s1 {
                        s.push(s1);
                    }
                }
                s
            })
            // Exclude X-prefixed stems: Icd11Code::from_str rejects those by design.
            .prop_filter("not X-prefixed", |s| {
                !s.starts_with('X') && !s.starts_with('x')
            })
    }

    fn valid_extension_code_strategy() -> impl Strategy<Value = String> {
        (
            valid_letter_no_io(),
            (b'0'..=b'9').prop_map(char::from),
            proptest::collection::vec(valid_stem_char(), 1..=3),
            any::<bool>(),
        )
            .prop_map(|(c1, c2, rest, lower)| {
                let s: String = ['X', c1, c2].into_iter().chain(rest).collect();
                if lower { s.to_ascii_lowercase() } else { s }
            })
    }

    fn valid_cluster_strategy() -> impl Strategy<Value = String> {
        let group = (
            valid_stem_code_strategy(),
            proptest::collection::vec(valid_extension_code_strategy(), 0..=3),
        )
            .prop_map(|(stem, exts)| {
                let mut out = stem;
                for ext in exts {
                    out.push('&');
                    out.push_str(&ext);
                }
                out
            });
        proptest::collection::vec(group, 1..=3).prop_map(|groups| groups.join("/"))
    }

    proptest! {
        #[test]
        fn round_trip_parse_format_parse(s in valid_stem_code_strategy()) {
            let parsed = Icd11Code::from_str(&s).expect("valid-shaped string should parse");
            let formatted = parsed.to_string();
            prop_assert_eq!(parsed.as_ref(), formatted.as_str());
            let reparsed = Icd11Code::from_str(&formatted).expect("canonical form should reparse");
            prop_assert_eq!(parsed, reparsed);
        }

        #[test]
        fn extension_round_trip(s in valid_extension_code_strategy()) {
            let parsed = ExtensionCode::from_str(&s).expect("valid-shaped extension should parse");
            prop_assert_eq!(parsed.as_str(), s.to_ascii_uppercase());
            prop_assert_eq!(parsed.as_ref(), parsed.as_str());
            prop_assert_eq!(ExtensionCode::from_str(parsed.as_str()).unwrap(), parsed);
        }

        #[test]
        fn cluster_round_trip(s in valid_cluster_strategy()) {
            let cluster = Cluster::from_str(&s).expect("valid-shaped cluster should parse");
            let formatted = cluster.to_string();
            prop_assert_eq!(&formatted, &s.to_ascii_uppercase());
            prop_assert_eq!(&Cluster::try_from(s.as_str()).unwrap(), &cluster);
            prop_assert_eq!(&Cluster::from_str(&formatted).unwrap(), &cluster);
            prop_assert_eq!(Cluster::from_str(&formatted.to_ascii_lowercase()).unwrap(), cluster);
        }

        #[test]
        fn arbitrary_strings_never_panic_icd11_code(s in ".*") {
            let _ = Icd11Code::from_str(&s);
        }

        #[test]
        fn arbitrary_strings_never_panic_extension_code(s in ".*") {
            let _ = ExtensionCode::from_str(&s);
        }

        #[test]
        fn arbitrary_strings_never_panic_cluster(s in ".*") {
            let _ = Cluster::from_str(&s);
        }
    }
}
