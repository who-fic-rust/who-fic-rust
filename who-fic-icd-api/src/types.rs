//! Response types returned by [`crate::IcdApiClient`].
//!
//! Modeled fields follow WHO's OpenAPI v2 schemas and JSON-LD names.
//! Unknown fields are ignored. See `specs/who-fic-icd-api.md`.

use serde::Deserialize;
use std::collections::HashMap;

fn nullable_list<'de, D, T>(deserializer: D) -> Result<Vec<T>, D::Error>
where
    D: serde::Deserializer<'de>,
    T: Deserialize<'de>,
{
    Ok(Option::<Vec<T>>::deserialize(deserializer)?.unwrap_or_else(Vec::new))
}

fn nullable_text<'de, D>(deserializer: D) -> Result<String, D::Error>
where
    D: serde::Deserializer<'de>,
{
    // API-6: WHO marks `@value` as nullable. Null and absent both mean no text.
    Ok(Option::<String>::deserialize(deserializer)?.unwrap_or_else(String::new))
}

fn finite_score<'de, D>(deserializer: D) -> Result<Option<f64>, D::Error>
where
    D: serde::Deserializer<'de>,
{
    match Option::<f64>::deserialize(deserializer)? {
        // RCA-FLT-2: float values crossing the deserialization boundary must be finite.
        Some(score) if !score.is_finite() => Err(serde::de::Error::custom(
            "search result score must be finite",
        )),
        other => Ok(other),
    }
}

/// A JSON-LD language-tagged string, e.g. `{"@language": "en", "@value":
/// "Example category"}` — the shape WHO uses for `Entity::title` and
/// `Entity::definition`.
///
/// ```
/// use who_fic_icd_api::LangString;
///
/// let json = r#"{"@language": "en", "@value": "Example category"}"#;
/// let title: LangString = serde_json::from_str(json).unwrap();
/// assert_eq!(title.language.as_deref(), Some("en"));
/// assert_eq!(title.value, "Example category");
/// ```
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct LangString {
    /// The BCP 47 language tag, e.g. `"en"`. Optional: absent rather than
    /// failing deserialization if WHO ever omits it.
    #[serde(rename = "@language", default)]
    pub language: Option<String>,
    /// The text value. Empty when WHO sends none (absent or null).
    #[serde(rename = "@value", default, deserialize_with = "nullable_text")]
    pub value: String,
}

/// Which residual category of an ICD-11 linearization entity to fetch with
/// [`crate::IcdApiClient::linearization_residual_entity`].
///
/// ```
/// use who_fic_icd_api::Residual;
///
/// assert_eq!(Residual::Other.as_str(), "other");
/// assert_eq!(Residual::Unspecified.as_str(), "unspecified");
/// ```
#[non_exhaustive]
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Residual {
    /// The "other specified" category.
    Other,
    /// The "unspecified" category.
    Unspecified,
}

impl Residual {
    /// The last segment of the category's WHO URI.
    ///
    /// ```
    /// use who_fic_icd_api::Residual;
    ///
    /// assert_eq!(Residual::Other.as_str(), "other");
    /// ```
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Other => "other",
            Self::Unspecified => "unspecified",
        }
    }
}

/// An ICD-11 Foundation or linearization entity, as returned by
/// [`crate::IcdApiClient::entity`] and [`crate::IcdApiClient::linearization_entity`].
///
/// Field shape per WHO's documented ICD Schema (`specs/who-fic-icd-api.md`):
/// `@id`, `title`, optional `definition`, `parent`/`child` URI lists,
/// optional `browserUrl`, and an optional `code` (present on linearization
/// entities, absent on pure Foundation entities).
///
/// ```
/// use who_fic_icd_api::Entity;
///
/// let json = r#"{
///     "@id": "http://id.who.int/icd/entity/900000003",
///     "title": {"@language": "en", "@value": "Example"},
///     "parent": [],
///     "child": []
/// }"#;
/// let entity: Entity = serde_json::from_str(json).unwrap();
/// assert_eq!(entity.id, "http://id.who.int/icd/entity/900000003");
/// assert_eq!(entity.title.value, "Example");
/// assert!(entity.code.is_none());
/// ```
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct Entity {
    /// The entity's URI, e.g. `"http://id.who.int/icd/entity/900000003"`.
    #[serde(rename = "@id")]
    pub id: String,
    /// The entity's title.
    pub title: LangString,
    /// The entity's definition, if WHO has published one.
    #[serde(default)]
    pub definition: Option<LangString>,
    /// URIs of this entity's parent(s).
    #[serde(default, deserialize_with = "nullable_list")]
    pub parent: Vec<String>,
    /// URIs of this entity's children.
    #[serde(default, deserialize_with = "nullable_list")]
    pub child: Vec<String>,
    /// A URL to view this entity in WHO's ICD-11 browser, if present.
    #[serde(rename = "browserUrl", default)]
    pub browser_url: Option<String>,
    /// The classification code, present on linearization entities and
    /// absent on pure Foundation entities.
    #[serde(default)]
    pub code: Option<String>,
}

/// An ICD-10 category, as returned by [`crate::IcdApiClient::icd10_category`].
///
/// ICD-10 has at most one parent URI.
///
/// ```
/// use who_fic_icd_api::Icd10Entity;
/// let json = r#"{"title":{"@value":"Example"},"parent":"urn:example:parent","child":null}"#;
/// let entity: Icd10Entity = serde_json::from_str(json).unwrap();
/// assert_eq!(entity.parent.as_deref(), Some("urn:example:parent"));
/// assert!(entity.child.is_empty());
/// ```
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct Icd10Entity {
    /// JSON-LD identifier, when supplied.
    #[serde(rename = "@id")]
    pub id: Option<String>,
    /// Category title.
    pub title: LangString,
    /// Optional category definition.
    pub definition: Option<LangString>,
    /// The parent URI, if any.
    pub parent: Option<String>,
    /// Child URIs in response order.
    #[serde(default, deserialize_with = "nullable_list")]
    pub child: Vec<String>,
    /// Link to the category in the browser.
    #[serde(rename = "browserUrl")]
    pub browser_url: Option<String>,
    /// Category code, if supplied.
    pub code: Option<String>,
}

/// The result of resolving a classification code via
/// [`crate::IcdApiClient::code_info`].
///
/// Beyond the fixed fields (`@id`, `code`, `stemId`, `stemCode`), WHO's
/// postcoordination axis names (`laterality`, `specificAnatomy`, ...) are
/// open-ended — defined per classification, not a fixed set — so they are
/// captured in [`CodeInfo::axes`], a map from axis name to its list of
/// value URIs, rather than as named struct fields.
///
/// Implements [`serde::Deserialize`] via a hand-written impl (see the
/// `impl` block in the crate source) that extracts the known fixed fields
/// first and folds additional non-JSON-LD arrays of strings into `axes`;
/// non-array extra fields are ignored rather than causing a parse failure.
///
/// ```
/// use who_fic_icd_api::CodeInfo;
///
/// let json = r#"{
///     "@id": "http://id.who.int/icd/release/11/2024-01/mms/900000003",
///     "code": "1A00",
///     "laterality": ["http://id.who.int/icd/entity/123"]
/// }"#;
/// let info: CodeInfo = serde_json::from_str(json).unwrap();
/// assert_eq!(info.code, "1A00");
/// assert_eq!(info.axes.get("laterality").unwrap().len(), 1);
/// ```
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CodeInfo {
    /// JSON-LD URI of the resolved entity, when supplied.
    pub id: Option<String>,
    /// The code that was looked up, echoed back by WHO.
    pub code: String,
    /// The URI of the stem entity, if this code is part of a cluster.
    /// Absent for a bare, non-clustered code, where `id` already is the
    /// stem entity.
    pub stem_id: Option<String>,
    /// The stem portion of `code`, if this code is part of a cluster.
    pub stem_code: Option<String>,
    /// The simpler code WHO gives for this code combination, if there is one.
    pub simplified_code: Option<String>,
    /// The stem of [`CodeInfo::simplified_code`], if WHO included one.
    pub simplified_stem_code: Option<String>,
    /// Postcoordination axis name (e.g. `"laterality"`, `"specificAnatomy"`)
    /// to its list of value-entity URIs, for every axis WHO included in the
    /// response beyond the fixed fields above.
    pub axes: HashMap<String, Vec<String>>,
}

impl<'de> Deserialize<'de> for CodeInfo {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        #[derive(Deserialize)]
        #[serde(rename_all = "camelCase")]
        struct Response {
            #[serde(rename = "@id")]
            id: Option<String>,
            code: String,
            stem_id: Option<String>,
            stem_code: Option<String>,
            simplified_code: Option<String>,
            simplified_stem_code: Option<String>,
            #[serde(flatten)]
            extra: HashMap<String, serde_json::Value>,
        }
        let response = Response::deserialize(deserializer)?;
        let mut axes = HashMap::new();
        for (key, value) in response.extra {
            if value.is_array() && !key.starts_with('@') {
                let values = serde_json::from_value(value).map_err(serde::de::Error::custom)?;
                axes.insert(key, values);
            }
        }
        Ok(CodeInfo {
            id: response.id,
            code: response.code,
            stem_id: response.stem_id,
            stem_code: response.stem_code,
            simplified_code: response.simplified_code,
            simplified_stem_code: response.simplified_stem_code,
            axes,
        })
    }
}

/// One entity in a [`SearchResults::destination_entities`] list.
///
/// The OpenAPI schema calls this type `ISimpleEntity`.
///
/// ```
/// use who_fic_icd_api::SearchResultEntity;
/// let hit: SearchResultEntity = serde_json::from_str(r#"{"id":null}"#).unwrap();
/// assert!(hit.id.is_none());
/// ```
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct SearchResultEntity {
    /// The matched entity's URI.
    #[serde(alias = "@id")]
    pub id: Option<String>,
    /// The classification code, on linearization search results. Foundation
    /// entities have none.
    #[serde(rename = "theCode", default)]
    pub the_code: Option<String>,
    /// The matched entity's title, which WHO may include inline HTML
    /// highlighting markup around the matched term(s) in (e.g.
    /// `<em class='found'>Example category</em>`) — passed through verbatim.
    #[serde(default)]
    pub title: Option<String>,
    /// A finite relevance score, if WHO included one.
    #[serde(default, deserialize_with = "finite_score")]
    pub score: Option<f64>,
    /// The URI of the stem entity, for postcoordinatable results.
    #[serde(rename = "stemId", default)]
    pub stem_id: Option<String>,
    /// The chapter number of the matched entity, if present.
    #[serde(default)]
    pub chapter: Option<String>,
}

/// A word suggestion from either search endpoint.
///
/// ```
/// use who_fic_icd_api::GuessWord;
/// let word: GuessWord = serde_json::from_str(r#"{"label":"sample","dontChangeResult":true}"#).unwrap();
/// assert_eq!(word.label.as_deref(), Some("sample"));
/// assert!(word.dont_change_result);
/// ```
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub struct GuessWord {
    /// Suggested text, if supplied.
    pub label: Option<String>,
    /// The service's `dontChangeResult` flag.
    #[serde(rename = "dontChangeResult", default)]
    pub dont_change_result: bool,
}

/// The result of a search, as returned by
/// [`crate::IcdApiClient::entity_search`] and [`crate::IcdApiClient::search`].
///
/// Check [`SearchResults::error`] before consuming matches.
///
/// ```
/// use who_fic_icd_api::SearchResults;
///
/// let json = r#"{
///     "destinationEntities": [
///         {"id": "http://id.who.int/icd/entity/900000003", "title": "Example"}
///     ]
/// }"#;
/// let results: SearchResults = serde_json::from_str(json).unwrap();
/// assert_eq!(results.destination_entities.len(), 1);
/// ```
#[non_exhaustive]
#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct SearchResults {
    /// Whether WHO's search endpoint reported an error condition inline
    /// (distinct from an HTTP-level error, which surfaces as
    /// [`crate::IcdApiError::Status`]).
    #[serde(default)]
    pub error: bool,
    /// A human-readable error message, if `error` is `true`.
    #[serde(rename = "errorMessage", default)]
    pub error_message: Option<String>,
    /// The words WHO's search parsed out of the query, if included.
    #[serde(default, deserialize_with = "nullable_list")]
    pub words: Vec<GuessWord>,
    /// The matched entities.
    #[serde(
        rename = "destinationEntities",
        default,
        deserialize_with = "nullable_list"
    )]
    pub destination_entities: Vec<SearchResultEntity>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde::de::{self, Deserializer, Visitor};
    use std::fmt;

    #[derive(Clone, Copy)]
    struct SomeF64(f64);

    #[derive(Debug)]
    struct TestDeError(String);

    impl fmt::Display for TestDeError {
        fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
            f.write_str(&self.0)
        }
    }

    impl std::error::Error for TestDeError {}

    impl de::Error for TestDeError {
        fn custom<T: fmt::Display>(msg: T) -> Self {
            Self(msg.to_string())
        }
    }

    impl<'de> Deserializer<'de> for SomeF64 {
        type Error = TestDeError;

        fn deserialize_any<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Self::Error> {
            visitor.visit_f64(self.0)
        }

        fn deserialize_option<V: Visitor<'de>>(self, visitor: V) -> Result<V::Value, Self::Error> {
            visitor.visit_some(self)
        }

        serde::forward_to_deserialize_any! {
            bool i8 i16 i32 i64 i128 u8 u16 u32 u64 u128 f32 f64 char str string
            bytes byte_buf unit unit_struct newtype_struct seq tuple tuple_struct
            map struct enum identifier ignored_any
        }
    }

    #[test]
    fn search_result_score_accepts_absent_null_and_finite_numbers() {
        let absent: SearchResultEntity = serde_json::from_str("{}").unwrap();
        assert!(absent.score.is_none());

        let null: SearchResultEntity = serde_json::from_str(r#"{"score":null}"#).unwrap();
        assert!(null.score.is_none());

        for (raw, expected) in [
            ("0.0", 0.0_f64),
            ("-0.0", -0.0_f64),
            ("12.5", 12.5_f64),
            ("-3.25", -3.25_f64),
            ("0.12345678901234561", 0.12345678901234561_f64),
            ("1.7976931348623157e308", f64::MAX),
        ] {
            let json = format!(r#"{{"score":{raw}}}"#);
            let hit: SearchResultEntity = serde_json::from_str(&json).unwrap();
            assert!(
                hit.score.is_some_and(|s| s.to_bits() == expected.to_bits()),
                "failed for {raw}: got {:?}, expected {expected:?}",
                hit.score
            );
        }
    }

    #[test]
    fn search_result_score_rejects_overflowing_and_non_numeric_json() {
        for json in [
            r#"{"score":1e400}"#,
            r#"{"score":-1e400}"#,
            r#"{"score":"NaN"}"#,
        ] {
            assert!(
                serde_json::from_str::<SearchResultEntity>(json).is_err(),
                "expected {json} to fail decoding"
            );
        }
    }

    #[test]
    fn finite_score_rejects_non_finite_floats() {
        let ok = finite_score(SomeF64(1.5_f64)).unwrap();
        assert!(ok.is_some_and(|s| s.total_cmp(&1.5_f64).is_eq()));

        for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
            let err = finite_score(SomeF64(bad)).unwrap_err();
            assert!(err.to_string().contains("finite"));
        }
    }

    #[test]
    fn code_info_ignores_json_ld_metadata_arrays_and_scalars() {
        let info: CodeInfo = serde_json::from_str(
            r#"{
                "@context": ["urn:example:ctx"],
                "code": "1A00",
                "scalarExtra": "ignored",
                "laterality": ["urn:example:left"]
            }"#,
        )
        .unwrap();
        assert_eq!(info, info.clone());
        assert!(!info.axes.contains_key("@context"));
        assert!(!info.axes.contains_key("scalarExtra"));
        assert_eq!(info.axes.get("laterality").unwrap(), &["urn:example:left"]);

        let bad: Result<CodeInfo, _> =
            serde_json::from_str(r#"{"code":"1A00","laterality":[123]}"#);
        assert!(bad.is_err());
        assert!(serde_json::from_str::<CodeInfo>(r#"{"code":null}"#).is_err());
    }

    #[test]
    fn code_info_exposes_simplified_codes() {
        let info: CodeInfo = serde_json::from_str(
            r#"{"code":"1A00&XK9J","simplifiedCode":"1A01","simplifiedStemCode":"1A0"}"#,
        )
        .unwrap();
        assert_eq!(info.simplified_code.as_deref(), Some("1A01"));
        assert_eq!(info.simplified_stem_code.as_deref(), Some("1A0"));
        for json in [
            r#"{"code":"1A00"}"#,
            r#"{"code":"1A00","simplifiedCode":null,"simplifiedStemCode":null}"#,
        ] {
            let info: CodeInfo = serde_json::from_str(json).unwrap();
            assert_eq!(info.simplified_code, None);
            assert_eq!(info.simplified_stem_code, None);
            assert!(info.axes.is_empty());
        }
    }

    #[test]
    fn null_text_is_empty_and_keeps_the_rest_of_the_entity() {
        let entity: Entity = serde_json::from_str(
            r#"{"@id":"urn:example:1","title":{"@value":"Example"},
                "definition":{"@language":"en","@value":null}}"#,
        )
        .unwrap();
        assert_eq!(entity.title.value, "Example");
        let definition = entity.definition.unwrap();
        assert_eq!(definition.language.as_deref(), Some("en"));
        assert_eq!(definition.value, "");
        assert!(serde_json::from_str::<LangString>(r#"{"@value":1}"#).is_err());
    }

    #[test]
    fn search_results_carry_the_code() {
        let hit: SearchResultEntity = serde_json::from_str(r#"{"theCode":"1A00"}"#).unwrap();
        assert_eq!(hit.the_code.as_deref(), Some("1A00"));
        for json in ["{}", r#"{"theCode":null}"#] {
            let hit: SearchResultEntity = serde_json::from_str(json).unwrap();
            assert_eq!(hit.the_code, None);
        }
    }
}
