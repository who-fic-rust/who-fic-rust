//! Parse error type for ICHI codes, and the [`Axis`] discriminant used to
//! report which of the three ICHI axes a parse failure came from.

use std::fmt;

/// Identifies one of the three ICHI axes: [`Target`](crate::Target),
/// [`Action`](crate::Action), or [`Means`](crate::Means).
///
/// Used by [`IchiParseError`] to report which axis of a dotted
/// `TARGET.ACTION.MEANS` code failed to parse.
///
/// # Examples
///
/// ```
/// use who_fic_ichi::Axis;
///
/// assert_eq!(Axis::Target.to_string(), "target");
/// assert_ne!(Axis::Action, Axis::Means);
/// ```
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Axis {
    /// The [`Target`](crate::Target) axis: the entity on which the action is
    /// carried out.
    Target,
    /// The [`Action`](crate::Action) axis: the deed done by the actor to the
    /// target.
    Action,
    /// The [`Means`](crate::Means) axis: the processes and methods by which
    /// the action is carried out.
    Means,
}

impl Axis {
    /// Lowercase axis name (`"target"`, `"action"`, or `"means"`).
    ///
    /// # Examples
    ///
    /// ```
    /// use who_fic_ichi::Axis;
    ///
    /// assert_eq!(Axis::Target.as_str(), "target");
    /// assert_eq!(Axis::Action.as_ref(), "action");
    /// assert_eq!(Axis::Means.to_string(), "means");
    /// ```
    pub fn as_str(&self) -> &'static str {
        match self {
            Axis::Target => "target",
            Axis::Action => "action",
            Axis::Means => "means",
        }
    }
}

impl AsRef<str> for Axis {
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl fmt::Display for Axis {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Error produced when parsing an ICHI [`Target`](crate::Target),
/// [`Action`](crate::Action), [`Means`](crate::Means), or composed
/// [`IchiCode`](crate::IchiCode) fails.
///
/// Follows the shared error shape used across the `who-fic` crates (empty
/// input / invalid length / invalid character / invalid structure), with an
/// additional `axis` field on every variant identifying which of the three
/// ICHI axes the failure belongs to, when known.
///
/// `axis` is `Some(_)` whenever the failure occurred while validating a
/// specific `TARGET`, `ACTION`, or `MEANS` segment (whether that segment was
/// parsed standalone or as part of a dotted [`IchiCode`](crate::IchiCode)).
/// It is `None` for failures that concern the composed code's overall
/// structure before any individual segment is examined (an empty whole
/// input, or the wrong number of dot-separated segments).
///
/// # Examples
///
/// ```
/// use who_fic_ichi::{Axis, IchiCode, IchiParseError};
///
/// let err: IchiParseError = "KA.DB.AD".parse::<IchiCode>().unwrap_err();
/// assert_eq!(
///     err,
///     IchiParseError::InvalidLength { expected: "3", found: 2, axis: Some(Axis::Target) }
/// );
/// assert!(err.to_string().contains("target"));
/// ```
#[non_exhaustive]
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IchiParseError {
    /// The input was empty.
    Empty {
        /// The axis being parsed, if the empty input is a single segment of
        /// a larger dotted code; `None` if the whole code input was empty.
        axis: Option<Axis>,
    },
    /// The input (or one of its dot-separated segments) had the wrong
    /// number of characters.
    InvalidLength {
        /// A human-readable description of the expected length, e.g. `"3"`.
        expected: &'static str,
        /// The number of characters actually found.
        found: usize,
        /// The axis whose segment had the wrong length, if known.
        axis: Option<Axis>,
    },
    /// A character outside the allowed alphabet (`[A-Za-z0-9]`) was found.
    InvalidCharacter {
        /// The zero-based character position within the failing axis
        /// segment (not the whole dotted code).
        position: usize,
        /// The offending character.
        found: char,
        /// The axis whose segment contained the invalid character, if
        /// known.
        axis: Option<Axis>,
    },
    /// The overall dotted-code structure was invalid (wrong separators,
    /// wrong number of segments) independent of any single segment's
    /// content.
    InvalidStructure {
        /// A human-readable explanation.
        reason: &'static str,
        /// The axis this structural problem pertains to, if known.
        axis: Option<Axis>,
    },
}

impl IchiParseError {
    /// Returns the axis whose segment caused this error, or `None` if the
    /// failure applied to the whole input.
    ///
    /// # Examples
    ///
    /// ```
    /// use who_fic_ichi::{Axis, IchiCode};
    ///
    /// let axis_err = "KAB.D.AD".parse::<IchiCode>().unwrap_err();
    /// assert_eq!(axis_err.axis(), Some(Axis::Action));
    ///
    /// let whole_err = "".parse::<IchiCode>().unwrap_err();
    /// assert_eq!(whole_err.axis(), None);
    /// ```
    pub fn axis(&self) -> Option<Axis> {
        match self {
            Self::Empty { axis }
            | Self::InvalidLength { axis, .. }
            | Self::InvalidCharacter { axis, .. }
            | Self::InvalidStructure { axis, .. } => *axis,
        }
    }
}

impl fmt::Display for IchiParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            IchiParseError::Empty { axis: Some(axis) } => {
                write!(f, "empty input for {axis} axis")
            }
            IchiParseError::Empty { axis: None } => write!(f, "empty input"),
            IchiParseError::InvalidLength {
                expected,
                found,
                axis: Some(axis),
            } => write!(
                f,
                "invalid length for {axis} axis: expected {expected} character(s), found {found}"
            ),
            IchiParseError::InvalidLength {
                expected,
                found,
                axis: None,
            } => write!(
                f,
                "invalid length: expected {expected} character(s), found {found}"
            ),
            IchiParseError::InvalidCharacter {
                position,
                found,
                axis: Some(axis),
            } => write!(
                f,
                "invalid character {found:?} at position {position} in {axis} axis"
            ),
            IchiParseError::InvalidCharacter {
                position,
                found,
                axis: None,
            } => write!(f, "invalid character {found:?} at position {position}"),
            IchiParseError::InvalidStructure {
                reason,
                axis: Some(axis),
            } => write!(f, "invalid structure in {axis} axis: {reason}"),
            IchiParseError::InvalidStructure { reason, axis: None } => {
                write!(f, "invalid structure: {reason}")
            }
        }
    }
}

impl std::error::Error for IchiParseError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn displays_every_axis_and_variant() {
        assert_eq!(Axis::Target.as_str(), "target");
        assert_eq!(Axis::Action.as_ref(), "action");
        assert_eq!(Axis::Means.as_str(), "means");
        assert_eq!(Axis::Target.to_string(), "target");
        assert_eq!(Axis::Action.to_string(), "action");
        assert_eq!(Axis::Means.to_string(), "means");
        assert!(Axis::Target < Axis::Action);
        assert!(Axis::Action < Axis::Means);
        let a = Some(Axis::Action);
        let cases = [
            (
                IchiParseError::Empty { axis: a },
                "empty input for action axis",
                a,
            ),
            (IchiParseError::Empty { axis: None }, "empty input", None),
            (
                IchiParseError::InvalidLength {
                    expected: "3",
                    found: 1,
                    axis: a,
                },
                "invalid length for action axis: expected 3 character(s), found 1",
                a,
            ),
            (
                IchiParseError::InvalidLength {
                    expected: "3",
                    found: 1,
                    axis: None,
                },
                "invalid length: expected 3 character(s), found 1",
                None,
            ),
            (
                IchiParseError::InvalidCharacter {
                    position: 2,
                    found: 'q',
                    axis: a,
                },
                "invalid character 'q' at position 2 in action axis",
                a,
            ),
            (
                IchiParseError::InvalidCharacter {
                    position: 2,
                    found: 'q',
                    axis: None,
                },
                "invalid character 'q' at position 2",
                None,
            ),
            (
                IchiParseError::InvalidStructure {
                    reason: "bad",
                    axis: a,
                },
                "invalid structure in action axis: bad",
                a,
            ),
            (
                IchiParseError::InvalidStructure {
                    reason: "bad",
                    axis: None,
                },
                "invalid structure: bad",
                None,
            ),
        ];
        for (error, text, expected_axis) in cases {
            assert_eq!(error.to_string(), text);
            assert_eq!(error.axis(), expected_axis);
        }
    }
}
