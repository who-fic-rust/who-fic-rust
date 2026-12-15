#[cfg(all(feature = "icd", feature = "icf", feature = "ichi"))]
fn run() -> Result<(), Box<dyn std::error::Error>> {
    use std::str::FromStr;

    let code = who_fic::icd::icd11::Icd11Code::from_str("8B20")?;
    assert_eq!(code.as_str(), "8B20");

    let code = who_fic::icf::IcfCode::from_str("b280")?;
    assert_eq!(code.component(), who_fic::icf::Component::BodyFunctions);

    let code = who_fic::ichi::IchiCode::from_str("KAB.DB.AD")?;
    assert_eq!(code.target().as_str(), "KAB");

    println!("ok");
    Ok(())
}

#[cfg(not(all(feature = "icd", feature = "icf", feature = "ichi")))]
fn run() -> Result<(), Box<dyn std::error::Error>> {
    Ok(())
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    run()
}
