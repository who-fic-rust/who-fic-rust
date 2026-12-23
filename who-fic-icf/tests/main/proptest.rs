//! Property tests: parse -> format -> parse round trips, and panic-safety
//! of the parsers on arbitrary input.

use proptest::prelude::*;
use std::str::FromStr;
use who_fic_icf::{IcfCode, QualifiedIcfCode};

/// A valid component letter.
fn component_letter() -> impl Strategy<Value = char> {
    prop_oneof![Just('b'), Just('s'), Just('d'), Just('e')]
}

/// A valid digit count for an `IcfCode`.
fn digit_count() -> impl Strategy<Value = usize> {
    prop_oneof![Just(1usize), Just(3), Just(4), Just(5)]
}

fn digits_strategy(count: usize) -> impl Strategy<Value = String> {
    proptest::collection::vec(b'0'..=b'9', count)
        .prop_map(|bytes| bytes.into_iter().map(char::from).collect())
}

fn maybe_uppercase(s: String, upper: bool) -> String {
    if upper { s.to_ascii_uppercase() } else { s }
}

fn valid_icf_code_string() -> impl Strategy<Value = String> {
    (component_letter(), digit_count(), any::<bool>()).prop_flat_map(|(c, n, upper)| {
        digits_strategy(n).prop_map(move |digits| maybe_uppercase(format!("{c}{digits}"), upper))
    })
}

fn valid_qualifier_digit() -> impl Strategy<Value = char> {
    prop_oneof![
        Just('0'),
        Just('1'),
        Just('2'),
        Just('3'),
        Just('4'),
        Just('8'),
        Just('9'),
    ]
}

/// A valid `QualifiedIcfCode` string, built per-component so the qualifier
/// arity, separator, and variable stem digit count always match.
fn valid_qualified_icf_code_string() -> impl Strategy<Value = String> {
    (digit_count(), any::<bool>()).prop_flat_map(|(n, upper)| {
        prop_oneof![
            // b: 1 qualifier digit, '.'
            (digits_strategy(n), valid_qualifier_digit())
                .prop_map(move |(digits, q)| maybe_uppercase(format!("b{digits}.{q}"), upper)),
            // s: 1-3 qualifier digits, '.' (first digit valid qualifier, rest 0-9)
            (
                digits_strategy(n),
                valid_qualifier_digit(),
                (0..=2usize).prop_flat_map(digits_strategy),
            )
                .prop_map(move |(digits, q0, rest)| maybe_uppercase(
                    format!("s{digits}.{q0}{rest}"),
                    upper,
                )),
            // d: 1-4 qualifier digits, '.'
            (
                digits_strategy(n),
                (1..=4usize).prop_flat_map(|q_len| proptest::collection::vec(
                    valid_qualifier_digit(),
                    q_len
                )),
            )
                .prop_map(move |(digits, qs)| maybe_uppercase(
                    format!("d{digits}.{}", qs.into_iter().collect::<String>()),
                    upper,
                )),
            // e: 1 qualifier digit, '.' or '+'
            (
                digits_strategy(n),
                valid_qualifier_digit(),
                prop_oneof![Just('.'), Just('+')],
            )
                .prop_map(move |(digits, q, sep)| maybe_uppercase(
                    format!("e{digits}{sep}{q}"),
                    upper,
                )),
        ]
    })
}

proptest! {
    #[test]
    fn icf_code_round_trips(s in valid_icf_code_string()) {
        let code = IcfCode::from_str(&s).unwrap();
        let formatted = code.to_string();
        prop_assert_eq!(&formatted, &s.to_ascii_lowercase());
        prop_assert_eq!(code.as_ref(), formatted.as_str());
        let reparsed = IcfCode::from_str(&formatted).unwrap();
        prop_assert_eq!(code, reparsed);
    }

    #[test]
    fn qualified_icf_code_round_trips(s in valid_qualified_icf_code_string()) {
        let code = QualifiedIcfCode::from_str(&s).unwrap();
        let formatted = code.to_string();
        prop_assert_eq!(&formatted, &s.to_ascii_lowercase());
        prop_assert_eq!(code.as_ref(), formatted.as_str());
        let reparsed = QualifiedIcfCode::from_str(&formatted).unwrap();
        prop_assert_eq!(code, reparsed);
    }

    #[test]
    fn icf_code_parser_never_panics(s in ".*") {
        let _ = IcfCode::from_str(&s);
    }

    #[test]
    fn qualified_icf_code_parser_never_panics(s in ".*") {
        let _ = QualifiedIcfCode::from_str(&s);
    }

    #[test]
    fn parent_is_monotone_in_level(s in valid_icf_code_string()) {
        let code = IcfCode::from_str(&s).unwrap();
        let digit_count = code.as_str().chars().skip(1).count();
        match code.parent() {
            Some(parent) => {
                let parent_digit_count = parent.as_str().chars().skip(1).count();
                prop_assert!(parent_digit_count < digit_count);
            }
            None => {
                // Only chapters (1 digit) have no parent.
                prop_assert_eq!(digit_count, 1);
            }
        }
    }

    #[test]
    fn ancestors_terminate_at_chapter_in_strictly_descending_levels(s in valid_icf_code_string()) {
        let code = IcfCode::from_str(&s).unwrap();
        let ancestors: Vec<IcfCode> = code.ancestors().collect();
        for ancestor in &ancestors {
            prop_assert!(ancestor.is_ancestor_of(&code));
            prop_assert!(code.is_descendant_of(ancestor));
            prop_assert!(ancestor.level() < code.level());
        }
        if let Some(last) = ancestors.last() {
            prop_assert_eq!(last, &code.chapter());
        } else {
            prop_assert_eq!(code.parent(), None);
        }
    }

    /// `is_ancestor_of` compares prefixes; `ancestors` walks `parent`.
    #[test]
    fn is_ancestor_of_agrees_with_ancestors(
        a in "[bs](1|12[01]|12[01]0|12[01]0[01])",
        b in "[bs](1|12[01]|12[01]0|12[01]0[01])",
    ) {
        let a = IcfCode::from_str(&a).unwrap();
        let b = IcfCode::from_str(&b).unwrap();
        let walked = b.ancestors().any(|ancestor| ancestor == a);
        prop_assert_eq!(a.is_ancestor_of(&b), walked);
        prop_assert_eq!(b.is_descendant_of(&a), walked);
    }
}
