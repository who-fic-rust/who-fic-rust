//! Two more `IcdApiClient` operations beyond `examples/lookup_code.rs`:
//! searching a linearization by free text and following the parents of
//! the first hit with a numeric Foundation ID, one level up.
//!
//! Either set `WHO_ICD_API_CLIENT_ID` and `WHO_ICD_API_CLIENT_SECRET`
//! (register for free at <https://icd.who.int/icdapi>) for hosted access,
//! or set `WHO_ICD_API_BASE_URL` (e.g. `http://localhost:8080`) for an
//! unauthenticated local deployment. Unset variables from the other mode
//! first. Both examples reject mixed settings, including inherited values.
//!
//! ```sh
//! WHO_ICD_API_CLIENT_ID=... WHO_ICD_API_CLIENT_SECRET=... \
//!     cargo run --example search_and_traverse -p who-fic-icd-api -- cholera
//! WHO_ICD_API_BASE_URL=http://localhost:8080 \
//!     cargo run --example search_and_traverse -p who-fic-icd-api -- cholera
//! ```
//!
//! Pass the MMS release after the quoted query. The defaults are
//! `cholera` and `2024-01`. Foundation lookups are release-independent.

mod common;

use std::env;
use who_fic_icd_api::IcdApiClient;

fn foundation_id_from_uri(uri: &str) -> Option<&str> {
    let reference = uri.split(['?', '#']).next()?;
    let authority = reference
        .strip_prefix("//")
        .or_else(|| reference.split_once("://").map(|(_, rest)| rest));
    let path = match authority {
        Some(rest) => rest.split_once('/')?.1,
        None => reference,
    };
    let trimmed = path.trim_end_matches('/');
    let base = trimmed
        .strip_suffix("/other")
        .or_else(|| trimmed.strip_suffix("/unspecified"))
        .unwrap_or(trimmed);
    base.rsplit('/')
        .next()
        .filter(|segment| !segment.is_empty() && segment.bytes().all(|b| b.is_ascii_digit()))
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let (query, release) = common::arguments(env::args_os().skip(1), "cholera")?;
    let client = common::builder_from_env(env::var)?.build();
    search_and_traverse(&client, &release, &query).await
}

async fn search_and_traverse(
    client: &IcdApiClient,
    release: &str,
    query: &str,
) -> Result<(), Box<dyn std::error::Error>> {
    // Search the MMS linearization for the query text.
    let results = client.search(release, "mms", query).await?;
    if results.error {
        return Err(results
            .error_message
            .as_deref()
            .unwrap_or("WHO search failed")
            .into());
    }
    println!(
        "MMS {release:?} found {} match(es) for {query:?}:",
        results.destination_entities.len()
    );
    for hit in &results.destination_entities {
        println!(
            "  {} — {}",
            hit.the_code.as_deref().unwrap_or("(no code)"),
            hit.title.as_deref().unwrap_or("(no title)")
        );
    }

    // Ignore hits without a usable Foundation ID.
    if let Some(foundation_id) = results
        .destination_entities
        .iter()
        .filter_map(|hit| hit.id.as_deref())
        .find_map(foundation_id_from_uri)
    {
        let entity = client.entity(foundation_id).await?;
        println!(
            "\n{} has {} parent reference(s):",
            entity.title.value,
            entity.parent.len()
        );
        for parent_uri in &entity.parent {
            // Strip `/other` or `/unspecified` suffixes on MMS residual URIs
            // before extracting the trailing numeric entity ID.
            if let Some(id) = foundation_id_from_uri(parent_uri) {
                let parent = client.entity(id).await?;
                println!("  {}", parent.title.value);
            }
        }
    }

    Ok(())
}

#[test]
fn only_numeric_path_ids_are_usable() {
    assert_eq!(foundation_id_from_uri("00123"), Some("00123"));
    assert_eq!(
        foundation_id_from_uri("/00123/other/?q=/987#x"),
        Some("00123")
    );
    for uri in [
        "",
        "https://123/",
        "//123",
        "/123x",
        "/other",
        "/x/unspecified",
        "/x#ref/123",
    ] {
        assert_eq!(foundation_id_from_uri(uri), None);
    }
}

#[tokio::test]
async fn search_follows_only_the_first_numeric_hit_and_its_parents() {
    use serde_json::json;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    let server = MockServer::start().await;
    let client = IcdApiClient::local(server.uri()).build();
    for (endpoint, response) in [
        (
            "/icd/release/11/2025-01/mms/search",
            json!({
                "destinationEntities": [
                    {"id": "https://example.invalid/icd/entity/search"},
                    {"id": "https://example.invalid/icd/entity/101/other"},
                    {"id": "https://example.invalid/icd/entity/102"}
                ]
            }),
        ),
        (
            "/icd/entity/101",
            json!({
                "@id": "101", "title": {"@value":"Example"},
                "parent": ["/invalid", "/201/unspecified/"],
                "child": ["/301"]
            }),
        ),
        (
            "/icd/entity/201",
            json!({
                "@id": "201", "title": {"@value":"Example parent"}, "parent": ["/401"]
            }),
        ),
    ] {
        Mock::given(method("GET"))
            .and(path(endpoint))
            .respond_with(ResponseTemplate::new(200).set_body_json(response))
            .expect(1)
            .mount(&server)
            .await;
    }
    search_and_traverse(&client, "2025-01", "example")
        .await
        .unwrap();
    assert_eq!(server.received_requests().await.unwrap().len(), 3);
}
