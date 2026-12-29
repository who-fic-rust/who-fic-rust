#![no_main]

use libfuzzer_sys::fuzz_target;
use who_fic_claml::ClamlDocument;
use who_fic_icd::icd10::claml::Icd10ClamlIndex;

fn check_doc(doc: &ClamlDocument) {
    if let Ok(index) = Icd10ClamlIndex::from_document(doc) {
        for entry in &index {
            assert!(index.contains(entry.code()));
        }
    }
    let _ = Icd10ClamlIndex::from_document_in_language(doc, "fr");
    for class in doc.classes() {
        let _ = class.preferred_label("en");
    }
}

fuzz_target!(|input: &[u8]| {
    if let Ok(doc) = ClamlDocument::from_reader(input) {
        check_doc(&doc);
    }
    if let Ok(text) = std::str::from_utf8(input) {
        let xml = format!(
            r#"<ClaML><Class code="A00"><Rubric kind="preferred"><Label xml:lang="en">{text}</Label></Rubric></Class></ClaML>"#
        );
        let label = xml.parse::<ClamlDocument>();
        // With no opening delimiter the input cannot change either wrapper.
        if !text.contains('<') {
            let skipped = format!("<ClaML><Other>{text}</Other></ClaML>");
            assert_eq!(label.is_ok(), skipped.parse::<ClamlDocument>().is_ok());
        }
        if let Ok(doc) = label {
            check_doc(&doc);
        }
    }
});
