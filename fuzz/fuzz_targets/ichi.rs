#![no_main]

use libfuzzer_sys::fuzz_target;
use who_fic_ichi::{Action, IchiCode, Means, Target};

mod round_trip;

fuzz_target!(|input: &str| {
    for canonical in [
        round_trip::check_code::<Action>(input).map(|v| v.to_string()),
        round_trip::check_code::<Means>(input).map(|v| v.to_string()),
        round_trip::check_code::<Target>(input).map(|v| v.to_string()),
    ]
    .into_iter()
    .flatten()
    {
        assert_eq!(canonical, canonical.to_ascii_uppercase());
    }
    if let Some(code) = round_trip::check_code::<IchiCode>(input) {
        let lower = input.to_ascii_lowercase();
        assert_eq!(lower.parse::<IchiCode>().ok().as_ref(), Some(&code));
        let rebuilt = IchiCode::from_parts(
            code.target().clone(),
            code.action().clone(),
            code.means().clone(),
        );
        assert_eq!(rebuilt, code);
    }
});
