use std::str::FromStr;
use who_fic_claml::ClamlDocument;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let xml = r#"
<ClaML version="2.0">
  <Class code="A00" kind="category">
    <SuperClass code="A00-A09"/>
    <Rubric kind="preferred">
      <Label xml:lang="en">Example category</Label>
    </Rubric>
  </Class>
</ClaML>
"#;

    let doc = ClamlDocument::from_str(xml)?;
    let class = doc.classes().first().ok_or("missing class")?;
    assert_eq!(class.code(), "A00");
    assert_eq!(class.preferred_label("en"), Some("Example category"));

    println!("ok");
    Ok(())
}
