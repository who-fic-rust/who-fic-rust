//! Two more `IcdApiClient` operations beyond `examples/lookup_code.rs`:
//! searching a linearization by free text, and following an entity's
//! `parent`/`child` URI lists to its neighbors in the hierarchy.
//!
//! Either set `WHO_ICD_API_CLIENT_ID` and `WHO_ICD_API_CLIENT_SECRET`
//! (register for free at <https://icd.who.int/icdapi>) for hosted access,
//! or set `WHO_ICD_API_BASE_URL` (e.g. `http://localhost:8080`) for an
//! unauthenticated local deployment:
//!
//! ```sh
//! WHO_ICD_API_CLIENT_ID=... WHO_ICD_API_CLIENT_SECRET=... \
//!     cargo run --example search_and_traverse -p who-fic-icd-api -- cholera
//! WHO_ICD_API_BASE_URL=http://localhost:8080 \
//!     cargo run --example search_and_traverse -p who-fic-icd-api -- cholera
//! ```

use std::env;
use who_fic_icd_api::IcdApiClient;

fn foundation_id_from_uri(uri: &str) -> Option<&str> {
    let trimmed = uri.trim_end_matches('/');
    let base = trimmed
        .strip_suffix("/other")
        .or_else(|| trimmed.strip_suffix("/unspecified"))
        .unwrap_or(trimmed);
    base.rsplit('/')
        .next()
        .filter(|segment| !segment.is_empty())
}

fn client_from_env() -> Result<IcdApiClient, Box<dyn std::error::Error>> {
    let client_id = env::var("WHO_ICD_API_CLIENT_ID")
        .ok()
        .filter(|v| !v.is_empty());
    let client_secret = env::var("WHO_ICD_API_CLIENT_SECRET")
        .ok()
        .filter(|v| !v.is_empty());
    let base_url = env::var("WHO_ICD_API_BASE_URL")
        .ok()
        .filter(|v| !v.is_empty());

    match (client_id, client_secret) {
        (Some(id), Some(secret)) => {
            let mut builder = IcdApiClient::builder(id, secret);
            if let Some(url) = base_url {
                builder = builder.api_base_url(url);
            }
            Ok(builder.build())
        }
        (Some(_), None) | (None, Some(_)) => Err(
            "set both WHO_ICD_API_CLIENT_ID and WHO_ICD_API_CLIENT_SECRET for hosted access (register at https://icd.who.int/icdapi)".into(),
        ),
        (None, None) => {
            if let Some(url) = base_url {
                Ok(IcdApiClient::local(url).build())
            } else {
                Err(
                    "set WHO_ICD_API_CLIENT_ID and WHO_ICD_API_CLIENT_SECRET for hosted access, or WHO_ICD_API_BASE_URL for a local deployment".into(),
                )
            }
        }
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let query = env::args().nth(1).unwrap_or_else(|| "cholera".to_string());
    let client = client_from_env()?;

    // Search the MMS linearization for the query text.
    let results = client.search("2024-01", "mms", &query).await?;
    if results.error {
        return Err(results
            .error_message
            .as_deref()
            .unwrap_or("WHO search failed")
            .into());
    }
    println!(
        "{} match(es) for {query:?}:",
        results.destination_entities.len()
    );
    for hit in &results.destination_entities {
        println!(
            "  {} — {}",
            hit.the_code.as_deref().unwrap_or("(no code)"),
            hit.title.as_deref().unwrap_or("(no title)")
        );
    }

    // Follow the first identified hit's parent entities, one level up.
    if let Some(foundation_id) = results
        .destination_entities
        .iter()
        .filter_map(|hit| hit.id.as_deref())
        .find_map(foundation_id_from_uri)
    {
        let entity = client.entity(foundation_id).await?;
        println!(
            "\n{} has {} parent(s):",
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
