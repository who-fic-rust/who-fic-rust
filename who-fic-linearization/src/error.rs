use std::fmt;

/// An error produced while reading or parsing a WHO Simplified Linearization
/// Output export.
///
/// Except for line-number overflow, every variant carries the 1-based line number of the offending line
/// (counting the header as line 1), so callers can point a user back at the
/// exact row in the source file that failed to parse.
///
/// This type is `#[non_exhaustive]`: new variants may be added in minor
/// releases as more malformed shapes are discovered in the wild.
///
/// # Examples
///
/// ```
/// use who_fic_linearization::{LinearizationError, LinearizationReader};
///
/// // An unterminated quoted `Title` field on line 2.
/// let input = "Foundation URI\tLinearization (release) URI\tCode\tBlockId\tTitle\tClassKind\tDepthInKind\tIsResidual\tPrimaryLocation\tChapterNo\tBrowserLink\tisLeaf\tnoOfNonResidualChildren\tVersion:2026 Apr 15 - 14:33 UTC\nhttp://id.who.int/icd/entity/1\thttp://id.who.int/icd/release/11/beta/icf/1\t\t\t\"Unterminated title\tcategory\t1\tFalse\tTrue\t\t\tTrue\t0\n";
/// let mut reader = LinearizationReader::from_str(input);
/// let result = reader.next().unwrap();
/// assert!(matches!(
///     result,
///     Err(LinearizationError::UnterminatedQuotedField { line: 2 })
/// ));
/// ```
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum LinearizationError {
    /// Reading the underlying stream failed (e.g. an I/O error, or bytes
    /// that were not valid UTF-8).
    Io {
        /// The 1-based line the reader was attempting to read when the
        /// error occurred.
        line: usize,
        /// A human-readable description of the underlying error.
        message: String,
    },
    /// A quoted field (`"..."`) was opened but its closing quote was never
    /// found before the line ended.
    UnterminatedQuotedField {
        /// The 1-based line number.
        line: usize,
    },
    /// Extra characters appeared between a quoted field's closing quote and
    /// the next tab delimiter (or the end of the line).
    TrailingDataAfterQuotedField {
        /// The 1-based line number.
        line: usize,
    },
    /// A field expected to hold `True`/`False` held something else.
    InvalidBoolean {
        /// The 1-based line number.
        line: usize,
        /// The name of the column that failed to parse.
        field: &'static str,
        /// The raw text that could not be parsed as a boolean.
        found: String,
    },
    /// A field expected to hold an unsigned integer held something else.
    InvalidInteger {
        /// The 1-based line number.
        line: usize,
        /// The name of the column that failed to parse.
        field: &'static str,
        /// The raw text that could not be parsed as an integer.
        found: String,
    },
    /// The next input line number cannot be represented.
    LineNumberOverflow {
        /// Last representable line before the failed increment.
        last_line: usize,
    },
    /// The header did not match either supported column layout.
    InvalidHeader {
        /// Physical line containing the invalid header.
        line: usize,
    },
    /// A line was longer than the reader accepts.
    LineTooLong {
        /// The 1-based line number.
        line: usize,
        /// The longest accepted line in bytes, without its line ending.
        limit: usize,
    },
}

impl LinearizationError {
    /// The 1-based line number of the row that caused this error.
    /// For a line-number overflow, returns the last representable line.
    ///
    /// # Examples
    ///
    /// ```
    /// use who_fic_linearization::LinearizationError;
    ///
    /// let error = LinearizationError::UnterminatedQuotedField { line: 42 };
    /// assert_eq!(error.line(), 42);
    /// ```
    pub fn line(&self) -> usize {
        match self {
            Self::LineNumberOverflow { last_line } => *last_line,
            Self::InvalidHeader { line }
            | Self::LineTooLong { line, .. }
            | Self::Io { line, .. }
            | Self::UnterminatedQuotedField { line }
            | Self::TrailingDataAfterQuotedField { line }
            | Self::InvalidBoolean { line, .. }
            | Self::InvalidInteger { line, .. } => *line,
        }
    }
}

impl fmt::Display for LinearizationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::LineNumberOverflow { .. } => f.write_str("cannot increment input line number"),
            Self::InvalidHeader { line } => write!(
                f,
                "line {line}: invalid linearization header or column order"
            ),
            Self::LineTooLong { line, limit } => {
                write!(f, "line {line}: longer than {limit} bytes")
            }
            Self::Io { line, message } => {
                write!(f, "line {line}: I/O error reading input: {message}")
            }
            Self::UnterminatedQuotedField { line } => {
                write!(f, "line {line}: unterminated quoted field")
            }
            Self::TrailingDataAfterQuotedField { line } => {
                write!(
                    f,
                    "line {line}: unexpected data after a quoted field's closing quote"
                )
            }
            Self::InvalidBoolean { line, field, found } => {
                write!(
                    f,
                    "line {line}: field {field:?} is not a valid boolean: {found:?}"
                )
            }
            Self::InvalidInteger { line, field, found } => {
                write!(
                    f,
                    "line {line}: field {field:?} is not a valid integer: {found:?}"
                )
            }
        }
    }
}

impl std::error::Error for LinearizationError {}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn displays_every_variant_and_reports_its_line() {
        let header = LinearizationError::InvalidHeader { line: 1 };
        assert_eq!(header.line(), 1);
        assert_eq!(
            header.to_string(),
            "line 1: invalid linearization header or column order"
        );
        let overflow = LinearizationError::LineNumberOverflow {
            last_line: usize::MAX,
        };
        assert_eq!(overflow.line(), usize::MAX);
        assert_eq!(overflow.to_string(), "cannot increment input line number");

        let cases = [
            (
                LinearizationError::Io {
                    line: 1,
                    message: "boom".into(),
                },
                "line 1: I/O error reading input: boom",
            ),
            (
                LinearizationError::UnterminatedQuotedField { line: 2 },
                "line 2: unterminated quoted field",
            ),
            (
                LinearizationError::TrailingDataAfterQuotedField { line: 3 },
                "line 3: unexpected data after a quoted field's closing quote",
            ),
            (
                LinearizationError::InvalidBoolean {
                    line: 4,
                    field: "f",
                    found: "x".into(),
                },
                "line 4: field \"f\" is not a valid boolean: \"x\"",
            ),
            (
                LinearizationError::InvalidInteger {
                    line: 5,
                    field: "n",
                    found: "y".into(),
                },
                "line 5: field \"n\" is not a valid integer: \"y\"",
            ),
            (
                LinearizationError::LineTooLong { line: 6, limit: 9 },
                "line 6: longer than 9 bytes",
            ),
        ];
        for (index, (error, text)) in cases.iter().enumerate() {
            assert_eq!(error.to_string(), *text);
            assert_eq!(error.line(), index + 1);
        }
    }
}
