#![no_main]

use libfuzzer_sys::fuzz_target;
use who_fic_icf::{IcfCode, QualifiedIcfCode};

mod round_trip;

fuzz_target!(|input: &str| {
    if let Some(code) = round_trip::check_code::<IcfCode>(input) {
        let upper = input.to_ascii_uppercase();
        assert_eq!(upper.parse::<IcfCode>().ok().as_ref(), Some(&code));
        assert_eq!(code.as_str(), code.as_str().to_ascii_lowercase());
        assert!(!code.is_ancestor_of(&code));
        if let Some(parent) = code.parent() {
            assert!(parent.is_ancestor_of(&code));
            assert!(code.is_descendant_of(&parent));
        }
    }
    if let Some(qualified) = round_trip::check_code::<QualifiedIcfCode>(input) {
        let upper = input.to_ascii_uppercase();
        assert_eq!(
            upper.parse::<QualifiedIcfCode>().ok().as_ref(),
            Some(&qualified)
        );
        assert_eq!(
            qualified.code().as_str().parse::<IcfCode>().ok().as_ref(),
            Some(qualified.code())
        );
    }
});
