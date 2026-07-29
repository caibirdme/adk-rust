//! Base URL validation shared by every client in this crate.
//!
//! The default model client permits private-network HTTP routers. Files and
//! Managed Agents retain stricter transport rules because their custom base
//! URLs are not model-routing endpoints.

use crate::error::{Error, Result};

/// Validate a model-routing URL.
///
/// Both `https://` and `http://` are accepted so private-network routers can be
/// used. Other schemes and unparseable input are rejected.
pub(crate) fn validate_model_url(api_url: &str) -> Result<()> {
    let parsed = url::Url::parse(api_url).map_err(|e| {
        Error::validation(
            format!(
                "API URL '{api_url}' is not a valid absolute URL ({e}). \
                 Provide a full URL such as https://api.anthropic.com or \
                 http://router.internal."
            ),
            Some("api_url".to_string()),
        )
    })?;

    if matches!(parsed.scheme(), "http" | "https") {
        return Ok(());
    }

    Err(Error::validation(
        format!(
            "API URL '{api_url}' uses unsupported scheme '{}'. Use http:// or https://.",
            parsed.scheme()
        ),
        Some("api_url".to_string()),
    ))
}

/// Reject non-loopback base URLs that would transmit an API key in cleartext.
#[cfg(any(feature = "files", feature = "managed-agents", test))]
pub(crate) fn validate_base_url(base_url: &str) -> Result<()> {
    let parsed = url::Url::parse(base_url).map_err(|e| {
        Error::validation(
            format!(
                "base URL '{base_url}' is not a valid absolute URL ({e}). \
                 Provide a full URL such as https://api.anthropic.com."
            ),
            Some("base_url".to_string()),
        )
    })?;

    if parsed.scheme().eq_ignore_ascii_case("https")
        || parsed.scheme().eq_ignore_ascii_case("http") && is_loopback_host(&parsed)
    {
        return Ok(());
    }

    Err(Error::validation(
        format!(
            "base URL '{base_url}' uses scheme '{}', which would send the Anthropic API key \
             over an unencrypted connection. Use https://, or http:// with a loopback host \
             (localhost, 127.0.0.1, [::1]) for local development.",
            parsed.scheme()
        ),
        Some("base_url".to_string()),
    ))
}

#[cfg(any(feature = "files", feature = "managed-agents", test))]
fn is_loopback_host(url: &url::Url) -> bool {
    match url.host() {
        Some(url::Host::Domain(domain)) => domain.eq_ignore_ascii_case("localhost"),
        Some(url::Host::Ipv4(addr)) => addr.is_loopback(),
        Some(url::Host::Ipv6(addr)) => addr.is_loopback(),
        None => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_validate_base_url_accepts_https() {
        assert!(validate_base_url("https://api.anthropic.com").is_ok());
    }

    #[test]
    fn test_validate_base_url_accepts_http() {
        for url in ["http://localhost:8080", "http://127.0.0.1:8080", "http://[::1]:8080"] {
            assert!(validate_base_url(url).is_ok(), "http url {url} should be accepted");
        }
    }

    #[test]
    fn test_validate_model_url_accepts_non_loopback_http() {
        assert!(validate_model_url("http://gateway.internal.example.com").is_ok());
    }

    #[test]
    fn test_validate_base_url_rejects_non_loopback_http() {
        let err = validate_base_url("http://gateway.internal.example.com")
            .expect_err("non-loopback HTTP base URL must be rejected");
        assert!(err.is_validation(), "expected a validation error, got {err}");
    }

    #[test]
    fn test_validate_base_url_rejects_other_schemes_and_garbage() {
        for url in ["ftp://files.example.com", "ws://gateway.example.com", "not-a-url"] {
            let err = validate_base_url(url).expect_err("{url} must be rejected");
            assert!(err.is_validation(), "expected a validation error for {url}, got {err}");
        }
    }
}
