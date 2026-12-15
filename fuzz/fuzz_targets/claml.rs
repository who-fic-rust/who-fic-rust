#![no_main]

use libfuzzer_sys::fuzz_target;
use who_fic_claml::ClamlDocument;

fuzz_target!(|input: &[u8]| {
    let _ = ClamlDocument::from_reader(input);
    if let Ok(text) = std::str::from_utf8(input) {
        let xml = format!(
            r#"<ClaML><Class code="A00"><Rubric kind="preferred"><Label xml:lang="en">{text}</Label></Rubric></Class></ClaML>"#
        );
        if let Ok(doc) = xml.parse::<ClamlDocument>() {
            for class in doc.classes() {
                let _ = class.preferred_label("en");
            }
        }
    }
});
