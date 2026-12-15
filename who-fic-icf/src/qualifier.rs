use crate::IcfParseError;
use std::fmt;
use std::str::FromStr;

/// A single ICF qualifier digit: the WHO "generic scale" used to record
/// the extent of a problem (or, on the environmental-factors component,
/// the extent of a barrier or facilitator).
///
/// | Digit | Meaning |
/// |---|---|
/// | 0 | `No` — NO problem (none, absent, negligible) |
/// | 1 | `Mild` — MILD problem |
/// | 2 | `Moderate` — MODERATE problem |
/// | 3 | `Severe` — SEVERE problem |
/// | 4 | `Complete` — COMPLETE problem |
/// | 8 | `NotSpecified` — not specified |
/// | 9 | `NotApplicable` — not applicable |
///
/// Digits 5–7 are not part of the scale and are rejected.
///
/// Variants are declared in ascending digit order, so the derived
/// [`Ord`] matches numeric qualifier order (`No < Mild < ... < NotSpecified
/// < NotApplicable`).
///
/// # Examples
///
/// ```
/// use who_fic_icf::Qualifier;
///
/// let q: Qualifier = "2".parse().unwrap();
/// assert_eq!(q, Qualifier::Moderate);
/// assert_eq!(q.as_digit(), 2);
/// assert_eq!(q.to_string(), "2");
/// assert!("5".parse::<Qualifier>().is_err());
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Qualifier {
    /// Digit `0`: no problem.
    No,
    /// Digit `1`: mild problem.
    Mild,
    /// Digit `2`: moderate problem.
    Moderate,
    /// Digit `3`: severe problem.
    Severe,
    /// Digit `4`: complete problem.
    Complete,
    /// Digit `8`: not specified.
    NotSpecified,
    /// Digit `9`: not applicable.
    NotApplicable,
}

impl Qualifier {
    /// The digit this qualifier is written as in a code.
    ///
    /// # Examples
    ///
    /// ```
    /// use who_fic_icf::Qualifier;
    ///
    /// assert_eq!(Qualifier::Complete.as_digit(), 4);
    /// assert_eq!(Qualifier::NotApplicable.as_digit(), 9);
    /// ```
    pub fn as_digit(&self) -> u8 {
        match self {
            Qualifier::No => 0,
            Qualifier::Mild => 1,
            Qualifier::Moderate => 2,
            Qualifier::Severe => 3,
            Qualifier::Complete => 4,
            Qualifier::NotSpecified => 8,
            Qualifier::NotApplicable => 9,
        }
    }
}

impl fmt::Display for Qualifier {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.as_digit())
    }
}

impl TryFrom<char> for Qualifier {
    type Error = IcfParseError;

    /// Parses a single qualifier digit.
    ///
    /// # Examples
    ///
    /// ```
    /// use who_fic_icf::Qualifier;
    ///
    /// assert_eq!(Qualifier::try_from('0').unwrap(), Qualifier::No);
    /// assert!(Qualifier::try_from('5').is_err());
    /// ```
    fn try_from(c: char) -> Result<Self, Self::Error> {
        match c {
            '0' => Ok(Qualifier::No),
            '1' => Ok(Qualifier::Mild),
            '2' => Ok(Qualifier::Moderate),
            '3' => Ok(Qualifier::Severe),
            '4' => Ok(Qualifier::Complete),
            '8' => Ok(Qualifier::NotSpecified),
            '9' => Ok(Qualifier::NotApplicable),
            _ => Err(IcfParseError::InvalidCharacter {
                position: 0,
                found: c,
            }),
        }
    }
}

impl FromStr for Qualifier {
    type Err = IcfParseError;

    /// Parses a single-digit qualifier string.
    ///
    /// # Examples
    ///
    /// ```
    /// use std::str::FromStr;
    /// use who_fic_icf::Qualifier;
    ///
    /// assert_eq!(Qualifier::from_str("9").unwrap(), Qualifier::NotApplicable);
    /// ```
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut chars = s.chars();
        let c = chars.next().ok_or(IcfParseError::Empty)?;
        if chars.next().is_some() {
            return Err(IcfParseError::InvalidLength {
                expected: "1 digit",
                found: s.chars().count(),
            });
        }
        Qualifier::try_from(c)
    }
}

impl TryFrom<&str> for Qualifier {
    type Error = IcfParseError;

    /// Parses a single-digit qualifier string. See `Qualifier::from_str`.
    ///
    /// # Examples
    ///
    /// ```
    /// use who_fic_icf::Qualifier;
    ///
    /// assert_eq!(Qualifier::try_from("1").unwrap(), Qualifier::Mild);
    /// ```
    fn try_from(s: &str) -> Result<Self, Self::Error> {
        s.parse()
    }
}

// Keep the two directions of each digit mapping together.
macro_rules! structure_scale {
    ($(#[$meta:meta])* $name:ident { $($digit:literal => $variant:ident),+ $(,)? }) => {
        $(#[$meta])*
        #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
        #[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
        pub enum $name {
            $(#[doc = concat!("Digit `", stringify!($digit), "`.")]
              $variant,)+
        }

        impl $name {
            /// The numeric digit used in a qualified body structure code.
            ///
            /// ```
            #[doc = concat!("use who_fic_icf::", stringify!($name), ";")]
            #[doc = concat!("let value = ", stringify!($name), "::try_from('0').unwrap();")]
            /// assert_eq!(value.as_digit(), 0);
            /// ```
            pub fn as_digit(&self) -> u8 {
                match self {
                    $(Self::$variant => $digit,)+
                }
            }
        }

        impl TryFrom<char> for $name {
            type Error = IcfParseError;

            fn try_from(found: char) -> Result<Self, Self::Error> {
                match found.to_digit(10) {
                    $(Some($digit) => Ok(Self::$variant),)+
                    _ => Err(IcfParseError::InvalidCharacter { position: 0, found }),
                }
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                self.as_digit().fmt(f)
            }
        }

        impl FromStr for $name {
            type Err = IcfParseError;

            /// Parses a single-digit qualifier string.
            fn from_str(s: &str) -> Result<Self, Self::Err> {
                let mut chars = s.chars();
                let c = chars.next().ok_or(IcfParseError::Empty)?;
                if chars.next().is_some() {
                    return Err(IcfParseError::InvalidLength {
                        expected: "1 digit",
                        found: s.chars().count(),
                    });
                }
                Self::try_from(c)
            }
        }

        impl TryFrom<&str> for $name {
            type Error = IcfParseError;

            /// Parses a single-digit qualifier string. See `from_str`.
            fn try_from(s: &str) -> Result<Self, Self::Error> {
                s.parse()
            }
        }
    };
}

structure_scale! {
    /// Nature of the change, the second body structure qualifier.
    ///
    /// ```
    /// use who_fic_icf::StructureNature;
    /// assert_eq!(StructureNature::try_from('5').unwrap(), StructureNature::Discontinuity);
    /// assert_eq!("5".parse::<StructureNature>().unwrap(), StructureNature::Discontinuity);
    /// assert_eq!(StructureNature::Discontinuity.as_digit(), 5);
    /// ```
    StructureNature {
        0 => NoChange, 1 => TotalAbsence, 2 => PartialAbsence, 3 => AdditionalPart,
        4 => AberrantDimensions, 5 => Discontinuity, 6 => DeviatingPosition,
        7 => QualitativeChange, 8 => NotSpecified, 9 => NotApplicable,
    }
}

structure_scale! {
    /// Location of the change, the third body structure qualifier.
    ///
    /// ```
    /// use who_fic_icf::StructureLocation;
    /// assert_eq!(StructureLocation::try_from('7').unwrap(), StructureLocation::Distal);
    /// assert_eq!(StructureLocation::try_from("7").unwrap(), StructureLocation::Distal);
    /// assert_eq!(StructureLocation::Distal.as_digit(), 7);
    /// ```
    StructureLocation {
        0 => MultipleRegions, 1 => Right, 2 => Left, 3 => BothSides, 4 => Front,
        5 => Back, 6 => Proximal, 7 => Distal, 8 => NotSpecified, 9 => NotApplicable,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn accepts_all_valid_digits() {
        let expected = [
            ('0', Qualifier::No),
            ('1', Qualifier::Mild),
            ('2', Qualifier::Moderate),
            ('3', Qualifier::Severe),
            ('4', Qualifier::Complete),
            ('8', Qualifier::NotSpecified),
            ('9', Qualifier::NotApplicable),
        ];
        for (digit, q) in expected {
            assert_eq!(Qualifier::try_from(digit).unwrap(), q);
            assert_eq!(u32::from(q.as_digit()), digit.to_digit(10).unwrap());
            assert_eq!(q.to_string(), digit.to_string());
        }
    }

    #[test]
    fn rejects_invalid_digits() {
        for digit in ['5', '6', '7'] {
            assert_eq!(
                Qualifier::try_from(digit),
                Err(IcfParseError::InvalidCharacter {
                    position: 0,
                    found: digit
                })
            );
        }
    }

    #[test]
    fn rejects_non_digit() {
        assert!(Qualifier::try_from('a').is_err());
    }

    #[test]
    fn rejects_empty_and_multi_char() {
        assert_eq!(Qualifier::from_str(""), Err(IcfParseError::Empty));
        assert!(matches!(
            Qualifier::from_str("12"),
            Err(IcfParseError::InvalidLength { .. })
        ));
        assert_eq!(Qualifier::from_str("2"), Ok(Qualifier::Moderate));
        assert_eq!(Qualifier::try_from("1"), Ok(Qualifier::Mild));
    }

    #[test]
    fn ordering_matches_digit_order() {
        assert!(Qualifier::No < Qualifier::Mild);
        assert!(Qualifier::Complete < Qualifier::NotSpecified);
        assert!(Qualifier::NotSpecified < Qualifier::NotApplicable);
    }

    #[test]
    fn structure_nature_and_location_round_trip_all_digits_and_reject_invalid() {
        let natures = [
            StructureNature::NoChange,
            StructureNature::TotalAbsence,
            StructureNature::PartialAbsence,
            StructureNature::AdditionalPart,
            StructureNature::AberrantDimensions,
            StructureNature::Discontinuity,
            StructureNature::DeviatingPosition,
            StructureNature::QualitativeChange,
            StructureNature::NotSpecified,
            StructureNature::NotApplicable,
        ];
        for (i, expected) in natures.iter().enumerate() {
            let s = i.to_string();
            let c = s.chars().next().unwrap();
            assert_eq!(StructureNature::try_from(c).unwrap(), *expected);
            assert_eq!(StructureNature::from_str(&s).unwrap(), *expected);
            assert_eq!(StructureNature::try_from(s.as_str()).unwrap(), *expected);
            assert_eq!(usize::from(expected.as_digit()), i);
            assert_eq!(expected.to_string(), s);
        }
        assert!(StructureNature::NoChange < StructureNature::NotApplicable);
        assert_eq!(StructureNature::from_str(""), Err(IcfParseError::Empty));
        assert_eq!(
            StructureNature::from_str("12"),
            Err(IcfParseError::InvalidLength {
                expected: "1 digit",
                found: 2,
            })
        );
        assert_eq!(
            StructureNature::from_str("x"),
            Err(IcfParseError::InvalidCharacter {
                position: 0,
                found: 'x',
            })
        );

        let locations = [
            StructureLocation::MultipleRegions,
            StructureLocation::Right,
            StructureLocation::Left,
            StructureLocation::BothSides,
            StructureLocation::Front,
            StructureLocation::Back,
            StructureLocation::Proximal,
            StructureLocation::Distal,
            StructureLocation::NotSpecified,
            StructureLocation::NotApplicable,
        ];
        for (i, expected) in locations.iter().enumerate() {
            let s = i.to_string();
            let c = s.chars().next().unwrap();
            assert_eq!(StructureLocation::try_from(c).unwrap(), *expected);
            assert_eq!(StructureLocation::from_str(&s).unwrap(), *expected);
            assert_eq!(StructureLocation::try_from(s.as_str()).unwrap(), *expected);
            assert_eq!(usize::from(expected.as_digit()), i);
            assert_eq!(expected.to_string(), s);
        }
        assert!(StructureLocation::MultipleRegions < StructureLocation::NotApplicable);
        assert_eq!(StructureLocation::from_str(""), Err(IcfParseError::Empty));
        assert_eq!(
            StructureLocation::from_str("12"),
            Err(IcfParseError::InvalidLength {
                expected: "1 digit",
                found: 2,
            })
        );
        assert_eq!(
            StructureLocation::from_str("x"),
            Err(IcfParseError::InvalidCharacter {
                position: 0,
                found: 'x',
            })
        );
    }
}
