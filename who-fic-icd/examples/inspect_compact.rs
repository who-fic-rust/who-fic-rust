//! Inspect a trusted ClaML export for possible compact ICD-10 subcategories.
//! Only aggregate counts and the caller's edition label leave the process.

use std::collections::BTreeSet;
use std::io::{self, Write};
use who_fic_claml::{ClamlDocument, ClamlError};
use who_fic_icd::icd10::Icd10Code;

#[derive(Debug, Default, PartialEq, Eq)]
struct Counts {
    dotted: u64,
    candidates: u64,
    linked: u64,
}

fn increment(value: &mut u64, error: &'static str) -> Result<(), &'static str> {
    *value = value.checked_add(1).ok_or(error)?;
    Ok(())
}

fn inspect(doc: &ClamlDocument) -> Result<Counts, &'static str> {
    let categories = doc.classes().iter().filter(|c| c.kind() == "category");
    // Index raw spellings first because a parent can follow its children.
    let parents: BTreeSet<_> = categories
        .clone()
        .map(|c| c.code())
        .filter(|code| code.len() == 3 && code.parse::<Icd10Code>().is_ok())
        .collect();
    let mut counts = Counts::default();
    for class in categories {
        let raw = class.code();
        if let Ok(code) = raw.parse::<Icd10Code>() {
            if code.subdivision().is_some() {
                increment(&mut counts.dotted, "cannot increment dotted count")?;
            }
            continue;
        }
        let Some((prefix, suffix)) = raw.split_at_checked(3) else {
            continue;
        };
        if !(1..=2).contains(&suffix.len())
            || !suffix.bytes().all(|b| b.is_ascii_alphanumeric())
            || prefix.parse::<Icd10Code>().is_err()
        {
            continue;
        }
        increment(&mut counts.candidates, "cannot increment candidate count")?;
        if parents.contains(prefix) && class.super_classes().iter().any(|id| id == prefix) {
            increment(&mut counts.linked, "cannot increment linked count")?;
        }
    }
    Ok(counts)
}

fn read_document(input: impl io::Read) -> Result<ClamlDocument, String> {
    // The underlying parser may include raw tag names in its errors.
    ClamlDocument::from_reader(input).map_err(|error| match error {
        ClamlError::Xml { position, .. } => format!("cannot read XML at byte {position}"),
        _ => "invalid ClaML document".to_owned(),
    })
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args_os().skip(1);
    let edition = args
        .next()
        .and_then(|s| s.into_string().ok())
        .filter(|s| !s.trim().is_empty() && args.next().is_none())
        .ok_or("usage: inspect_compact EDITION < export.xml")?;
    let doc = read_document(io::stdin().lock())?;
    let Counts {
        dotted,
        candidates,
        linked,
    } = inspect(&doc)?;
    writeln!(
        io::stdout().lock(),
        "edition={edition:?} dotted={dotted} compact_candidates={candidates} with_direct_parent={linked}"
    )?;
    Ok(())
}

#[test]
fn parser_errors_do_not_echo_input() {
    let error =
        read_document(b"<ClaML><PrivateReference></WrongTag></ClaML>".as_slice()).unwrap_err();
    assert!(
        error
            .strip_prefix("cannot read XML at byte ")
            .unwrap()
            .parse::<u64>()
            .is_ok()
    );
    assert_eq!(
        read_document(b"<Unexpected/>".as_slice()).unwrap_err(),
        "invalid ClaML document"
    );
}

#[test]
fn increment_preserves_the_last_exact_count_on_overflow() {
    let mut count = u64::MAX - 1;
    increment(&mut count, "candidate count").unwrap();
    assert_eq!(count, u64::MAX);
    assert_eq!(
        increment(&mut count, "candidate count"),
        Err("candidate count")
    );
    assert_eq!(count, u64::MAX);
}

#[test]
fn counts_direct_evidence_once_without_assuming_a_mapping() {
    let doc = r#"<ClaML>
        <Class kind="category" code="A000"><SuperClass code="A00"/><SuperClass code="A00"/></Class>
        <Class kind="category" code="A00.0"/>
        <Class kind="category" code="A00"/>
        <Class kind="category" code="A001A"><SuperClass code="A001A"/></Class>
        <Class kind="category" code="a002"><SuperClass code="A00"/></Class>
        <Class kind="category" code="B003"><SuperClass code="B00"/></Class>
        <Class kind="block" code="B00"/>
        <Class kind="morphology" code="M1234"/>
        <Class kind="category" code="A00-A09"/>
        <Class kind="category" code="A00!"/>
    </ClaML>"#
        .parse()
        .unwrap();
    assert_eq!(
        inspect(&doc).unwrap(),
        Counts {
            dotted: 1,
            candidates: 4,
            linked: 1
        }
    );
    assert_eq!(
        inspect(&ClamlDocument::default()).unwrap(),
        Counts::default()
    );
}
