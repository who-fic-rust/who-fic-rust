//! Parse an ICD-11 code with `who-fic-icd`, then resolve it against the
//! live WHO ICD-API with `who-fic-icd-api` — the two crates' intended
//! division of labor: one validates syntax offline, the other answers
//! "what does WHO's server actually say about this code."
//!
//! Either set `WHO_ICD_API_CLIENT_ID` and `WHO_ICD_API_CLIENT_SECRET`
//! (register for free at <https://icd.who.int/icdapi>) for hosted access,
//! or set `WHO_ICD_API_BASE_URL` (e.g. `http://localhost:8080`) for an
//! unauthenticated local deployment:
//!
//! ```sh
//! WHO_ICD_API_CLIENT_ID=... WHO_ICD_API_CLIENT_SECRET=... \
//!     cargo run --example lookup_code -p who-fic-icd-api -- 1A00
//! WHO_ICD_API_BASE_URL=http://localhost:8080 \
//!     cargo run --example lookup_code -p who-fic-icd-api -- 1A00
//! ```
//!
//! To resolve a multi-stem cluster, pass a quoted argument such as
//! `'DD51&XK8G/ME24.2&XT5R'`.

use std::env;
use std::str::FromStr;
use who_fic_icd::icd11::Cluster;
use who_fic_icd_api::IcdApiClient;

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
    let raw_code = env::args().nth(1).unwrap_or_else(|| "1A00".to_string());
    let cluster = Cluster::from_str(&raw_code)?;
    println!("Parsed locally: {cluster}");
    for stem in cluster.stems() {
        println!("{stem} (chapter {:?})", stem.chapter());
    }

    let client = client_from_env()?;

    let info = match cluster.groups() {
        [group] if group.extensions().is_empty() => {
            client
                .code_info_typed("2024-01", "mms", group.stem())
                .await?
        }
        _ => client.code_info_cluster("2024-01", "mms", &cluster).await?,
    };
    println!("Axes: {:?}", info.axes);
    println!("WHO says: {:?} (stem code: {:?})", info.id, info.stem_code);

    Ok(())
}
