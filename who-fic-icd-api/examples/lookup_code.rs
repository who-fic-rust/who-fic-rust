//! Parse an ICD-11 code with `who-fic-icd`, then resolve it against the
//! live WHO ICD-API with `who-fic-icd-api` — the two crates' intended
//! division of labor: one validates syntax offline, the other answers
//! "what does WHO's server actually say about this code."
//!
//! Needs real WHO ICD-API credentials (register for free at
//! <https://icd.who.int/icdapi>), read from the `WHO_ICD_API_CLIENT_ID`
//! and `WHO_ICD_API_CLIENT_SECRET` environment variables:
//!
//! ```sh
//! WHO_ICD_API_CLIENT_ID=... WHO_ICD_API_CLIENT_SECRET=... \
//!     cargo run --example lookup_code -p who-fic-icd-api -- 1A00
//! ```
//!
//! To resolve a multi-stem cluster, pass a quoted argument such as
//! `'DD51&XK8G/ME24.2&XT5R'`.

use std::env;
use std::str::FromStr;
use who_fic_icd::icd11::Cluster;
use who_fic_icd_api::IcdApiClient;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let raw_code = env::args().nth(1).unwrap_or_else(|| "1A00".to_string());
    let cluster = Cluster::from_str(&raw_code)?;
    println!("Parsed locally: {cluster}");
    for stem in cluster.stems() {
        println!("{stem} (chapter {:?})", stem.chapter());
    }

    let client_id = env::var("WHO_ICD_API_CLIENT_ID")
        .map_err(|_| "set WHO_ICD_API_CLIENT_ID (register at https://icd.who.int/icdapi)")?;
    let client_secret = env::var("WHO_ICD_API_CLIENT_SECRET")
        .map_err(|_| "set WHO_ICD_API_CLIENT_SECRET (register at https://icd.who.int/icdapi)")?;
    let client = IcdApiClient::builder(client_id, client_secret).build();

    let info = match cluster.groups() {
        [group] if group.extensions().is_empty() => {
            client
                .code_info_typed("2024-01", "mms", group.stem())
                .await?
        }
        _ => {
            client
                .code_info("2024-01", "mms", &cluster.to_string())
                .await?
        }
    };
    println!("Axes: {:?}", info.axes);
    println!("WHO says: {:?} (stem code: {:?})", info.id, info.stem_code);

    Ok(())
}
