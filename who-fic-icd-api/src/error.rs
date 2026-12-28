//! [`IcdApiError`], the single error type returned by every fallible
//! [`crate::IcdApiClient`] method.

use std::fmt;

/// An error returned by an [`crate::IcdApiClient`] operation.
///
/// `#[non_exhaustive]` so new variants can be added without a breaking
/// change. Implements [`std::error::Error`], so it composes with `?` and
/// error-reporting crates the normal way.
///
/// ```
/// use who_fic_icd_api::IcdApiError;
///
/// let err = IcdApiError::Status { status: 404, body: "not found".to_string() };
/// match err {
///     IcdApiError::Status { status, .. } => assert_eq!(status, 404),
///     _ => unreachable!(),
/// }
/// ```
#[non_exhaustive]
pub enum IcdApiError {
    /// Fetching or refreshing the OAuth2 access token failed — a transport
    /// error talking to the token endpoint, a non-2xx response from it, or
    /// a token response body that didn't parse as expected. A redirect from
    /// the token endpoint counts as a non-2xx response. The message
    /// describes what went wrong.
    Auth(String),
    /// A transport-level error (connection, TLS, timeout, ...) from
    /// `reqwest` while making an API request.
    Http(reqwest::Error),
    /// The API responded with a non-2xx HTTP status. `body` is the raw
    /// response body (which may be empty, plain text, or a WHO error JSON
    /// payload — this crate does not attempt to parse it further).
    Status {
        /// The HTTP status code, e.g. `404`.
        status: u16,
        /// The raw response body.
        body: String,
    },
    /// The response body did not deserialize into the expected shape.
    Decode(serde_json::Error),
    /// The response exceeded the configured byte limit.
    ResponseTooLarge {
        /// Maximum permitted response size in bytes.
        limit: usize,
    },
    /// The response buffer could not be allocated.
    ResponseAllocation,
    /// A release, linearization, ID or code argument was empty, `.` or `..`,
    /// which would address a different endpoint. No request was sent.
    InvalidPathSegment,
    /// `api_base_url` was not an `http://` or `https://` URL with a host and
    /// no embedded credentials, query or fragment. No request was sent.
    InvalidBaseUrl,
    /// The encoded request URL exceeded the configured byte limit. No request
    /// was sent.
    RequestTooLarge {
        /// Maximum permitted request URL size in bytes.
        limit: usize,
    },
    /// The request URL buffer could not be allocated. No request was sent.
    RequestAllocation,
}

impl IcdApiError {
    /// Returns the HTTP status code when this error is [`IcdApiError::Status`].
    ///
    /// ```
    /// use who_fic_icd_api::IcdApiError;
    ///
    /// let status_err = IcdApiError::Status {
    ///     status: 404,
    ///     body: String::new(),
    /// };
    /// assert_eq!(status_err.status(), Some(404));
    /// assert_eq!(IcdApiError::ResponseAllocation.status(), None);
    /// ```
    pub fn status(&self) -> Option<u16> {
        match self {
            Self::Status { status, .. } => Some(*status),
            _ => None,
        }
    }
}

// Keep diagnostic output independent of server-controlled text.
impl fmt::Debug for IcdApiError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, f)
    }
}

impl fmt::Display for IcdApiError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Auth(message) => write!(f, "WHO ICD-API authentication failed: {message}"),
            Self::Http(_) => f.write_str("WHO ICD-API request failed"),
            Self::Status { status, .. } => write!(f, "WHO ICD-API returned HTTP {status}"),
            Self::Decode(source) => write!(
                f,
                "failed to decode WHO ICD-API response: line {}, column {}",
                source.line(),
                source.column()
            ),
            Self::ResponseTooLarge { limit } => write!(f, "response exceeds {limit} bytes"),
            Self::ResponseAllocation => f.write_str("cannot allocate response buffer"),
            Self::InvalidPathSegment => {
                f.write_str("a path argument must not be empty, \".\" or \"..\"")
            }
            Self::InvalidBaseUrl => f.write_str(
                "API base URL must be an HTTP or HTTPS URL without credentials, query or fragment",
            ),
            Self::RequestTooLarge { limit } => {
                write!(f, "request URL exceeds {limit} bytes")
            }
            Self::RequestAllocation => f.write_str("cannot allocate request buffer"),
        }
    }
}

impl std::error::Error for IcdApiError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Http(source) => Some(source),
            Self::Decode(source) => Some(source),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::error::Error;

    #[test]
    fn displays_and_chains_sources() {
        let http = IcdApiError::Http(
            reqwest::Client::new()
                .get("invalid url")
                .build()
                .unwrap_err(),
        );
        assert_eq!(http.to_string(), "WHO ICD-API request failed");
        assert_eq!(format!("{http:?}"), http.to_string());
        assert_eq!(http.status(), None);
        assert!(http.source().is_some());

        let auth = IcdApiError::Auth("nope".into());
        assert_eq!(auth.to_string(), "WHO ICD-API authentication failed: nope");
        assert_eq!(format!("{auth:?}"), auth.to_string());
        assert_eq!(auth.status(), None);
        assert!(auth.source().is_none());

        let status = IcdApiError::Status {
            status: 404,
            body: "gone".into(),
        };
        assert_eq!(status.to_string(), "WHO ICD-API returned HTTP 404");
        assert_eq!(format!("{status:?}"), status.to_string());
        assert_eq!(status.status(), Some(404));
        assert!(status.source().is_none());

        let decode = IcdApiError::Decode(serde_json::from_str::<u8>("x").unwrap_err());
        assert!(
            decode
                .to_string()
                .starts_with("failed to decode WHO ICD-API response: ")
        );
        assert_eq!(format!("{decode:?}"), decode.to_string());
        assert_eq!(decode.status(), None);
        assert!(decode.source().is_some());

        let too_large = IcdApiError::ResponseTooLarge { limit: 64 };
        assert_eq!(too_large.to_string(), "response exceeds 64 bytes");
        assert_eq!(format!("{too_large:?}"), too_large.to_string());
        assert_eq!(too_large.status(), None);
        assert!(too_large.source().is_none());

        let alloc = IcdApiError::ResponseAllocation;
        assert_eq!(alloc.to_string(), "cannot allocate response buffer");
        assert_eq!(format!("{alloc:?}"), alloc.to_string());
        assert_eq!(alloc.status(), None);
        assert!(alloc.source().is_none());

        let segment = IcdApiError::InvalidPathSegment;
        assert_eq!(
            segment.to_string(),
            "a path argument must not be empty, \".\" or \"..\""
        );
        assert_eq!(format!("{segment:?}"), segment.to_string());
        assert_eq!(segment.status(), None);
        assert!(segment.source().is_none());

        let base = IcdApiError::InvalidBaseUrl;
        assert_eq!(
            base.to_string(),
            "API base URL must be an HTTP or HTTPS URL without credentials, query or fragment"
        );
        assert_eq!(format!("{base:?}"), base.to_string());
        assert_eq!(base.status(), None);
        assert!(base.source().is_none());

        let req_too_large = IcdApiError::RequestTooLarge { limit: 8192 };
        assert_eq!(req_too_large.to_string(), "request URL exceeds 8192 bytes");
        assert_eq!(format!("{req_too_large:?}"), req_too_large.to_string());
        assert_eq!(req_too_large.status(), None);
        assert!(req_too_large.source().is_none());

        let req_alloc = IcdApiError::RequestAllocation;
        assert_eq!(req_alloc.to_string(), "cannot allocate request buffer");
        assert_eq!(format!("{req_alloc:?}"), req_alloc.to_string());
        assert_eq!(req_alloc.status(), None);
        assert!(req_alloc.source().is_none());
    }
}
