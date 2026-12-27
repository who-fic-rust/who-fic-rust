//! Shared configuration for the two runnable ICD-API examples.

use std::env::VarError;
use who_fic_icd_api::{IcdApiClient, IcdApiClientBuilder};

pub fn builder_from_env(
    get: impl Fn(&'static str) -> Result<String, VarError>,
) -> Result<IcdApiClientBuilder, String> {
    // Only an unset variable counts as absent. Never echo credentials in errors.
    let read = |name| match get(name) {
        Ok(value) if !value.trim().is_empty() => Ok(Some(value)),
        Err(VarError::NotPresent) => Ok(None),
        _ => Err(format!("{name} must be nonblank Unicode or unset")),
    };
    let id = read("WHO_ICD_API_CLIENT_ID")?;
    let secret = read("WHO_ICD_API_CLIENT_SECRET")?;
    let base = read("WHO_ICD_API_BASE_URL")?;

    match (id, secret, base) {
        (Some(id), Some(secret), None) => Ok(IcdApiClient::builder(id, secret)),
        (None, None, Some(base)) => {
            let valid = reqwest::Url::parse(&base).is_ok_and(|url| {
                matches!(url.scheme(), "http" | "https")
                    && url.has_host()
                    && url.username().is_empty()
                    && url.password().is_none()
                    && url.query().is_none()
                    && url.fragment().is_none()
            });
            if !valid {
                return Err("WHO_ICD_API_BASE_URL must be an HTTP(S) deployment URL without credentials, query or fragment".into());
            }
            Ok(IcdApiClient::local(base))
        }
        _ => Err("set WHO_ICD_API_CLIENT_ID and WHO_ICD_API_CLIENT_SECRET together for hosted access, or only WHO_ICD_API_BASE_URL for local access".into()),
    }
}
