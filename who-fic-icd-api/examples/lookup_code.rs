//! Parse an ICD-11 code with `who-fic-icd`, then resolve it against the
//! live WHO ICD-API with `who-fic-icd-api` — the two crates' intended
//! division of labor: one validates syntax offline, the other answers
//! "what does WHO's server actually say about this code."
//!
//! Either set `WHO_ICD_API_CLIENT_ID` and `WHO_ICD_API_CLIENT_SECRET`
//! (register for free at <https://icd.who.int/icdapi>) for hosted access,
//! or set `WHO_ICD_API_BASE_URL` (e.g. `http://localhost:8080`) for an
//! unauthenticated local deployment. Unset variables from the other mode
//! first. Both examples reject mixed settings, including inherited values.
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

mod common;

use std::env;
use std::str::FromStr;
use who_fic_icd::icd11::Cluster;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let raw_code = env::args().nth(1).unwrap_or_else(|| "1A00".to_string());
    let cluster = Cluster::from_str(&raw_code)?;
    println!("Parsed locally: {cluster}");
    for stem in cluster.stems() {
        println!("{stem} (chapter {:?})", stem.chapter());
    }

    let client = common::builder_from_env(env::var)?.build();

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
