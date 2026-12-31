//! Integration tests against a local `wiremock` server standing in for
//! WHO's real token and ICD-API endpoints — no live WHO credentials or
//! network access are available to this workspace, so every test here is
//! self-contained. See `specs/who-fic-icd-api.md`'s "Testing" section for
//! what this suite is required to cover.

use std::env::VarError;
use std::time::Duration;
use who_fic_icd_api::{IcdApiClient, IcdApiError, Residual};
use wiremock::matchers::{header, method, path, query_param};
use wiremock::{Match, Mock, MockServer, Request, ResponseTemplate};

/// Exact `application/x-www-form-urlencoded` matcher for OAuth2 token requests.
struct TokenFormMatcher {
    client_id: String,
    client_secret: String,
}

impl TokenFormMatcher {
    fn new(client_id: &str, client_secret: &str) -> Self {
        Self {
            client_id: client_id.to_string(),
            client_secret: client_secret.to_string(),
        }
    }
}

fn form_urldecode(input: &str) -> Option<String> {
    let mut out = Vec::with_capacity(input.len());
    let mut bytes = input.bytes();
    while let Some(b) = bytes.next() {
        match b {
            b'+' => out.push(b' '),
            b'%' => {
                let hi = bytes.next()?;
                let lo = bytes.next()?;
                let pair = [hi, lo];
                let hex = std::str::from_utf8(&pair).ok()?;
                out.push(u8::from_str_radix(hex, 16).ok()?);
            }
            other => out.push(other),
        }
    }
    String::from_utf8(out).ok()
}

impl Match for TokenFormMatcher {
    fn matches(&self, request: &Request) -> bool {
        let Some(ct) = request.headers.get("content-type") else {
            return false;
        };
        let Ok(ct_str) = ct.to_str() else {
            return false;
        };
        let media = ct_str.split(';').next().unwrap_or("").trim();
        if !media.eq_ignore_ascii_case("application/x-www-form-urlencoded") {
            return false;
        }
        let Ok(body) = std::str::from_utf8(&request.body) else {
            return false;
        };
        let mut fields = std::collections::HashMap::new();
        let mut pairs = 0usize;
        for pair in body.split('&') {
            if pair.is_empty() {
                return false;
            }
            let Some((k, v)) = pair.split_once('=') else {
                return false;
            };
            let (Some(key), Some(val)) = (form_urldecode(k), form_urldecode(v)) else {
                return false;
            };
            if fields.insert(key, val).is_some() {
                return false;
            }
            let Some(next) = pairs.checked_add(1) else {
                return false;
            };
            pairs = next;
        }
        pairs == 4
            && fields.get("grant_type").map(String::as_str) == Some("client_credentials")
            && fields.get("scope").map(String::as_str) == Some("icdapi_access")
            && fields.get("client_id").map(String::as_str) == Some(self.client_id.as_str())
            && fields.get("client_secret").map(String::as_str) == Some(self.client_secret.as_str())
    }
}

#[path = "../examples/common/mod.rs"]
mod example_config;

const ID: &str = "WHO_ICD_API_CLIENT_ID";
const SECRET: &str = "WHO_ICD_API_CLIENT_SECRET";
const BASE: &str = "WHO_ICD_API_BASE_URL";

#[test]
fn example_arguments_use_defaults_only_for_omitted_values() {
    let parse = |args: &[&str]| {
        example_config::arguments(args.iter().map(std::ffi::OsString::from), "1A00")
    };
    assert_eq!(parse(&[]).unwrap(), ("1A00".into(), "2024-01".into()));
    assert_eq!(parse(&["8B20"]).unwrap(), ("8B20".into(), "2024-01".into()));
    assert_eq!(
        parse(&["quoted query", "latest"]).unwrap(),
        ("quoted query".into(), "latest".into())
    );
    for args in [
        &[""][..],
        &["code", " "],
        &["code", "."],
        &["code", ".."],
        &["code", "2025-01", "extra"],
    ] {
        assert!(parse(args).is_err());
    }
}

#[cfg(unix)]
#[test]
fn example_arguments_reject_non_unicode() {
    use std::os::unix::ffi::OsStringExt;
    let invalid = std::ffi::OsString::from_vec(vec![0xff]);
    assert!(example_config::arguments([invalid.clone()].into_iter(), "1A00").is_err());
    assert!(example_config::arguments(["1A00".into(), invalid].into_iter(), "1A00").is_err());
}

#[test]
fn example_config_rejects_mixed_or_incomplete_modes() {
    let id = (ID, "synthetic-id");
    let secret = (SECRET, "synthetic-secret");
    let base = (BASE, "http://localhost:8080");
    for vars in [
        &[id, secret, base][..],
        &[id, base],
        &[secret, base],
        &[id],
        &[secret],
        &[],
    ] {
        let error = example_config::builder_from_env(|key| {
            vars.iter()
                .find(|(name, _)| *name == key)
                .map(|(_, value)| value.to_string())
                .ok_or(VarError::NotPresent)
        })
        .unwrap_err();
        assert!(!error.to_string().contains("synthetic"));
    }
}

#[test]
fn example_config_rejects_invalid_values_instead_of_switching_modes() {
    for invalid in [
        Ok(String::new()),
        Ok("  ".into()),
        Err(VarError::NotUnicode("synthetic".into())),
    ] {
        for key in [ID, SECRET, BASE] {
            let result = example_config::builder_from_env(|name| match name {
                _ if name == key => invalid.clone(),
                BASE => Ok("http://localhost:8080".into()),
                _ if key == BASE => Ok("synthetic".into()),
                _ => Err(VarError::NotPresent),
            });
            assert!(result.is_err(), "{key}");
        }
    }
    let oversized = format!("http://localhost/{}", "a".repeat(8 * 1024));
    for base in [
        "invalid",
        "file:///tmp",
        "http://user:pass@localhost",
        "http://@localhost",
        "http:///localhost",
        "http://localhost/?q=x",
        "http://localhost/#frag",
        "http://localhost\\prefix",
        " http://localhost:8080 ",
        "http://localhost:8080\t",
        oversized.as_str(),
    ] {
        assert!(
            example_config::builder_from_env(|name| match name {
                BASE => Ok(base.into()),
                _ => Err(VarError::NotPresent),
            })
            .is_err(),
            "expected invalid base URL to be rejected: {base:?}"
        );
    }
}

#[tokio::test]
async fn example_config_selects_local_or_hosted_authentication() {
    let server = MockServer::start().await;
    mount_token_endpoint_for(&server, "synthetic", "synthetic", 3600).await;
    Mock::given(method("GET"))
        .and(path("/deployment/icd/entity/900000003"))
        .respond_with(ResponseTemplate::new(200).set_body_string(FIXTURE_ENTITY))
        .mount(&server)
        .await;
    let base = format!("{}/deployment/", server.uri());
    let token_url = format!("{}/connect/token", server.uri());
    let local = example_config::builder_from_env(|key| match key {
        BASE => Ok(base.clone()),
        _ => Err(VarError::NotPresent),
    })
    .unwrap()
    .token_url(&token_url)
    .build();
    local.entity("900000003").await.unwrap();
    let requests = server.received_requests().await.unwrap();
    assert_eq!(requests.len(), 1);
    assert!(!requests[0].headers.contains_key("authorization"));

    let hosted = example_config::builder_from_env(|key| match key {
        ID | SECRET => Ok("synthetic".into()),
        _ => Err(VarError::NotPresent),
    })
    .unwrap()
    .token_url(token_url)
    .api_base_url(base)
    .build();
    hosted.entity("900000003").await.unwrap();
    let requests = server.received_requests().await.unwrap();
    assert_eq!(requests.len(), 3);
    assert_eq!(token_hits(&server).await, 1);
    assert_eq!(
        requests[2].headers["authorization"],
        "Bearer test-access-token"
    );
}

/// Mounts a token endpoint matching exact OAuth2 form fields for the given
/// credentials and returning `expires_in` seconds of validity.
async fn mount_token_endpoint_for(
    server: &MockServer,
    client_id: &str,
    client_secret: &str,
    expires_in: u64,
) {
    Mock::given(method("POST"))
        .and(path("/connect/token"))
        .and(TokenFormMatcher::new(client_id, client_secret))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "access_token": "test-access-token",
            "token_type": "Bearer",
            "expires_in": expires_in,
        })))
        .mount(server)
        .await;
}

/// Mounts a token endpoint that always succeeds for the default test
/// credentials, returning `expires_in` seconds of validity.
async fn mount_token_endpoint(server: &MockServer, expires_in: u64) {
    mount_token_endpoint_for(server, "test-client-id", "test-client-secret", expires_in).await;
}

#[expect(
    clippy::expect_used,
    reason = "RCA-EXC-5: request recording is required by the test helper"
)]
async fn token_hits(server: &MockServer) -> usize {
    server
        .received_requests()
        .await
        .expect("wiremock request recording enabled")
        .iter()
        .filter(|req| req.url.path() == "/connect/token")
        .count()
}

fn test_client(server: &MockServer) -> IcdApiClient {
    IcdApiClient::builder("test-client-id", "test-client-secret")
        .token_url(format!("{}/connect/token", server.uri()))
        .api_base_url(server.uri())
        .build()
}

const FIXTURE_ENTITY: &str = r#"{
    "@id": "http://id.who.int/icd/entity/900000003",
    "title": {"@language": "en", "@value": "Example"},
    "parent": null,
    "child": null
}"#;

#[tokio::test]
async fn fetches_token_on_first_request() {
    let server = MockServer::start().await;
    mount_token_endpoint(&server, 3600).await;
    Mock::given(method("GET"))
        .and(path("/icd/entity/900000003"))
        .respond_with(ResponseTemplate::new(200).set_body_string(FIXTURE_ENTITY))
        .mount(&server)
        .await;

    let client = test_client(&server);
    let entity = client.entity("900000003").await.unwrap();

    assert!(entity.parent.is_empty() && entity.child.is_empty());
    assert_eq!(entity.id, "http://id.who.int/icd/entity/900000003");
    assert_eq!(token_hits(&server).await, 1);
}

#[tokio::test]
async fn reuses_cached_token_on_second_request() {
    let server = MockServer::start().await;
    mount_token_endpoint(&server, 3600).await;
    Mock::given(method("GET"))
        .and(path("/icd/entity/900000003"))
        .respond_with(ResponseTemplate::new(200).set_body_string(FIXTURE_ENTITY))
        .mount(&server)
        .await;

    let client = test_client(&server);
    client.entity("900000003").await.unwrap();
    client.entity("900000003").await.unwrap();

    // Two API calls, but the token endpoint should only have been hit once
    // — the second call must reuse the cached token.
    assert_eq!(token_hits(&server).await, 1);
}

#[tokio::test]
async fn refreshes_token_after_simulated_expiry() {
    let server = MockServer::start().await;
    // A 1-second token lifetime; the client's safety margin (60s) means it
    // is treated as immediately due for refresh on next use, but we still
    // sleep past the literal expiry to exercise real elapsed-time behavior.
    mount_token_endpoint(&server, 1).await;
    Mock::given(method("GET"))
        .and(path("/icd/entity/900000003"))
        .respond_with(ResponseTemplate::new(200).set_body_string(FIXTURE_ENTITY))
        .mount(&server)
        .await;

    let client = test_client(&server);
    client.entity("900000003").await.unwrap();
    tokio::time::sleep(std::time::Duration::from_millis(1100)).await;
    client.entity("900000003").await.unwrap();

    assert_eq!(token_hits(&server).await, 2);
}

#[tokio::test]
async fn required_headers_are_sent_on_api_requests() {
    let server = MockServer::start().await;
    mount_token_endpoint(&server, 3600).await;
    Mock::given(method("GET"))
        .and(path("/icd/entity/900000003"))
        .and(header("Authorization", "Bearer test-access-token"))
        .and(header("Accept", "application/json"))
        .and(header("API-Version", "v2"))
        .and(header("Accept-Language", "en"))
        .respond_with(ResponseTemplate::new(200).set_body_string(FIXTURE_ENTITY))
        .mount(&server)
        .await;

    let client = test_client(&server);
    // If any required header were missing, the request would not match the
    // mock above and wiremock would respond 404, which entity() would
    // surface as IcdApiError::Status — so a successful result here proves
    // every header matcher was satisfied.
    client.entity("900000003").await.unwrap();
}

#[tokio::test]
async fn custom_language_is_sent() {
    let server = MockServer::start().await;
    mount_token_endpoint(&server, 3600).await;
    Mock::given(method("GET"))
        .and(path("/icd/entity/900000003"))
        .and(header("Accept-Language", "fr"))
        .respond_with(ResponseTemplate::new(200).set_body_string(FIXTURE_ENTITY))
        .mount(&server)
        .await;

    let client = IcdApiClient::builder("test-client-id", "test-client-secret")
        .token_url(format!("{}/connect/token", server.uri()))
        .api_base_url(server.uri())
        .language("fr")
        .build();
    client.entity("900000003").await.unwrap();
}

#[tokio::test]
async fn code_info_parses_fixture_with_postcoordination_axes() {
    let server = MockServer::start().await;
    mount_token_endpoint(&server, 3600).await;
    Mock::given(method("GET"))
        .and(path("/icd/release/11/2024-01/mms/codeinfo/1A00.0"))
        .respond_with(ResponseTemplate::new(200).set_body_string(
            r#"{
                "@id": "http://id.who.int/icd/release/11/2024-01/mms/900000003/other",
                "code": "1A00.0",
                "stemId": "http://id.who.int/icd/release/11/2024-01/mms/900000003",
                "stemCode": "1A00",
                "laterality": ["http://id.who.int/icd/entity/111"]
            }"#,
        ))
        .mount(&server)
        .await;

    let client = test_client(&server);
    let info = client.code_info("2024-01", "mms", "1A00.0").await.unwrap();

    assert_eq!(info.code, "1A00.0");
    assert_eq!(info.stem_code.as_deref(), Some("1A00"));
    assert_eq!(
        info.axes.get("laterality").unwrap(),
        &vec!["http://id.who.int/icd/entity/111".to_string()]
    );
}

#[tokio::test]
async fn non_2xx_response_maps_to_status_error() {
    let server = MockServer::start().await;
    mount_token_endpoint(&server, 3600).await;
    Mock::given(method("GET"))
        .and(path("/icd/entity/999999999"))
        .respond_with(ResponseTemplate::new(404).set_body_string("not found"))
        .mount(&server)
        .await;

    let client = test_client(&server);
    let err = client.entity("999999999").await.unwrap_err();

    assert!(!format!("{err} {err:?}").contains("not found"));
    match err {
        IcdApiError::Status { status, body } => {
            assert_eq!(status, 404);
            assert_eq!(body, "not found");
        }
        other => panic!("expected IcdApiError::Status, got {other:?}"),
    }
}

#[tokio::test]
async fn malformed_json_response_maps_to_decode_error() {
    let server = MockServer::start().await;
    mount_token_endpoint(&server, 3600).await;
    Mock::given(method("GET"))
        .and(path("/icd/entity/900000003"))
        .respond_with(ResponseTemplate::new(200).set_body_string("{ not valid json"))
        .mount(&server)
        .await;

    let client = test_client(&server);
    let err = client.entity("900000003").await.unwrap_err();

    assert!(matches!(err, IcdApiError::Decode(_)), "got {err:?}");
}

#[tokio::test]
async fn token_endpoint_failure_maps_to_auth_error() {
    let server = MockServer::start().await;
    Mock::given(method("POST"))
        .and(path("/connect/token"))
        .respond_with(ResponseTemplate::new(401).set_body_string("invalid_client"))
        .mount(&server)
        .await;

    let client = test_client(&server);
    let err = client.entity("900000003").await.unwrap_err();

    assert!(!format!("{err} {err:?}").contains("invalid_client"));
    assert!(matches!(err, IcdApiError::Auth(_)), "got {err:?}");
}

#[tokio::test]
async fn icd10_category_has_a_single_parent() {
    let server = MockServer::start().await;
    mount_token_endpoint(&server, 3600).await;
    Mock::given(method("GET"))
        .and(path("/icd/release/10/2016/A00"))
        .respond_with(ResponseTemplate::new(200).set_body_string(
            r#"{
                "@id": "http://id.who.int/icd/release/10/2016/A00",
                "title": {"@language": "en", "@value": "Example category"},
                "parent": "urn:example:parent",
                "child": null,
                "code": "A00"
            }"#,
        ))
        .mount(&server)
        .await;

    let client = test_client(&server);
    let category = client.icd10_category("2016", "A00").await.unwrap();

    assert_eq!(category.code.as_deref(), Some("A00"));
    assert_eq!(category.parent.as_deref(), Some("urn:example:parent"));
    assert!(category.child.is_empty());
}

#[tokio::test]
async fn typed_convenience_wrappers_accept_typed_codes() {
    use std::str::FromStr;
    use who_fic_icd::icd10::Icd10Code;
    use who_fic_icd::icd11::Icd11Code;

    let server = MockServer::start().await;
    mount_token_endpoint(&server, 3600).await;
    Mock::given(method("GET"))
        .and(path("/icd/release/11/2024-01/mms/codeinfo/1A00"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_string(r#"{"@id": "http://id.who.int/icd/entity/1", "code": "1A00"}"#),
        )
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/icd/release/10/2016/A00"))
        .respond_with(
            ResponseTemplate::new(200)
                .set_body_string(r#"{"title":{"@value":"Example"},"parent":null}"#),
        )
        .mount(&server)
        .await;

    let client = test_client(&server);
    let icd11_code = Icd11Code::from_str("1A00").unwrap();
    let icd10_code = Icd10Code::from_str("A00").unwrap();

    let info = client
        .code_info_typed("2024-01", "mms", &icd11_code)
        .await
        .unwrap();
    assert_eq!(info.code, "1A00");

    let category = client
        .icd10_category_typed("2016", &icd10_code)
        .await
        .unwrap();
    assert!(category.parent.is_none());
    assert!(category.child.is_empty());
}

#[tokio::test]
async fn entity_search_hits_foundation_search_endpoint() {
    let server = MockServer::start().await;
    mount_token_endpoint(&server, 3600).await;
    Mock::given(method("GET"))
        .and(path("/icd/entity/search"))
        .and(query_param("q", "cholera"))
        .respond_with(ResponseTemplate::new(200).set_body_string(
            r#"{"words":[{"label":"example","dontChangeResult":true},{"label":null}],"destinationEntities": [{"id": "http://id.who.int/icd/entity/900000003", "title": "Example"}]}"#,
        ))
        .mount(&server)
        .await;

    let client = test_client(&server);
    let results = client.entity_search("cholera").await.unwrap();

    assert_eq!(results.destination_entities.len(), 1);
    assert_eq!(results.words[0].label.as_deref(), Some("example"));
    assert!(results.words[0].dont_change_result);
    assert_eq!(results.words[1].label, None);
}

#[tokio::test]
async fn linearization_search_hits_linearization_search_endpoint() {
    let server = MockServer::start().await;
    mount_token_endpoint(&server, 3600).await;
    Mock::given(method("GET"))
        .and(path("/icd/release/11/2024-01/mms/search"))
        .and(query_param("q", "cholera"))
        .respond_with(ResponseTemplate::new(200).set_body_string(r#"{"error":true,"errorMessage":"Example failure","words":null,"destinationEntities":null}"#))
        .mount(&server)
        .await;

    let client = test_client(&server);
    let results = client.search("2024-01", "mms", "cholera").await.unwrap();

    assert!(results.error);
    assert_eq!(results.error_message.as_deref(), Some("Example failure"));
    assert!(results.words.is_empty());
    assert!(results.destination_entities.is_empty());
}

/// Post-quantum key exchange (spec/post-quantum-cryptography, rules 3 and 9):
/// the TLS provider this crate installs must *prefer* the hybrid
/// X25519MLKEM768 group, not merely offer it. Fails if the `prefer-post-quantum`
/// feature is dropped or the provider changes.
#[test]
fn tls_provider_prefers_post_quantum_hybrid() {
    let provider = rustls::crypto::aws_lc_rs::default_provider();
    let first = provider
        .kx_groups
        .first()
        .map(|group| group.name())
        .expect("the provider offers at least one key-exchange group");
    assert_eq!(first, rustls::NamedGroup::X25519MLKEM768);
}

/// Building the default client must not panic (it installs the TLS provider),
/// and the installed process-wide provider must prefer X25519MLKEM768 while
/// retaining classical fallback groups for older peers.
#[test]
fn default_client_builds_with_aws_lc_rs() {
    let _client = IcdApiClient::builder("id", "secret").build();
    let provider = rustls::crypto::CryptoProvider::get_default()
        .expect("default rustls CryptoProvider must be installed");
    let groups: Vec<rustls::NamedGroup> = provider
        .kx_groups
        .iter()
        .map(|group| group.name())
        .collect();
    assert_eq!(
        groups.first().copied(),
        Some(rustls::NamedGroup::X25519MLKEM768)
    );
    assert!(groups.contains(&rustls::NamedGroup::X25519));
    assert!(groups.contains(&rustls::NamedGroup::secp256r1));
}

#[tokio::test]
async fn local_deployment_keeps_canonical_ids_and_skips_oauth() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/deployment/icd/entity/900000003"))
        .and(header("API-Version", "v2"))
        .and(header("Accept-Language", "fr"))
        .and(header("Accept", "application/json"))
        .respond_with(ResponseTemplate::new(200).set_body_string(FIXTURE_ENTITY))
        .expect(1)
        .mount(&server)
        .await;
    let client = IcdApiClient::local(format!("{}/deployment/", server.uri()))
        .token_url(format!("{}/connect/token", server.uri()))
        .language("fr")
        .build();
    let entity = client.entity("900000003").await.unwrap();
    assert_eq!(entity.id, "http://id.who.int/icd/entity/900000003");
    let requests = server.received_requests().await.unwrap();
    assert_eq!(requests.len(), 1);
    assert!(!requests[0].headers.contains_key("authorization"));
}

#[tokio::test]
async fn multi_stem_cluster_is_one_encoded_path_segment() {
    use who_fic_icd::icd11::Cluster;

    let server = MockServer::start().await;
    let client = IcdApiClient::local(server.uri()).build();
    let cluster: Cluster = "dd51&xk8g/me24.2&xt5r".parse().unwrap();
    let encoded = "/icd/release/11/2024-01/mms/codeinfo/DD51%26XK8G%2FME24.2%26XT5R";
    Mock::given(method("GET"))
        .and(path(encoded))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "code": cluster.to_string(),
            "stemCode": "DD51",
            "laterality": ["urn:example:one"],
            "hasManifestation": ["urn:example:two"],
            "specificAnatomy": null
        })))
        .mount(&server)
        .await;
    let info = client
        .code_info_cluster("2024-01", "mms", &cluster)
        .await
        .unwrap();
    assert!(info.id.is_none());
    assert_eq!(info.code, "DD51&XK8G/ME24.2&XT5R");
    assert_eq!(info.axes["laterality"], ["urn:example:one"]);
    assert_eq!(info.axes["hasManifestation"], ["urn:example:two"]);
    assert!(!info.axes.contains_key("specificAnatomy"));
    let rejected: Cluster = "DD51&XK8G/ME24.2&XA00".parse().unwrap();
    Mock::given(method("GET"))
        .and(path(
            "/icd/release/11/2024-01/mms/codeinfo/DD51%26XK8G%2FME24.2%26XA00",
        ))
        .respond_with(ResponseTemplate::new(400))
        .mount(&server)
        .await;
    assert!(matches!(
        client.code_info_cluster("2024-01", "mms", &rejected).await,
        Err(IcdApiError::Status { status: 400, .. })
    ));
}

#[tokio::test]
async fn api_limit_applies_before_decoding_or_returning_error_bodies() {
    const LIMIT: usize = 8 * 1024 * 1024;
    let server = MockServer::start().await;
    let client = IcdApiClient::local(server.uri()).build();
    for (id, status, len) in [
        ("1", 200u16, LIMIT),
        ("2", 200, LIMIT + 1),
        ("3", 400, LIMIT + 1),
    ] {
        let mut bytes = FIXTURE_ENTITY.as_bytes().to_vec();
        bytes.resize(len, b' ');
        Mock::given(method("GET"))
            .and(path(format!("/icd/entity/{id}")))
            .respond_with(ResponseTemplate::new(status).set_body_bytes(bytes))
            .mount(&server)
            .await;
        let result = client.entity(id).await;
        if len == LIMIT {
            assert_eq!(result.unwrap().title.value, "Example");
        } else {
            assert!(matches!(
                result,
                Err(IcdApiError::ResponseTooLarge { limit: LIMIT })
            ));
        }
    }
}

#[tokio::test]
async fn token_limit_and_invalid_token_json_do_not_disclose_credentials() {
    for (size, message) in [
        (65536usize, "malformed token response"),
        (65537, "token response: response exceeds 65536 bytes"),
    ] {
        let server = MockServer::start().await;
        let mut bytes = br#"{"access_token":"private","expires_in":"sensitive"}"#.to_vec();
        bytes.resize(size, b' ');
        Mock::given(method("POST"))
            .and(path("/connect/token"))
            .respond_with(ResponseTemplate::new(200).set_body_bytes(bytes))
            .mount(&server)
            .await;
        let error = test_client(&server).entity("1").await.unwrap_err();
        assert!(matches!(&error, IcdApiError::Auth(msg) if msg == message));
        assert!(!format!("{error} {error:?}").contains("sensitive"));
        assert_eq!(server.received_requests().await.unwrap().len(), 1);
    }
}

#[tokio::test]
async fn invalid_list_members_are_decode_errors_with_private_diagnostics() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/icd/entity/search"))
        .respond_with(ResponseTemplate::new(200).set_body_string(r#"{"words":["sensitive"]}"#))
        .mount(&server)
        .await;
    let err = IcdApiClient::local(server.uri())
        .build()
        .entity_search("test")
        .await
        .unwrap_err();
    assert!(matches!(err, IcdApiError::Decode(_)));
    assert!(!format!("{err} {err:?}").contains("sensitive"));
}

#[tokio::test]
async fn linearization_entity_fetches_mms_entity_with_optional_fields() {
    let server = MockServer::start().await;
    mount_token_endpoint(&server, 3600).await;
    Mock::given(method("GET"))
        .and(path("/icd/release/11/2024-01/mms/900000003"))
        .respond_with(ResponseTemplate::new(200).set_body_string(
            r#"{
                "@id": "http://id.who.int/icd/release/11/2024-01/mms/900000003",
                "title": {"@language": "en", "@value": "Example category"},
                "definition": {"@language": "en", "@value": "Example definition"},
                "parent": ["http://id.who.int/icd/release/11/2024-01/mms/900000001"],
                "child": ["http://id.who.int/icd/release/11/2024-01/mms/900000004"],
                "browserUrl": "https://icd.who.int/browse/2024-01/mms/en#900000003",
                "code": "1A00"
            }"#,
        ))
        .mount(&server)
        .await;

    let client = test_client(&server);
    let entity = client
        .linearization_entity("2024-01", "mms", "900000003")
        .await
        .unwrap();

    assert_eq!(entity, entity.clone());
    assert_eq!(
        entity.id,
        "http://id.who.int/icd/release/11/2024-01/mms/900000003"
    );
    assert_eq!(entity.title.value, "Example category");
    assert_eq!(
        entity.definition.as_ref().map(|d| d.value.as_str()),
        Some("Example definition")
    );
    assert_eq!(
        entity.parent,
        vec!["http://id.who.int/icd/release/11/2024-01/mms/900000001".to_string()]
    );
    assert_eq!(
        entity.child,
        vec!["http://id.who.int/icd/release/11/2024-01/mms/900000004".to_string()]
    );
    assert_eq!(
        entity.browser_url.as_deref(),
        Some("https://icd.who.int/browse/2024-01/mms/en#900000003")
    );
    assert_eq!(entity.code.as_deref(), Some("1A00"));
}

#[tokio::test]
async fn custom_http_client_and_encoded_search_query_work() {
    let server = MockServer::start().await;
    Mock::given(method("GET"))
        .and(path("/icd/entity/search"))
        .and(query_param("q", "example term&more"))
        .respond_with(ResponseTemplate::new(200).set_body_string(
            r#"{"destinationEntities":[{"id":"http://id.who.int/icd/entity/900000003","title":"Example"}]}"#,
        ))
        .expect(1)
        .mount(&server)
        .await;

    let custom = reqwest::Client::new();
    let client = IcdApiClient::local(server.uri())
        .http_client(custom)
        .build();
    let results = client.entity_search("example term&more").await.unwrap();
    assert_eq!(results.destination_entities.len(), 1);
}

#[tokio::test]
async fn transport_failures_map_to_auth_and_http_errors() {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    drop(listener);

    let hosted = IcdApiClient::builder("test-id", "test-secret")
        .token_url(format!("http://{addr}/connect/token"))
        .api_base_url(format!("http://{addr}"))
        .build();
    let auth_err = hosted.entity("900000003").await.unwrap_err();
    assert!(matches!(
        &auth_err,
        IcdApiError::Auth(msg) if msg == "token request failed"
    ));

    let local = IcdApiClient::local(format!("http://{addr}")).build();
    let http_err = local.entity("900000003").await.unwrap_err();
    assert!(matches!(http_err, IcdApiError::Http(_)));
    assert_eq!(http_err.to_string(), "WHO ICD-API request failed");
    assert_eq!(format!("{http_err:?}"), "WHO ICD-API request failed");
    assert!(std::error::Error::source(&http_err).is_some());
}

// A55: no link of the error chain may carry the request URL, which holds the
// search text.
#[tokio::test]
async fn transport_error_chain_omits_the_request_url() {
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    drop(listener);

    let local = IcdApiClient::local(format!("http://{addr}")).build();
    let error = local.entity_search("sensitivetext").await.unwrap_err();
    assert!(matches!(error, IcdApiError::Http(_)));
    let mut link: Option<&dyn std::error::Error> = Some(&error);
    while let Some(current) = link {
        let text = format!("{current} {current:?}");
        assert!(!text.contains("sensitivetext"), "{text}");
        assert!(!text.contains("/icd/"), "{text}");
        link = current.source();
    }
}

#[tokio::test]
async fn debug_output_redacts_client_credentials_and_cached_tokens() {
    let server = MockServer::start().await;
    let secret_id = "super-secret-client-id";
    let secret_pw = "super-secret-client-secret";
    let secret_token = "super-secret-access-token";

    Mock::given(method("POST"))
        .and(path("/connect/token"))
        .and(TokenFormMatcher::new(secret_id, secret_pw))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "access_token": secret_token,
            "expires_in": 3600_u64,
        })))
        .expect(1)
        .mount(&server)
        .await;
    Mock::given(method("GET"))
        .and(path("/icd/entity/900000003"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "@id": "http://id.who.int/icd/entity/900000003",
            "title": { "@value": "Example category" }
        })))
        .expect(1)
        .mount(&server)
        .await;

    let builder = IcdApiClient::builder(secret_id, secret_pw)
        .token_url(format!("{}/connect/token", server.uri()))
        .api_base_url(server.uri());
    let builder_dbg = format!("{builder:?}");
    assert!(builder_dbg.contains("IcdApiClientBuilder"));
    assert!(builder_dbg.contains("<redacted>"));
    assert!(builder_dbg.contains("has_http_client: false"));
    assert!(builder_dbg.contains("<none>"));
    assert!(!builder_dbg.contains(secret_id));
    assert!(!builder_dbg.contains(secret_pw));

    let client = builder.build();
    let before_dbg = format!("{client:?}");
    assert!(before_dbg.contains("IcdApiClient"));
    assert!(before_dbg.contains("<redacted>"));
    assert!(before_dbg.contains("<none>"));
    assert!(!before_dbg.contains(secret_id));
    assert!(!before_dbg.contains(secret_pw));

    let entity = client.entity("900000003").await.unwrap();
    assert_eq!(entity.title.value, "Example category");

    let after_dbg = format!("{client:?}");
    assert!(after_dbg.contains("<cached redacted>"));
    assert!(!after_dbg.contains(secret_id));
    assert!(!after_dbg.contains(secret_pw));
    assert!(!after_dbg.contains(secret_token));

    let local = IcdApiClient::local(server.uri()).build();
    let local_dbg = format!("{local:?}");
    assert!(local_dbg.contains("oauth: None"));
}

#[tokio::test]
async fn concurrent_requests_share_single_token_fetch() {
    let server = MockServer::start().await;
    mount_token_endpoint(&server, 3600).await;
    Mock::given(method("GET"))
        .and(path("/icd/entity/900000003"))
        .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
            "@id": "http://id.who.int/icd/entity/900000003",
            "title": { "@value": "Example category" }
        })))
        .expect(8)
        .mount(&server)
        .await;

    let client = std::sync::Arc::new(test_client(&server));
    let mut handles = Vec::with_capacity(8);
    for _ in 0..8_usize {
        let client = std::sync::Arc::clone(&client);
        handles.push(tokio::spawn(
            async move { client.entity("900000003").await },
        ));
    }

    for handle in handles {
        let entity = handle.await.unwrap().unwrap();
        assert_eq!(entity.title.value, "Example category");
    }
    assert_eq!(token_hits(&server).await, 1);
}

/// Answers the first token request with `stale` and later ones with `fresh`.
async fn mount_rotating_tokens(server: &MockServer) {
    for (token, times) in [("stale", Some(1_u64)), ("fresh", None)] {
        let mock = Mock::given(method("POST"))
            .and(path("/connect/token"))
            .and(TokenFormMatcher::new(
                "test-client-id",
                "test-client-secret",
            ))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "access_token": token,
                "expires_in": 3600_u64,
            })));
        match times {
            Some(times) => mock.up_to_n_times(times).mount(server).await,
            None => mock.mount(server).await,
        }
    }
}

#[tokio::test]
async fn concurrently_rejected_token_is_refreshed_once() {
    let server = MockServer::start().await;
    mount_rotating_tokens(&server).await;
    Mock::given(header("Authorization", "Bearer stale"))
        .respond_with(ResponseTemplate::new(401).set_delay(Duration::from_millis(100)))
        .mount(&server)
        .await;
    Mock::given(header("Authorization", "Bearer fresh"))
        .respond_with(ResponseTemplate::new(200).set_body_string(FIXTURE_ENTITY))
        .mount(&server)
        .await;

    let client = std::sync::Arc::new(test_client(&server));
    let mut handles = Vec::new();
    for _ in 0..8_usize {
        let client = std::sync::Arc::clone(&client);
        handles.push(tokio::spawn(async move { client.entity("1").await }));
    }
    for handle in handles {
        assert_eq!(handle.await.unwrap().unwrap().title.value, "Example");
    }
    assert_eq!(token_hits(&server).await, 2);
}

#[tokio::test]
async fn the_next_call_does_not_reuse_a_rejected_retry_token() {
    let server = MockServer::start().await;
    for token in ["first", "second", "third"] {
        Mock::given(method("POST"))
            .and(path("/connect/token"))
            .and(TokenFormMatcher::new(
                "test-client-id",
                "test-client-secret",
            ))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
                "access_token": token, "expires_in": 3600_u64,
            })))
            .up_to_n_times(1)
            .mount(&server)
            .await;
        let response = if token == "third" {
            ResponseTemplate::new(200).set_body_string(FIXTURE_ENTITY)
        } else {
            ResponseTemplate::new(401)
        };
        Mock::given(header("Authorization", format!("Bearer {token}").as_str()))
            .respond_with(response)
            .expect(1)
            .mount(&server)
            .await;
    }
    let client = test_client(&server);
    assert_eq!(client.entity("1").await.unwrap_err().status(), Some(401));
    assert_eq!(token_hits(&server).await, 2);
    assert_eq!(client.entity("1").await.unwrap().title.value, "Example");
    assert_eq!(token_hits(&server).await, 3);
}

#[tokio::test]
async fn permanent_401_is_retried_once_when_hosted_and_never_when_local() {
    let server = MockServer::start().await;
    mount_token_endpoint(&server, 3600).await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(401))
        .mount(&server)
        .await;

    let hosted = test_client(&server).entity("1").await.unwrap_err();
    assert_eq!(hosted.status(), Some(401));
    assert_eq!(token_hits(&server).await, 2);
    assert_eq!(server.received_requests().await.unwrap().len(), 4);

    server.reset().await;
    Mock::given(method("GET"))
        .respond_with(ResponseTemplate::new(401))
        .mount(&server)
        .await;
    let local = IcdApiClient::local(server.uri()).build();
    assert_eq!(local.entity("1").await.unwrap_err().status(), Some(401));
    assert_eq!(server.received_requests().await.unwrap().len(), 1);
}

#[tokio::test]
async fn token_redirect_is_refused_and_the_secret_is_not_sent_on() {
    let other = MockServer::start().await;
    for status in [301_u16, 302, 303, 307, 308] {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/connect/token"))
            .respond_with(
                ResponseTemplate::new(status)
                    .insert_header("Location", format!("{}/elsewhere", other.uri()).as_str()),
            )
            .mount(&server)
            .await;
        let err = test_client(&server).entity("1").await.unwrap_err();
        assert!(matches!(err, IcdApiError::Auth(_)), "{status}: {err:?}");
        assert_eq!(server.received_requests().await.unwrap().len(), 1);
    }
    assert!(other.received_requests().await.unwrap().is_empty());
}

#[tokio::test]
async fn a_silent_server_times_out_on_both_endpoints() {
    // The operating system completes the connection; nothing ever answers.
    let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let silent = format!("http://{}", listener.local_addr().unwrap());
    let limit = Duration::from_millis(200);

    let local = IcdApiClient::local(&silent)
        .connect_timeout(limit)
        .timeout(limit)
        .build();
    let hosted = IcdApiClient::builder("id", "secret")
        .token_url(format!("{silent}/connect/token"))
        .api_base_url(&silent)
        .timeout(limit)
        .build();
    tokio::time::timeout(Duration::from_secs(20), async {
        match local.entity("1").await {
            Err(IcdApiError::Http(source)) => assert!(source.is_timeout()),
            other => panic!("expected a timeout, got {other:?}"),
        }
        let err = hosted.entity("1").await.unwrap_err();
        assert!(matches!(err, IcdApiError::Auth(_)), "got {err:?}");
    })
    .await
    .unwrap();
}

#[test]
fn timeouts_have_defaults_and_can_be_changed() {
    let builder = IcdApiClient::builder("id", "secret");
    let text = format!("{builder:?}");
    assert!(text.contains("connect_timeout: 10s"), "{text}");
    assert!(text.contains(", timeout: 60s"), "{text}");
    let text = format!(
        "{:?}",
        builder
            .connect_timeout(Duration::from_secs(3))
            .timeout(Duration::from_secs(4))
    );
    assert!(text.contains("connect_timeout: 3s"), "{text}");
    assert!(text.contains(", timeout: 4s"), "{text}");
}

#[tokio::test]
async fn unusable_path_segments_send_nothing() {
    let server = MockServer::start().await;
    let client = IcdApiClient::local(server.uri()).build();
    for bad in ["", ".", ".."] {
        let errors = [
            client.entity(bad).await.unwrap_err(),
            client
                .linearization_entity(bad, "m", "1")
                .await
                .unwrap_err(),
            client
                .linearization_entity("r", bad, "1")
                .await
                .unwrap_err(),
            client
                .linearization_entity("r", "m", bad)
                .await
                .unwrap_err(),
            client
                .linearization_residual_entity(bad, "m", "1", Residual::Other)
                .await
                .unwrap_err(),
            client
                .linearization_residual_entity("r", bad, "1", Residual::Other)
                .await
                .unwrap_err(),
            client
                .linearization_residual_entity("r", "m", bad, Residual::Other)
                .await
                .unwrap_err(),
            client.search(bad, "m", "q").await.unwrap_err(),
            client.search("r", bad, "q").await.unwrap_err(),
            client.code_info(bad, "m", "1A00").await.unwrap_err(),
            client.code_info("r", bad, "1A00").await.unwrap_err(),
            client.code_info("r", "m", bad).await.unwrap_err(),
            client.icd10_category(bad, "A00").await.unwrap_err(),
            client.icd10_category("2016", bad).await.unwrap_err(),
        ];
        for err in errors {
            assert!(matches!(err, IcdApiError::InvalidPathSegment), "{err:?}");
        }
    }
    assert!(server.received_requests().await.unwrap().is_empty());
}

#[tokio::test]
async fn residual_entities_use_their_own_endpoint() {
    let server = MockServer::start().await;
    let client = IcdApiClient::local(server.uri()).build();
    for residual in [Residual::Other, Residual::Unspecified] {
        Mock::given(method("GET"))
            .and(path(format!(
                "/icd/release/11/2024-01/mms/900000003/{}",
                residual.as_str()
            )))
            .respond_with(ResponseTemplate::new(200).set_body_string(FIXTURE_ENTITY))
            .expect(1)
            .mount(&server)
            .await;
        let entity = client
            .linearization_residual_entity("2024-01", "mms", "900000003", residual)
            .await
            .unwrap();
        assert_eq!(entity.title.value, "Example");
    }
}

#[tokio::test]
async fn token_endpoint_rejects_wrong_scope_missing_secret_and_wrong_content_type() {
    let server = MockServer::start().await;
    mount_token_endpoint(&server, 3600).await;
    let url = format!("{}/connect/token", server.uri());
    let http = reqwest::Client::new();

    for (content_type, body) in [
        (
            "application/x-www-form-urlencoded",
            "grant_type=client_credentials&scope=wrong&client_id=test-client-id&client_secret=test-client-secret",
        ),
        (
            "application/x-www-form-urlencoded",
            "grant_type=client_credentials&scope=icdapi_access&client_id=test-client-id",
        ),
        (
            "text/plain",
            "grant_type=client_credentials&scope=icdapi_access&client_id=test-client-id&client_secret=test-client-secret",
        ),
    ] {
        let response = http
            .post(&url)
            .header("Content-Type", content_type)
            .body(body)
            .send()
            .await
            .unwrap();
        assert_eq!(response.status().as_u16(), 404, "{content_type}: {body}");
    }
}

#[tokio::test]
async fn token_request_encodes_spaces_and_reserved_characters_in_credentials() {
    let id = "id with spaces & + = %20";
    let secret = "secret/with+reserved&chars=100%";
    let server = MockServer::start().await;
    mount_token_endpoint_for(&server, id, secret, 3600).await;
    Mock::given(method("GET"))
        .and(path("/icd/entity/900000003"))
        .respond_with(ResponseTemplate::new(200).set_body_string(FIXTURE_ENTITY))
        .mount(&server)
        .await;

    let client = IcdApiClient::builder(id, secret)
        .token_url(format!("{}/connect/token", server.uri()))
        .api_base_url(server.uri())
        .build();
    let entity = client.entity("900000003").await.unwrap();
    assert_eq!(entity.title.value, "Example");
    assert_eq!(token_hits(&server).await, 1);
}

#[test]
fn tls_handshake_negotiates_post_quantum_hybrid() {
    use rustls::client::danger::{HandshakeSignatureValid, ServerCertVerified, ServerCertVerifier};
    use rustls::pki_types::{
        CertificateDer, PrivateKeyDer, PrivatePkcs8KeyDer, ServerName, UnixTime,
    };
    use rustls::{ClientConnection, DigitallySignedStruct, ServerConnection, SignatureScheme};
    use std::sync::Arc;

    // Self-signed ECDSA P-256 test certificate (CN=localhost, SAN=DNS:localhost).
    const TEST_SERVER_CERT_DER: &[u8] = &[
        0x30, 0x82, 0x01, 0x72, 0x30, 0x82, 0x01, 0x18, 0xa0, 0x03, 0x02, 0x01, 0x02, 0x02, 0x14,
        0x59, 0xf8, 0x47, 0x48, 0xb3, 0x72, 0x97, 0xdd, 0xc4, 0x16, 0x83, 0x35, 0x67, 0xf5, 0xf4,
        0xd8, 0xa9, 0xe3, 0xfa, 0x3d, 0x30, 0x0a, 0x06, 0x08, 0x2a, 0x86, 0x48, 0xce, 0x3d, 0x04,
        0x03, 0x02, 0x30, 0x14, 0x31, 0x12, 0x30, 0x10, 0x06, 0x03, 0x55, 0x04, 0x03, 0x0c, 0x09,
        0x6c, 0x6f, 0x63, 0x61, 0x6c, 0x68, 0x6f, 0x73, 0x74, 0x30, 0x1e, 0x17, 0x0d, 0x32, 0x36,
        0x31, 0x32, 0x32, 0x38, 0x31, 0x32, 0x35, 0x31, 0x32, 0x33, 0x5a, 0x17, 0x0d, 0x33, 0x36,
        0x31, 0x32, 0x32, 0x35, 0x31, 0x32, 0x35, 0x31, 0x32, 0x33, 0x5a, 0x30, 0x14, 0x31, 0x12,
        0x30, 0x10, 0x06, 0x03, 0x55, 0x04, 0x03, 0x0c, 0x09, 0x6c, 0x6f, 0x63, 0x61, 0x6c, 0x68,
        0x6f, 0x73, 0x74, 0x30, 0x59, 0x30, 0x13, 0x06, 0x07, 0x2a, 0x86, 0x48, 0xce, 0x3d, 0x02,
        0x01, 0x06, 0x08, 0x2a, 0x86, 0x48, 0xce, 0x3d, 0x03, 0x01, 0x07, 0x03, 0x42, 0x00, 0x04,
        0x5a, 0xc9, 0x51, 0x45, 0x38, 0x3c, 0x0c, 0xb3, 0xa5, 0x3e, 0x03, 0x91, 0x15, 0x07, 0x5d,
        0x2e, 0x4e, 0xb0, 0xf5, 0x9a, 0x3f, 0x03, 0x16, 0xa9, 0x58, 0x37, 0x50, 0x13, 0xd4, 0x3d,
        0x7e, 0xba, 0xa2, 0xd5, 0xbe, 0x55, 0x28, 0x68, 0x7d, 0xcf, 0x9e, 0x25, 0x7f, 0xc7, 0x0b,
        0xff, 0x2c, 0x2b, 0xdf, 0x93, 0x9f, 0x64, 0x9e, 0xb9, 0x90, 0xd7, 0x6c, 0x7a, 0xb6, 0x1d,
        0x54, 0x0d, 0x09, 0xbd, 0xa3, 0x48, 0x30, 0x46, 0x30, 0x1d, 0x06, 0x03, 0x55, 0x1d, 0x0e,
        0x04, 0x16, 0x04, 0x14, 0x74, 0xd5, 0x48, 0xce, 0x32, 0x44, 0x27, 0x3e, 0xe6, 0xc9, 0xd7,
        0x77, 0x83, 0xb6, 0x68, 0x0f, 0xe9, 0x3d, 0xdf, 0x17, 0x30, 0x0f, 0x06, 0x03, 0x55, 0x1d,
        0x13, 0x01, 0x01, 0xff, 0x04, 0x05, 0x30, 0x03, 0x01, 0x01, 0xff, 0x30, 0x14, 0x06, 0x03,
        0x55, 0x1d, 0x11, 0x04, 0x0d, 0x30, 0x0b, 0x82, 0x09, 0x6c, 0x6f, 0x63, 0x61, 0x6c, 0x68,
        0x6f, 0x73, 0x74, 0x30, 0x0a, 0x06, 0x08, 0x2a, 0x86, 0x48, 0xce, 0x3d, 0x04, 0x03, 0x02,
        0x03, 0x48, 0x00, 0x30, 0x45, 0x02, 0x20, 0x1a, 0xc5, 0x68, 0xd1, 0x6d, 0x60, 0xac, 0x61,
        0xb9, 0x0b, 0x56, 0x68, 0x52, 0x5e, 0xcd, 0x56, 0x15, 0x14, 0x06, 0x48, 0xae, 0x68, 0x1e,
        0x6c, 0x56, 0x5d, 0xb2, 0xff, 0xeb, 0x11, 0x2e, 0xdb, 0x02, 0x21, 0x00, 0xf3, 0x12, 0x50,
        0xe6, 0x3e, 0x27, 0x53, 0xf2, 0x02, 0x63, 0x85, 0x92, 0x93, 0xdc, 0xbd, 0x4d, 0x9b, 0x2e,
        0xcf, 0xb0, 0xa0, 0xa7, 0x18, 0x84, 0x32, 0x69, 0xd2, 0xe4, 0x07, 0xf6, 0xd2, 0x39,
    ];
    const TEST_SERVER_KEY_PKCS8_DER: &[u8] = &[
        0x30, 0x81, 0x87, 0x02, 0x01, 0x00, 0x30, 0x13, 0x06, 0x07, 0x2a, 0x86, 0x48, 0xce, 0x3d,
        0x02, 0x01, 0x06, 0x08, 0x2a, 0x86, 0x48, 0xce, 0x3d, 0x03, 0x01, 0x07, 0x04, 0x6d, 0x30,
        0x6b, 0x02, 0x01, 0x01, 0x04, 0x20, 0xb4, 0x46, 0x14, 0x36, 0x5e, 0x68, 0x81, 0x06, 0x70,
        0x5f, 0xc5, 0x75, 0xcb, 0x66, 0x41, 0x3c, 0x89, 0xa4, 0x36, 0x8f, 0x9b, 0xf8, 0x32, 0x8f,
        0x9f, 0xb6, 0x79, 0x2b, 0x6b, 0x82, 0x7e, 0x60, 0xa1, 0x44, 0x03, 0x42, 0x00, 0x04, 0x5a,
        0xc9, 0x51, 0x45, 0x38, 0x3c, 0x0c, 0xb3, 0xa5, 0x3e, 0x03, 0x91, 0x15, 0x07, 0x5d, 0x2e,
        0x4e, 0xb0, 0xf5, 0x9a, 0x3f, 0x03, 0x16, 0xa9, 0x58, 0x37, 0x50, 0x13, 0xd4, 0x3d, 0x7e,
        0xba, 0xa2, 0xd5, 0xbe, 0x55, 0x28, 0x68, 0x7d, 0xcf, 0x9e, 0x25, 0x7f, 0xc7, 0x0b, 0xff,
        0x2c, 0x2b, 0xdf, 0x93, 0x9f, 0x64, 0x9e, 0xb9, 0x90, 0xd7, 0x6c, 0x7a, 0xb6, 0x1d, 0x54,
        0x0d, 0x09, 0xbd,
    ];

    #[derive(Debug)]
    struct PinnedTestCertVerifier(Arc<rustls::crypto::CryptoProvider>);

    impl ServerCertVerifier for PinnedTestCertVerifier {
        fn verify_server_cert(
            &self,
            end_entity: &CertificateDer<'_>,
            _intermediates: &[CertificateDer<'_>],
            _server_name: &ServerName<'_>,
            _ocsp_response: &[u8],
            _now: UnixTime,
        ) -> Result<ServerCertVerified, rustls::Error> {
            assert_eq!(end_entity.as_ref(), TEST_SERVER_CERT_DER);
            Ok(ServerCertVerified::assertion())
        }

        fn verify_tls12_signature(
            &self,
            message: &[u8],
            cert: &CertificateDer<'_>,
            dss: &DigitallySignedStruct,
        ) -> Result<HandshakeSignatureValid, rustls::Error> {
            rustls::crypto::verify_tls12_signature(
                message,
                cert,
                dss,
                &self.0.signature_verification_algorithms,
            )
        }

        fn verify_tls13_signature(
            &self,
            message: &[u8],
            cert: &CertificateDer<'_>,
            dss: &DigitallySignedStruct,
        ) -> Result<HandshakeSignatureValid, rustls::Error> {
            rustls::crypto::verify_tls13_signature(
                message,
                cert,
                dss,
                &self.0.signature_verification_algorithms,
            )
        }

        fn supported_verify_schemes(&self) -> Vec<SignatureScheme> {
            self.0.signature_verification_algorithms.supported_schemes()
        }
    }

    let _client = IcdApiClient::builder("id", "secret").build();
    let provider = rustls::crypto::CryptoProvider::get_default()
        .expect("default rustls CryptoProvider installed")
        .clone();

    let server_config = Arc::new(
        rustls::ServerConfig::builder_with_provider(provider.clone())
            .with_safe_default_protocol_versions()
            .unwrap()
            .with_no_client_auth()
            .with_single_cert(
                vec![CertificateDer::from(TEST_SERVER_CERT_DER)],
                PrivateKeyDer::Pkcs8(PrivatePkcs8KeyDer::from(TEST_SERVER_KEY_PKCS8_DER)),
            )
            .unwrap(),
    );
    let client_config = Arc::new(
        rustls::ClientConfig::builder_with_provider(provider.clone())
            .with_safe_default_protocol_versions()
            .unwrap()
            .dangerous()
            .with_custom_certificate_verifier(Arc::new(PinnedTestCertVerifier(provider)))
            .with_no_client_auth(),
    );

    let mut client =
        ClientConnection::new(client_config, ServerName::try_from("localhost").unwrap()).unwrap();
    let mut server = ServerConnection::new(server_config).unwrap();

    while client.is_handshaking() || server.is_handshaking() {
        let mut buf = Vec::new();
        while client.wants_write() {
            client.write_tls(&mut buf).unwrap();
        }
        if !buf.is_empty() {
            let mut slice = buf.as_slice();
            server.read_tls(&mut slice).unwrap();
            server.process_new_packets().unwrap();
        }
        buf.clear();
        while server.wants_write() {
            server.write_tls(&mut buf).unwrap();
        }
        if !buf.is_empty() {
            let mut slice = buf.as_slice();
            client.read_tls(&mut slice).unwrap();
            client.process_new_packets().unwrap();
        }
    }

    assert_eq!(
        client.protocol_version(),
        Some(rustls::ProtocolVersion::TLSv1_3)
    );
    assert_eq!(
        client.negotiated_key_exchange_group().map(|g| g.name()),
        Some(rustls::NamedGroup::X25519MLKEM768)
    );
    assert_eq!(
        server.negotiated_key_exchange_group().map(|g| g.name()),
        Some(rustls::NamedGroup::X25519MLKEM768)
    );
}

#[tokio::test]
async fn invalid_base_and_token_urls_are_rejected_and_sanitized_in_debug() {
    let server = MockServer::start().await;
    mount_token_endpoint(&server, 3600).await;

    for (suffix, marker) in [
        ("/prefix?key=sample-marker", "sample-marker"),
        ("/prefix#frag-marker", "frag-marker"),
    ] {
        let builder = IcdApiClient::builder("test-client-id", "test-client-secret")
            .token_url(format!("{}/connect/token", server.uri()))
            .api_base_url(format!("{}{suffix}", server.uri()));
        assert!(!format!("{builder:?}").contains(marker));
        let client = builder.build();
        assert!(!format!("{client:?}").contains(marker));
        let err = client.entity("1").await.unwrap_err();
        assert!(matches!(err, IcdApiError::InvalidBaseUrl), "{err:?}");
    }

    for bad_base in [
        "http://localhost:99999",
        "http://[invalid]",
        "http:///user:secret@example.invalid",
        "http://example.invalid:bad",
    ] {
        let builder = IcdApiClient::builder("id", "secret")
            .token_url(format!("{}/connect/token", server.uri()))
            .api_base_url(bad_base);
        assert!(!format!("{builder:?}").contains("user:secret"));
        assert!(matches!(
            builder.build().entity("1").await,
            Err(IcdApiError::InvalidBaseUrl)
        ));
    }

    for bad_base in ["http://user:secret@127.0.0.1:8080", "ftp://example.com"] {
        let builder = IcdApiClient::local(bad_base);
        assert!(!format!("{builder:?}").contains("user:secret"));
        let client = builder.build();
        assert!(!format!("{client:?}").contains("user:secret"));
        assert!(matches!(
            client.entity("1").await,
            Err(IcdApiError::InvalidBaseUrl)
        ));
    }

    for bad_token in [
        format!("{}/connect/token?key=token-marker", server.uri()),
        format!("{}/connect/token#frag-marker", server.uri()),
        "http://user:toksecret@127.0.0.1:8080/connect/token".to_string(),
    ] {
        let builder = IcdApiClient::builder("test-client-id", "test-client-secret")
            .token_url(bad_token)
            .api_base_url(server.uri());
        let b_dbg = format!("{builder:?}");
        assert!(
            !b_dbg.contains("token-marker")
                && !b_dbg.contains("frag-marker")
                && !b_dbg.contains("toksecret")
        );
        let client = builder.build();
        let c_dbg = format!("{client:?}");
        assert!(
            !c_dbg.contains("token-marker")
                && !c_dbg.contains("frag-marker")
                && !c_dbg.contains("toksecret")
        );
        assert!(matches!(
            client.entity("1").await,
            Err(IcdApiError::Auth(_))
        ));
    }

    assert!(server.received_requests().await.unwrap().is_empty());
}

#[tokio::test]
async fn request_url_and_token_body_enforce_encoded_byte_limits() {
    const URL_LIMIT: usize = 8 * 1024;
    let server = MockServer::start().await;
    let client = IcdApiClient::local(server.uri()).build();

    let prefix_len = format!("{}/icd/entity/search?q=", server.uri()).len();
    let max_query_len = URL_LIMIT - prefix_len;
    let exact_query = "a".repeat(max_query_len);
    Mock::given(method("GET"))
        .and(path("/icd/entity/search"))
        .respond_with(ResponseTemplate::new(200).set_body_string(r#"{"destinationEntities":[]}"#))
        .mount(&server)
        .await;
    assert!(client.entity_search(&exact_query).await.is_ok());

    let over_query = "a".repeat(max_query_len + 1);
    assert!(matches!(
        client.entity_search(&over_query).await,
        Err(IcdApiError::RequestTooLarge { limit: URL_LIMIT })
    ));

    // Raw length < URL_LIMIT, but percent-encoding expands each '&' to 3 bytes.
    let expanded_query = "&".repeat(max_query_len.div_ceil(3).checked_add(1).unwrap());
    assert!(expanded_query.len() < URL_LIMIT);
    assert!(matches!(
        client.entity_search(&expanded_query).await,
        Err(IcdApiError::RequestTooLarge { limit: URL_LIMIT })
    ));

    // A Unicode prefix expands when the HTTP client serializes the URL.
    let base = format!("{}/{}", server.uri(), "é".repeat(1500));
    assert!(base.len() < URL_LIMIT);
    let hosted = IcdApiClient::builder("id", "secret")
        .token_url(format!("{}/connect/token", server.uri()))
        .api_base_url(base)
        .build();
    assert!(matches!(
        hosted.entity("1").await,
        Err(IcdApiError::RequestTooLarge { limit: URL_LIMIT })
    ));

    let cluster = format!("8B20{}", "&XK8G".repeat(2000)).parse().unwrap();
    assert!(matches!(
        client.code_info_cluster("latest", "mms", &cluster).await,
        Err(IcdApiError::RequestTooLarge { limit: URL_LIMIT })
    ));

    let hosted = IcdApiClient::builder("id", "secret")
        .token_url(format!("{}/{}", server.uri(), "a".repeat(URL_LIMIT)))
        .api_base_url(server.uri())
        .build();
    assert!(matches!(
        hosted.entity("1").await,
        Err(IcdApiError::Auth(message)) if message == "token URL exceeds 8192 bytes"
    ));
    assert_eq!(server.received_requests().await.unwrap().len(), 1);

    // Oversized credentials fail with Auth before sending any token request.
    let huge_secret = "s".repeat(16 * 1024);
    let hosted = IcdApiClient::builder("id", huge_secret)
        .token_url(format!("{}/connect/token", server.uri()))
        .api_base_url(server.uri())
        .build();
    assert!(matches!(
        hosted.entity("1").await,
        Err(IcdApiError::Auth(_))
    ));
    assert_eq!(token_hits(&server).await, 0);
}
