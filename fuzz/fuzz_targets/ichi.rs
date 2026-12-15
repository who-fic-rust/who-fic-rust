#![no_main]

use libfuzzer_sys::fuzz_target;
use who_fic_ichi::{Action, IchiCode, Means, Target};

mod round_trip;

fuzz_target!(|input: &str| {
    round_trip::check::<Action>(input);
    round_trip::check::<IchiCode>(input);
    round_trip::check::<Means>(input);
    round_trip::check::<Target>(input);
});
