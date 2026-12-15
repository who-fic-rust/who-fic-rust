use std::io::{BufRead, BufReader, Cursor, Read};

use crate::error::LinearizationError;
use crate::row::{self, Layout, LinearizationRow};

/// A byte-order mark, which WHO's export tool writes at the start of the
/// file.
const BOM: char = '\u{feff}';

/// Strips a leading UTF-8 byte-order mark, if present.
fn strip_bom(line: &str) -> &str {
    line.strip_prefix(BOM).unwrap_or(line)
}

/// A streaming row-by-row reader for WHO's Simplified Linearization Output
/// TSV export format.
///
/// `LinearizationReader` is an [`Iterator`] of
/// `Result<`[`LinearizationRow`]`, `[`LinearizationError`]`>`; it reads one
/// line at a time rather than buffering the whole file, so a multi-megabyte
/// MMS export does not need to fit in memory all at once.
///
/// The header line is read and consumed automatically by the first call to
/// [`next`](Iterator::next) (it is never yielded as a row). The reader
/// validates the 13 common columns and the optional six MMS columns
/// in order. An invalid header yields [`LinearizationError::InvalidHeader`]
/// and terminates the stream.
///
/// # Examples
///
/// ```
/// use who_fic_linearization::LinearizationReader;
///
/// let tsv = "\u{feff}Foundation URI\tLinearization (release) URI\tCode\tBlockId\tTitle\tClassKind\tDepthInKind\tIsResidual\tPrimaryLocation\tChapterNo\tBrowserLink\tisLeaf\tnoOfNonResidualChildren\tVersion:2026 Apr 15 - 14:33 UTC\nhttp://id.who.int/icd/entity/900000001\thttp://id.who.int/icd/release/11/beta/mms/900000001\t\t\t\"Example chapter\"\tchapter\t1\tFalse\tTrue\t01\t\"link\"\tFalse\t22\n";
/// let reader = LinearizationReader::from_str(tsv);
/// let rows: Vec<_> = reader.collect::<Result<_, _>>().unwrap();
/// assert_eq!(rows.len(), 1);
/// assert_eq!(rows[0].class_kind(), "chapter");
/// assert_eq!(rows[0].foundation_uri(), Some("http://id.who.int/icd/entity/900000001"));
/// ```
pub struct LinearizationReader<R> {
    reader: BufReader<R>,
    line_no: usize,
    layout: Option<Layout>,
    done: bool,
}

impl<R: Read> LinearizationReader<R> {
    /// Builds a reader from any [`Read`] source, e.g. an open [`std::fs::File`].
    ///
    /// # Examples
    ///
    /// ```
    /// use who_fic_linearization::LinearizationReader;
    /// use std::io::Cursor;
    ///
    /// let tsv = "Foundation URI\tLinearization (release) URI\tCode\tBlockId\tTitle\tClassKind\tDepthInKind\tIsResidual\tPrimaryLocation\tChapterNo\tBrowserLink\tisLeaf\tnoOfNonResidualChildren\tVersion:2026 Apr 15 - 14:33 UTC\n";
    /// let reader = LinearizationReader::from_reader(Cursor::new(tsv.as_bytes()));
    /// assert_eq!(reader.count(), 0);
    /// ```
    pub fn from_reader(inner: R) -> Self {
        Self {
            reader: BufReader::new(inner),
            line_no: 0,
            layout: None,
            done: false,
        }
    }

    /// Reads one line (without its trailing `\n`/`\r\n`), advancing
    /// `line_no`. Returns `Ok(None)` at end of input.
    fn read_line(&mut self) -> Result<Option<String>, LinearizationError> {
        let mut buf = String::new();
        let result = self.reader.read_line(&mut buf);
        if matches!(result, Ok(0)) {
            return Ok(None);
        }
        // LIN-2 counts the attempted line even when the read failed.
        self.line_no =
            self.line_no
                .checked_add(1)
                .ok_or(LinearizationError::LineNumberOverflow {
                    last_line: self.line_no,
                })?;
        result.map_err(|source| LinearizationError::Io {
            line: self.line_no,
            message: source.to_string(),
        })?;
        while buf.ends_with('\n') || buf.ends_with('\r') {
            buf.pop();
        }
        Ok(Some(buf))
    }
}

impl LinearizationReader<Cursor<Vec<u8>>> {
    /// Builds a reader over an in-memory string, e.g. a fixture in a test.
    ///
    /// # Examples
    ///
    /// ```
    /// use who_fic_linearization::LinearizationReader;
    ///
    /// let reader = LinearizationReader::from_str("Foundation URI\tLinearization (release) URI\tCode\tBlockId\tTitle\tClassKind\tDepthInKind\tIsResidual\tPrimaryLocation\tChapterNo\tBrowserLink\tisLeaf\tnoOfNonResidualChildren\tVersion:x\n");
    /// assert_eq!(reader.count(), 0);
    /// ```
    // Named to match `specs/who-fic-linearization.md`'s documented
    // constructor pair (`from_str`/`from_reader`). This is deliberately an
    // inherent method, not `std::str::FromStr`: construction here never
    // fails (parse errors surface lazily, per row, from the iterator), so
    // the trait's `Result`-returning signature does not fit.
    #[expect(
        clippy::should_implement_trait,
        reason = "infallible constructor for a lazy iterator"
    )]
    pub fn from_str(input: &str) -> Self {
        Self::from_reader(Cursor::new(input.as_bytes().to_vec()))
    }
}

impl<R: Read> Iterator for LinearizationReader<R> {
    type Item = Result<LinearizationRow, LinearizationError>;

    fn next(&mut self) -> Option<Self::Item> {
        if self.done {
            return None;
        }

        loop {
            let line = match self.read_line() {
                Ok(Some(line)) => line,
                Ok(None) => {
                    self.done = true;
                    return None;
                }
                Err(error) => {
                    self.done = true;
                    return Some(Err(error));
                }
            };
            let Some(layout) = self.layout else {
                let Some(layout) = Layout::detect(strip_bom(&line)) else {
                    self.done = true;
                    return Some(Err(LinearizationError::InvalidHeader {
                        line: self.line_no,
                    }));
                };
                self.layout = Some(layout);
                continue;
            };
            if !line.trim().is_empty() {
                return Some(row::parse_row(&line, layout, self.line_no));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ICF_HEADER: &str = "Foundation URI\tLinearization (release) URI\tCode\tBlockId\tTitle\tClassKind\tDepthInKind\tIsResidual\tPrimaryLocation\tChapterNo\tBrowserLink\tisLeaf\tnoOfNonResidualChildren\tVersion:2026 Apr 15 - 14:33 UTC\n";

    const MMS_HEADER: &str = "Foundation URI\tLinearization (release) URI\tCode\tBlockId\tTitle\tClassKind\tDepthInKind\tIsResidual\tPrimaryLocation\tChapterNo\tBrowserLink\tisLeaf\tnoOfNonResidualChildren\tPrimary tabulation\tGrouping1\tGrouping2\tGrouping3\tGrouping4\tGrouping5\tVersion:2026 Apr 15 - 14:33 UTC\n";

    #[test]
    fn empty_input_yields_no_rows() {
        let mut reader = LinearizationReader::from_str("");
        assert!(reader.next().is_none());
    }

    #[test]
    fn header_only_yields_no_rows() {
        let mut reader = LinearizationReader::from_str(ICF_HEADER);
        assert!(reader.next().is_none());
    }

    #[test]
    fn invalid_headers_stop_before_any_rows() {
        for header in [
            ICF_HEADER.replace("Code\tBlockId", "BlockId\tCode"),
            ICF_HEADER.replace("Title", "Code"),
            ICF_HEADER.replace("Code\t", ""),
            MMS_HEADER.replace("Grouping5", "Grouping6"),
            ICF_HEADER.replace("Code", "\"Code"),
        ] {
            let mut reader = LinearizationReader::from_str(&format!("{header}uri\turi\tb110"));
            assert_eq!(
                reader.next(),
                Some(Err(LinearizationError::InvalidHeader { line: 1 }))
            );
            assert!(reader.next().is_none());
        }
        let common = ICF_HEADER
            .split_once("\tVersion:")
            .unwrap()
            .0
            .replace("Code", "\"Code\"");
        let mut reader = LinearizationReader::from_str(&format!("{common}\nuri\turi\tb110"));
        assert_eq!(reader.next().unwrap().unwrap().code(), Some("b110"));
    }

    #[test]
    fn strips_bom_from_header() {
        let input = format!(
            "\u{feff}{ICF_HEADER}http://id.who.int/icd/entity/1\thttp://id.who.int/icd/release/11/beta/icf/1\tb110\t\t\"Title\"\tcategory\t1\tFalse\tTrue\t\t\"link\"\tTrue\t0\n"
        );
        let mut reader = LinearizationReader::from_str(&input);
        let row = reader.next().unwrap().unwrap();
        assert_eq!(row.code(), Some("b110"));
    }

    #[test]
    fn detects_mms_layout_and_parses_groupings() {
        let input = format!(
            "{MMS_HEADER}http://id.who.int/icd/entity/900000003\thttp://id.who.int/icd/release/11/beta/mms/900000003\t1A00\t\t\"- - - Example category\"\tcategory\t1\tFalse\tTrue\t01\t\"link\"\tTrue\t0\tTrue\tBlockL1-1A0\tBlockL2-1A0\t\t\t\n"
        );
        let mut reader = LinearizationReader::from_str(&input);
        let row = reader.next().unwrap().unwrap();
        assert_eq!(
            row.groupings(),
            &["BlockL1-1A0".to_string(), "BlockL2-1A0".to_string()]
        );
        assert_eq!(row.primary_tabulation(), Some(true));
    }

    #[test]
    fn detects_common_layout_without_groupings() {
        let input = format!(
            "{ICF_HEADER}http://id.who.int/icd/entity/1\thttp://id.who.int/icd/release/11/beta/icf/1\tb110\t\t\"Title\"\tcategory\t1\tFalse\tTrue\t\t\"link\"\tTrue\t0\n"
        );
        let mut reader = LinearizationReader::from_str(&input);
        let row = reader.next().unwrap().unwrap();
        assert!(row.groupings().is_empty());
        assert_eq!(row.primary_tabulation(), None);
    }

    #[test]
    fn line_numbers_are_1_based_and_count_the_header() {
        let input = format!(
            "{ICF_HEADER}http://id.who.int/icd/entity/1\thttp://id.who.int/icd/release/11/beta/icf/1\t\t\t\"Title\"\tcategory\tnot-a-number\tFalse\tTrue\t\t\"link\"\tTrue\t0\n"
        );
        let mut reader = LinearizationReader::from_str(&input);
        let err = reader.next().unwrap().unwrap_err();
        assert_eq!(err.line(), 2);
    }

    #[test]
    fn io_failure_reports_attempted_line_and_stops() {
        for (prefix, expected) in [
            (String::new(), 1usize),
            (ICF_HEADER.to_string(), 2),
            (format!("{ICF_HEADER}\n"), 3),
        ] {
            let bytes = prefix.bytes().chain([0xff]).collect::<Vec<_>>();
            let mut reader = LinearizationReader::from_reader(Cursor::new(bytes));
            assert!(
                matches!(reader.next(), Some(Err(LinearizationError::Io { line, .. })) if line == expected)
            );
            assert!(reader.next().is_none());
        }
    }

    #[test]
    fn last_representable_line_and_overflow() {
        let mut reader = LinearizationReader::from_str(&format!("{ICF_HEADER}row"));
        reader.line_no = usize::MAX - 1;
        let error = reader.next().unwrap().unwrap_err();
        assert_eq!(
            error,
            LinearizationError::LineNumberOverflow {
                last_line: usize::MAX
            }
        );
        assert_eq!(error.line(), usize::MAX);
        assert!(reader.next().is_none());
        let mut reader = LinearizationReader::from_str(ICF_HEADER);
        reader.line_no = usize::MAX - 1;
        assert!(reader.next().is_none());
        assert_eq!(reader.line_no, usize::MAX);
    }

    #[test]
    fn skips_blank_lines_between_rows() {
        let input = format!(
            "{ICF_HEADER}\nhttp://id.who.int/icd/entity/1\thttp://id.who.int/icd/release/11/beta/icf/1\tb110\t\t\"Title\"\tcategory\t1\tFalse\tTrue\t\t\"link\"\tTrue\t0\n\n"
        );
        let mut reader = LinearizationReader::from_str(&input);
        let row = reader.next().unwrap().unwrap();
        assert_eq!(row.code(), Some("b110"));
        assert!(reader.next().is_none());
    }
}
