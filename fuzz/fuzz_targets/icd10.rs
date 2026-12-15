#![no_main]

use libfuzzer_sys::fuzz_target;
use who_fic_icd::icd10::Icd10Code;

mod round_trip;

fuzz_target!(|input: &str| {
    round_trip::check::<Icd10Code>(input);
});
