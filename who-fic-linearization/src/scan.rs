//! A delimiter-aware, quote-aware scanner that splits one line of the WHO
//! Simplified Linearization Output format into fields.
//!
//! The file is tab-separated, but individual fields (notably `Title` and
//! `BrowserLink`) use Excel/CSV-style double-quoting with `""` for an
//! embedded quote. A generic CSV parser is the wrong tool here because a
//! comma inside a quoted field must *not* split a field, while a bare tab
//! outside quotes *must*. This module implements exactly that rule, and
//! nothing else: it does not know about the meaning of any column.

use std::borrow::Cow;

/// A problem found while scanning a line into tab-delimited fields.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ScanErrorKind {
    /// A quoted field's opening `"` was never matched by a closing `"`
    /// before the line ran out.
    UnterminatedQuote,
    /// Characters appeared between a quoted field's closing `"` and the
    /// next tab (or end of line).
    TrailingDataAfterQuotedField,
}

/// A scanned field and the rest of the line after its tab, or `None` for the
/// line's last field.
type Scanned<'a> = (Cow<'a, str>, Option<&'a str>);

/// Splits `line` into its tab-delimited fields, unescaping any quoted
/// fields along the way. An empty line yields a single empty field, mirroring
/// how an empty bare field is scanned. A field borrows from `line` unless it
/// holds an escaped quote.
pub(crate) fn fields(line: &str) -> impl Iterator<Item = Result<Cow<'_, str>, ScanErrorKind>> {
    let mut rest = Some(line);
    std::iter::from_fn(move || {
        let input = rest.take()?;
        let scanned = match input.strip_prefix('"') {
            Some(body) => scan_quoted_field(body),
            None => Ok(scan_bare_field(input)),
        };
        Some(scanned.map(|(field, after)| {
            rest = after;
            field
        }))
    })
}

/// Scans a bare (unquoted) field: everything up to the next tab or end of
/// input, verbatim.
fn scan_bare_field(input: &str) -> Scanned<'_> {
    match input.split_once('\t') {
        Some((field, rest)) => (Cow::Borrowed(field), Some(rest)),
        None => (Cow::Borrowed(input), None),
    }
}

/// Scans a quoted field whose opening `"` is already consumed: unescapes
/// `""` to `"`, and stops at the closing `"`, which must be immediately
/// followed by a tab or the end of input.
fn scan_quoted_field(body: &str) -> Result<Scanned<'_>, ScanErrorKind> {
    let mut unescaped = String::new();
    let mut remaining = body;
    loop {
        let (chunk, after) = remaining
            .split_once('"')
            .ok_or(ScanErrorKind::UnterminatedQuote)?;
        if let Some(next) = after.strip_prefix('"') {
            unescaped.push_str(chunk);
            unescaped.push('"');
            remaining = next;
            continue;
        }
        let rest = match after.strip_prefix('\t') {
            Some(rest) => Some(rest),
            None if after.is_empty() => None,
            None => return Err(ScanErrorKind::TrailingDataAfterQuotedField),
        };
        // Every escaped quote pushed one, so empty means there was none.
        let field = if unescaped.is_empty() {
            Cow::Borrowed(chunk)
        } else {
            unescaped.push_str(chunk);
            Cow::Owned(unescaped)
        };
        return Ok((field, rest));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn split_tab_csv_line(line: &str) -> Result<Vec<Cow<'_, str>>, ScanErrorKind> {
        fields(line).collect()
    }

    #[test]
    fn splits_bare_fields() {
        assert_eq!(
            split_tab_csv_line("a\tb\tc").unwrap(),
            vec!["a".to_string(), "b".to_string(), "c".to_string()]
        );
    }

    #[test]
    fn splits_empty_line_as_one_empty_field() {
        assert_eq!(split_tab_csv_line("").unwrap(), vec!["".to_string()]);
    }

    #[test]
    fn handles_empty_fields() {
        assert_eq!(
            split_tab_csv_line("a\t\tc").unwrap(),
            vec!["a".to_string(), "".to_string(), "c".to_string()]
        );
    }

    #[test]
    fn unescapes_quoted_field_with_embedded_quotes() {
        let line = "a\t\"=hyperlink(\"\"https://example\"\",\"\"browser\"\")\"\tc";
        let fields = split_tab_csv_line(line).unwrap();
        assert_eq!(
            fields,
            vec![
                "a".to_string(),
                "=hyperlink(\"https://example\",\"browser\")".to_string(),
                "c".to_string(),
            ]
        );
    }

    #[test]
    fn quoted_field_may_contain_a_tab() {
        let line = "a\t\"has\ta\ttab\"\tc";
        let fields = split_tab_csv_line(line).unwrap();
        assert_eq!(
            fields,
            vec!["a".to_string(), "has\ta\ttab".to_string(), "c".to_string()]
        );
    }

    #[test]
    fn unterminated_quote_is_an_error() {
        assert_eq!(
            split_tab_csv_line("a\t\"unterminated"),
            Err(ScanErrorKind::UnterminatedQuote)
        );
    }

    #[test]
    fn trailing_data_after_quoted_field_is_an_error() {
        assert_eq!(
            split_tab_csv_line("a\t\"quoted\"extra\tb"),
            Err(ScanErrorKind::TrailingDataAfterQuotedField)
        );
    }

    #[test]
    fn quotes_at_the_edges_of_a_quoted_field() {
        for (line, expected) in [
            ("\"\"", vec![""]),
            ("\"\"\"\"", vec!["\""]),
            ("\"\"\"a\"\"\"\tb", vec!["\"a\"", "b"]),
            ("\"é\"\tü\t", vec!["é", "ü", ""]),
            ("a\"b\tc", vec!["a\"b", "c"]),
        ] {
            assert_eq!(split_tab_csv_line(line).unwrap(), expected, "{line}");
        }
        for line in ["\"", "\"\"\"", "a\t\"b\"\""] {
            assert_eq!(
                split_tab_csv_line(line),
                Err(ScanErrorKind::UnterminatedQuote),
                "{line}"
            );
        }
    }

    #[test]
    fn only_a_field_with_escaped_quotes_is_copied() {
        let fields = split_tab_csv_line("a\t\"b\"\t\"c\"\"d\"").unwrap();
        let copied: Vec<bool> = fields.iter().map(|f| matches!(f, Cow::Owned(_))).collect();
        assert_eq!(copied, [false, false, true]);
    }

    proptest::proptest! {
        #[test]
        fn quoted_and_bare_fields_round_trip(
            fields in proptest::collection::vec("[a\"\té ]{0,6}", 1..6)
        ) {
            // Quote what must be quoted, and leave the rest bare.
            let line = fields
                .iter()
                .map(|field| {
                    if field.contains(['"', '\t']) {
                        format!("\"{}\"", field.replace('"', "\"\""))
                    } else {
                        field.clone()
                    }
                })
                .collect::<Vec<_>>()
                .join("\t");
            proptest::prop_assert_eq!(split_tab_csv_line(&line).unwrap(), fields);
        }
    }
}
