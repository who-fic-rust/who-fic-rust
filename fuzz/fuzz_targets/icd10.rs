#![no_main]

use libfuzzer_sys::fuzz_target;
use who_fic_icd::icd10::Icd10Code;

mod round_trip;

fuzz_target!(|input: &str| {
    if let Some(code) = round_trip::check_code::<Icd10Code>(input) {
        let lower = input.to_ascii_lowercase();
        assert_eq!(lower.parse::<Icd10Code>().ok().as_ref(), Some(&code));
        assert_eq!(code.as_str(), code.as_str().to_ascii_uppercase());
        let _ = code.chapter();
    }
});
