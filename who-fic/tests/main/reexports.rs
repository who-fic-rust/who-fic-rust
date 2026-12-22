//! Each feature's module resolves through the wrapper.

use who_fic::{Classification, FicError};

#[test]
fn core_types_are_always_available() {
    assert_eq!("icf".parse::<Classification>(), Ok(Classification::Icf));
    assert_eq!(FicError::Empty.to_string(), "empty input");
}

#[test]
#[cfg(feature = "icd")]
fn icd() {
    assert!("8B20".parse::<who_fic::icd::icd11::Icd11Code>().is_ok());
    let error = ""
        .parse::<who_fic::icd::icd10::Icd10Code>()
        .map_err(FicError::from);
    assert_eq!(error, Err(FicError::Empty));
}

#[test]
#[cfg(feature = "icf")]
fn icf() {
    assert!("b280".parse::<who_fic::icf::IcfCode>().is_ok());
}

#[test]
#[cfg(feature = "ichi")]
fn ichi() {
    assert!("KAB.DB.AD".parse::<who_fic::ichi::IchiCode>().is_ok());
}

#[test]
#[cfg(feature = "claml")]
fn claml() {
    let _ = std::any::type_name::<who_fic::claml::ClamlDocument>();
}

#[test]
#[cfg(feature = "linearization")]
fn linearization() {
    let _ = std::any::type_name::<who_fic::linearization::LinearizationRow>();
}

#[test]
#[cfg(feature = "icd-api")]
fn icd_api() {
    let _ = std::any::type_name::<who_fic::icd_api::IcdApiError>();
}

#[test]
#[cfg(feature = "fake")]
fn fake() {
    assert!(who_fic::fake::Fake::from_seed(1).icf().is_ok());
}

#[test]
#[cfg(feature = "cli")]
fn cli() {
    let _ = std::any::type_name::<who_fic::cli::Cli>();
}
