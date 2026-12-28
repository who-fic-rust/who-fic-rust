#![no_main]

use libfuzzer_sys::fuzz_target;
use who_fic_icd::icd10::{Icd10Chapter, Icd10Code};

mod round_trip;

fn expected_chapter(category: &str) -> Option<Icd10Chapter> {
    let mut chars = category.chars();
    let letter = chars.next()?;
    let digits = chars.as_str().parse::<u8>().ok()?;
    match (letter, digits) {
        ('A' | 'B', 0..=99) => Some(Icd10Chapter::I),
        ('C', 0..=99) | ('D', 0..=48) => Some(Icd10Chapter::II),
        ('D', 50..=89) => Some(Icd10Chapter::III),
        ('E', 0..=90) => Some(Icd10Chapter::IV),
        ('F', 0..=99) => Some(Icd10Chapter::V),
        ('G', 0..=99) => Some(Icd10Chapter::VI),
        ('H', 0..=59) => Some(Icd10Chapter::VII),
        ('H', 60..=95) => Some(Icd10Chapter::VIII),
        ('I', 0..=99) => Some(Icd10Chapter::IX),
        ('J', 0..=99) => Some(Icd10Chapter::X),
        ('K', 0..=93) => Some(Icd10Chapter::XI),
        ('L', 0..=99) => Some(Icd10Chapter::XII),
        ('M', 0..=99) => Some(Icd10Chapter::XIII),
        ('N', 0..=99) => Some(Icd10Chapter::XIV),
        ('O', 0..=99) => Some(Icd10Chapter::XV),
        ('P', 0..=96) => Some(Icd10Chapter::XVI),
        ('Q', 0..=99) => Some(Icd10Chapter::XVII),
        ('R', 0..=99) => Some(Icd10Chapter::XVIII),
        ('S', 0..=99) | ('T', 0..=98) => Some(Icd10Chapter::XIX),
        ('V', 1..=99) | ('W' | 'X', 0..=99) | ('Y', 0..=98) => Some(Icd10Chapter::XX),
        ('Z', 0..=99) => Some(Icd10Chapter::XXI),
        ('U', 0..=99) => Some(Icd10Chapter::XXII),
        _ => None,
    }
}

fuzz_target!(|input: &str| {
    if let Some(code) = round_trip::check_code::<Icd10Code>(input) {
        let lower = input.to_ascii_lowercase();
        assert_eq!(lower.parse::<Icd10Code>().ok().as_ref(), Some(&code));
        assert_eq!(code.as_str(), code.as_str().to_ascii_uppercase());
        let chapter = code.chapter();
        assert_eq!(chapter, expected_chapter(code.category()));
        assert_eq!(
            code.category()
                .parse::<Icd10Code>()
                .expect("category is a valid code")
                .chapter(),
            chapter
        );
    }
});
