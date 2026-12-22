use who_fic_core::{Classification, ParseClassificationError};

fn main() -> Result<(), ParseClassificationError> {
    let classification: Classification = "icd-11".parse()?;
    assert_eq!(classification.as_str(), "ICD-11");
    Ok(())
}
