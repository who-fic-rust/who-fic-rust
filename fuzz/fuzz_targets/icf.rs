#![no_main]

use libfuzzer_sys::fuzz_target;
use who_fic_icf::{IcfCode, QualifiedIcfCode};

mod round_trip;

fuzz_target!(|input: &str| {
    round_trip::check::<IcfCode>(input);
    round_trip::check::<QualifiedIcfCode>(input);
});
