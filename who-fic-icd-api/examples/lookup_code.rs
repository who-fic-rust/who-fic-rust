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
//! Pass the MMS release after the code, for example
//! `'DD51&XK8G/ME24.2&XT5R' 2025-01`. The defaults are `1A00` and `2024-01`.

mod common;

use std::env;
use std::str::FromStr;
use who_fic_icd::icd11::Cluster;
use who_fic_icd_api::{CodeInfo, IcdApiClient, IcdApiError};

async fn lookup(
    client: &IcdApiClient,
    release: &str,
    cluster: &Cluster,
) -> Result<CodeInfo, IcdApiError> {
    match cluster.groups() {
        [group] if group.extensions().is_empty() => {
            client.code_info_typed(release, "mms", group.stem()).await
        }
        _ => client.code_info_cluster(release, "mms", cluster).await,
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let (raw_code, release) = common::arguments(env::args_os().skip(1), "1A00")?;
    let cluster = Cluster::from_str(&raw_code)?;
    println!("Parsed locally: {cluster}");
    for stem in cluster.stems() {
        println!("{stem} (chapter {:?})", stem.chapter());
    }

    let client = common::builder_from_env(env::var)?.build();

    let info = lookup(&client, &release, &cluster).await?;
    println!("MMS {release:?} resolved code {:?}", info.code);
    println!("Axes: {:?}", info.axes);
    println!("WHO says: {:?} (stem code: {:?})", info.id, info.stem_code);

    Ok(())
}

#[tokio::test]
async fn selected_release_applies_to_bare_codes_and_clusters() {
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    let server = MockServer::start().await;
    let client = IcdApiClient::local(server.uri()).build();
    for (input, encoded) in [
        ("1a00", "1A00"),
        ("dd51&xk8g", "DD51%26XK8G"),
        ("dd51&xk8g/me24.2&xt5r", "DD51%26XK8G%2FME24.2%26XT5R"),
    ] {
        let cluster = input.parse::<Cluster>().unwrap();
        Mock::given(method("GET"))
            .and(path(format!(
                "/icd/release/11/2025-01/mms/codeinfo/{encoded}"
            )))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "code": cluster.to_string()
            })))
            .expect(1)
            .mount(&server)
            .await;
        let info = lookup(&client, "2025-01", &cluster).await.unwrap();
        assert_eq!(info.code, cluster.to_string());
    }
}
