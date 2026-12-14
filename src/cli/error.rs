//! Error contract: exit codes and machine-readable error output.
//!
//! | Exit code | Meaning                         |
//! |-----------|---------------------------------|
//! | 0         | Success                         |
//! | 1         | General or API error            |
//! | 2         | Usage error (bad arguments)     |
//! | 3         | Authentication or configuration |
//! | 4         | Not found                       |
//! | 5         | Rate limited                    |
//! | 6         | Network error or timeout        |

use serde_json::json;

use crate::api::ApiError;
use crate::config::ConfigError;

use super::OutputFormat;

pub const EXIT_OK: i32 = 0;
pub const EXIT_GENERAL: i32 = 1;
pub const EXIT_USAGE: i32 = 2;
pub const EXIT_AUTH: i32 = 3;
pub const EXIT_NOT_FOUND: i32 = 4;
pub const EXIT_RATE_LIMITED: i32 = 5;
pub const EXIT_NETWORK: i32 = 6;

/// An error caused by invalid user input that clap could not catch
/// (e.g. an unknown enum value passed as a free-form string).
#[derive(Debug, thiserror::Error)]
#[error("{0}")]
pub struct UsageError(pub String);

/// Shorthand for returning a usage error from a command.
pub fn usage(msg: impl Into<String>) -> anyhow::Error {
    UsageError(msg.into()).into()
}

/// Classified error: stable code string, exit code and optional hint.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Classified {
    pub code: &'static str,
    pub exit_code: i32,
    pub hint: Option<&'static str>,
}

fn classify_api(e: &ApiError) -> Classified {
    let (code, exit_code, hint) = match e {
        ApiError::AuthRequired => (
            "auth_required",
            EXIT_AUTH,
            Some("Run 'xplan auth login --api-key <APP_ID> --api-secret <SECRET>' or set XPLAN_API_KEY and XPLAN_API_SECRET"),
        ),
        ApiError::AuthFailed(_) => ("auth_failed", EXIT_AUTH, Some("Check your credentials with 'xplan auth status'")),
        ApiError::TokenExpired => ("token_expired", EXIT_AUTH, Some("Run 'xplan auth login' again")),
        ApiError::AccessDenied(_) => ("access_denied", EXIT_AUTH, None),
        ApiError::NotFound(_) => ("not_found", EXIT_NOT_FOUND, Some("Use 'xplan client search' to find IDs")),
        ApiError::Validation(_) => ("validation_error", EXIT_GENERAL, None),
        ApiError::RateLimited(_) => ("rate_limited", EXIT_RATE_LIMITED, Some("Wait and retry later")),
        ApiError::Server(_) => ("server_error", EXIT_GENERAL, None),
        ApiError::Network(err) if err.is_decode() => ("invalid_response", EXIT_GENERAL, None),
        ApiError::Network(_) => ("network_error", EXIT_NETWORK, Some("Check connectivity and api.base_url")),
        ApiError::Serialization(_) => ("invalid_response", EXIT_GENERAL, None),
        ApiError::Mock(_) => ("unsupported_in_mock_mode", EXIT_GENERAL, None),
    };
    Classified {
        code,
        exit_code,
        hint,
    }
}

/// Classify an error by walking its cause chain.
pub fn classify(err: &anyhow::Error) -> Classified {
    for cause in err.chain() {
        if let Some(api) = cause.downcast_ref::<ApiError>() {
            return classify_api(api);
        }
        if cause.downcast_ref::<UsageError>().is_some() {
            return Classified {
                code: "usage_error",
                exit_code: EXIT_USAGE,
                hint: Some("See 'xplan --help'"),
            };
        }
        if let Some(cfg) = cause.downcast_ref::<ConfigError>() {
            let hint = match cfg {
                ConfigError::Keyring(_) => {
                    Some("Is the OS keyring (Secret Service / Keychain) available?")
                }
                _ => Some("Check 'xplan config show' and 'xplan config path'"),
            };
            return Classified {
                code: "config_error",
                exit_code: EXIT_AUTH,
                hint,
            };
        }
        if let Some(req) = cause.downcast_ref::<reqwest::Error>() {
            if !req.is_decode() {
                return Classified {
                    code: "network_error",
                    exit_code: EXIT_NETWORK,
                    hint: None,
                };
            }
        }
    }
    Classified {
        code: "error",
        exit_code: EXIT_GENERAL,
        hint: None,
    }
}

/// Render an error for stderr. JSON formats get a single JSON object.
pub fn render(err: &anyhow::Error, format: OutputFormat) -> String {
    let c = classify(err);
    let message = format!("{:#}", err);
    match format {
        OutputFormat::Json | OutputFormat::JsonCompact => {
            let mut obj = json!({ "error": { "code": c.code, "message": message } });
            if let Some(hint) = c.hint {
                obj["error"]["hint"] = json!(hint);
            }
            obj.to_string()
        }
        _ => match c.hint {
            Some(hint) => format!("Error: {message}\nHint: {hint}"),
            None => format!("Error: {message}"),
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn api_errors_map_to_exit_codes() {
        let cases = [
            (ApiError::AuthRequired, EXIT_AUTH, "auth_required"),
            (ApiError::NotFound("x".into()), EXIT_NOT_FOUND, "not_found"),
            (ApiError::RateLimited(3), EXIT_RATE_LIMITED, "rate_limited"),
            (
                ApiError::Server("boom".into()),
                EXIT_GENERAL,
                "server_error",
            ),
            (
                ApiError::Validation("bad".into()),
                EXIT_GENERAL,
                "validation_error",
            ),
        ];
        for (e, code, name) in cases {
            let c = classify(&anyhow::Error::from(e));
            assert_eq!(c.exit_code, code);
            assert_eq!(c.code, name);
        }
    }

    #[test]
    fn usage_and_config_errors() {
        assert_eq!(classify(&usage("bad flag")).exit_code, EXIT_USAGE);
        let cfg = anyhow::Error::from(ConfigError::Invalid("x".into()));
        assert_eq!(classify(&cfg).exit_code, EXIT_AUTH);
        assert_eq!(classify(&anyhow::anyhow!("other")).exit_code, EXIT_GENERAL);
    }

    #[test]
    fn context_does_not_hide_classification() {
        let e = anyhow::Error::from(ApiError::NotFound("C9".into())).context("loading client");
        assert_eq!(classify(&e).exit_code, EXIT_NOT_FOUND);
    }

    #[test]
    fn json_render_is_single_object() {
        let e = anyhow::Error::from(ApiError::NotFound("Client C9 not found".into()));
        let out = render(&e, OutputFormat::Json);
        let v: serde_json::Value = serde_json::from_str(&out).unwrap();
        assert_eq!(v["error"]["code"], "not_found");
        assert!(v["error"]["message"].as_str().unwrap().contains("C9"));
        assert!(v["error"]["hint"].is_string());
        assert!(!out.contains('\n'));
    }

    #[test]
    fn text_render_has_prefix() {
        let out = render(&anyhow::anyhow!("nope"), OutputFormat::Table);
        assert_eq!(out, "Error: nope");
    }
}
