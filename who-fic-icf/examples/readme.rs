use std::str::FromStr;
use who_fic_icf::{Component, IcfCode, QualifiedIcfCode};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let code = IcfCode::from_str("b280")?;
    assert_eq!(code.component(), Component::BodyFunctions);
    assert_eq!(code.parent().ok_or("missing parent")?.as_str(), "b2");

    let qualified = QualifiedIcfCode::from_str("b280.2")?;
    assert_eq!(qualified.code(), &code);

    assert!(QualifiedIcfCode::from_str("e150.2").is_ok());
    assert!(QualifiedIcfCode::from_str("e150+2").is_ok());
    assert!(QualifiedIcfCode::from_str("b280+2").is_err());

    println!("ok");
    Ok(())
}
