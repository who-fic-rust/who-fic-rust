#![no_main]

use libfuzzer_sys::fuzz_target;
use who_fic_icd::icd11::{Cluster, ExtensionCode, Icd11Code};

mod round_trip;

fuzz_target!(|input: &str| {
    round_trip::check::<Cluster>(input);
    round_trip::check::<ExtensionCode>(input);
    round_trip::check::<Icd11Code>(input);
});
