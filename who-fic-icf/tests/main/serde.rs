//! `serde` round-trip tests. The whole file is a no-op when the `serde`
//! feature is disabled.
#![cfg(feature = "serde")]

use std::str::FromStr;
use who_fic_icf::{
    ActivitiesQualifiers, BodyStructureQualifiers, Component, IcfCode, Level, QualifiedIcfCode,
    Qualifier, QualifierPayload, StructureLocation, StructureNature,
};

#[test]
fn icf_code_serializes_as_canonical_string() {
    let code = IcfCode::from_str("b280").unwrap();
    let json = serde_json::to_string(&code).unwrap();
    assert_eq!(json, "\"b280\"");
}

#[test]
fn icf_code_round_trips_through_json() {
    for s in ["b2", "b280", "b2801", "b28010", "s730", "e150"] {
        let code = IcfCode::from_str(s).unwrap();
        let json = serde_json::to_string(&code).unwrap();
        let back: IcfCode = serde_json::from_str(&json).unwrap();
        assert_eq!(code, back);
    }
}

#[test]
fn icf_code_deserialize_rejects_invalid() {
    let result: Result<IcfCode, _> = serde_json::from_str("\"x280\"");
    assert!(result.is_err());
}

#[test]
fn qualified_icf_code_serializes_as_canonical_string() {
    let code = QualifiedIcfCode::from_str("b280.2").unwrap();
    let json = serde_json::to_string(&code).unwrap();
    assert_eq!(json, "\"b280.2\"");
}

#[test]
fn qualified_icf_code_round_trips_through_json() {
    for s in [
        "b280.2", "s730.312", "s730.357", "d450.12", "e150+2", "e150.2",
    ] {
        let code = QualifiedIcfCode::from_str(s).unwrap();
        let json = serde_json::to_string(&code).unwrap();
        let back: QualifiedIcfCode = serde_json::from_str(&json).unwrap();
        assert_eq!(code, back);
    }
}

#[test]
fn qualified_icf_code_deserialize_rejects_invalid() {
    let result: Result<QualifiedIcfCode, _> = serde_json::from_str("\"b280+2\"");
    assert!(result.is_err());
}

#[test]
fn component_qualifier_level_round_trip_through_json() {
    let component = Component::EnvironmentalFactors;
    let json = serde_json::to_string(&component).unwrap();
    let back: Component = serde_json::from_str(&json).unwrap();
    assert_eq!(component, back);

    let qualifier = Qualifier::Moderate;
    let json = serde_json::to_string(&qualifier).unwrap();
    let back: Qualifier = serde_json::from_str(&json).unwrap();
    assert_eq!(qualifier, back);

    let level = Level::ThirdLevel;
    let json = serde_json::to_string(&level).unwrap();
    let back: Level = serde_json::from_str(&json).unwrap();
    assert_eq!(level, back);

    let nature = StructureNature::Discontinuity;
    let json = serde_json::to_string(&nature).unwrap();
    let back: StructureNature = serde_json::from_str(&json).unwrap();
    assert_eq!(nature, back);

    let location = StructureLocation::Distal;
    let json = serde_json::to_string(&location).unwrap();
    let back: StructureLocation = serde_json::from_str(&json).unwrap();
    assert_eq!(location, back);
}

#[test]
fn qualifier_payload_round_trips_across_all_components() {
    for raw in [
        "b280.2",
        "s730.3",
        "s730.35",
        "s730.357",
        "d450.1",
        "d450.12",
        "d450.123",
        "d450.1234",
        "e150.2",
        "e150+2",
    ] {
        let qualified = QualifiedIcfCode::from_str(raw).unwrap();
        let payload = qualified.qualifiers();
        let json = serde_json::to_string(&payload).unwrap();
        let back: QualifierPayload = serde_json::from_str(&json).unwrap();
        assert_eq!(back, payload);
    }
}

#[test]
fn qualifier_structs_reject_non_front_filled_gaps_on_deserialize() {
    let bad_structure: Result<BodyStructureQualifiers, _> =
        serde_json::from_str(r#"{"extent":"Mild","nature":null,"location":"Left"}"#);
    assert!(bad_structure.is_err());

    for bad_json in [
        r#"{"performance":"Mild","capacity":null,"position_3":"Severe","position_4":null}"#,
        r#"{"performance":"Mild","capacity":"Moderate","position_3":null,"position_4":"Complete"}"#,
        r#"{"performance":"Mild","capacity":null,"position_3":null,"position_4":"Complete"}"#,
    ] {
        let bad_activities: Result<ActivitiesQualifiers, _> = serde_json::from_str(bad_json);
        assert!(bad_activities.is_err(), "expected {bad_json} to fail");
    }
}

#[cfg(feature = "linearization")]
#[test]
fn icf_class_entry_round_trips_through_json() {
    use who_fic_icf::linearization::{IcfClassEntry, IcfLinearizationIndex};
    use who_fic_linearization::LinearizationReader;

    let tsv = "Foundation URI\tLinearization (release) URI\tCode\tBlockId\tTitle\tClassKind\tDepthInKind\tIsResidual\tPrimaryLocation\tChapterNo\tBrowserLink\tisLeaf\tnoOfNonResidualChildren\n\
               \thttp://id.who.int/icd/release/11/beta/icf/1\tb110\t\t\"Example functions\"\tcategory\t2\tFalse\tTrue\t\t\tTrue\t0\n";
    let index = IcfLinearizationIndex::from_rows(LinearizationReader::from_str(tsv)).unwrap();
    let entry = index.get(&IcfCode::from_str("b110").unwrap()).unwrap();
    let json = serde_json::to_string(entry).unwrap();
    let back: IcfClassEntry = serde_json::from_str(&json).unwrap();
    assert_eq!(&back, entry);
}
