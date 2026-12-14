//! Secure credential storage using OS keyring

use serde::{Deserialize, Serialize};

use super::ConfigError;

const SERVICE_NAME: &str = "xplan-cli";

/// Stored credentials for Xplan API
///
/// `Debug` is implemented manually so secrets are never printed.
#[derive(Clone, Serialize, Deserialize)]
pub struct Credentials {
    /// OAuth App ID
    pub app_id: Option<String>,

    /// OAuth App Secret
    pub app_secret: Option<String>,

    /// Access token
    pub access_token: Option<String>,

    /// Refresh token
    pub refresh_token: Option<String>,

    /// Token expiry timestamp (Unix epoch)
    pub expires_at: Option<i64>,

    /// Basic auth username
    pub username: Option<String>,

    /// 2FA TOTP secret
    pub totp_secret: Option<String>,

    /// Authentication method
    pub auth_method: AuthMethod,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, Default, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum AuthMethod {
    #[default]
    None,
    OAuth,
    Basic,
    ApiKey,
}

impl std::fmt::Debug for Credentials {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        fn redact(v: &Option<String>) -> &'static str {
            if v.is_some() {
                "<redacted>"
            } else {
                "None"
            }
        }
        f.debug_struct("Credentials")
            .field("app_id", &self.app_id)
            .field("app_secret", &redact(&self.app_secret))
            .field("access_token", &redact(&self.access_token))
            .field("refresh_token", &redact(&self.refresh_token))
            .field("expires_at", &self.expires_at)
            .field("username", &self.username)
            .field("totp_secret", &redact(&self.totp_secret))
            .field("auth_method", &self.auth_method)
            .finish()
    }
}

impl Default for Credentials {
    fn default() -> Self {
        Self {
            app_id: None,
            app_secret: None,
            access_token: None,
            refresh_token: None,
            expires_at: None,
            username: None,
            totp_secret: None,
            auth_method: AuthMethod::None,
        }
    }
}

impl Credentials {
    /// Build API-key credentials from `XPLAN_API_KEY` and `XPLAN_API_SECRET`,
    /// if both are set and non-empty.
    pub fn from_env() -> Option<Self> {
        Self::from_env_vars(
            std::env::var("XPLAN_API_KEY").ok(),
            std::env::var("XPLAN_API_SECRET").ok(),
        )
    }

    fn from_env_vars(key: Option<String>, secret: Option<String>) -> Option<Self> {
        match (key, secret) {
            (Some(k), Some(s)) if !k.is_empty() && !s.is_empty() => Some(Self {
                app_id: Some(k),
                app_secret: Some(s),
                auth_method: AuthMethod::ApiKey,
                ..Self::default()
            }),
            _ => None,
        }
    }

    /// Load credentials from secure storage
    pub fn load() -> Result<Self, ConfigError> {
        let entry = keyring::Entry::new(SERVICE_NAME, "credentials")
            .map_err(|e| ConfigError::Keyring(e.to_string()))?;

        match entry.get_password() {
            Ok(json) => {
                serde_json::from_str(&json).map_err(|e| ConfigError::Invalid(e.to_string()))
            }
            Err(keyring::Error::NoEntry) => Ok(Self::default()),
            Err(e) => Err(ConfigError::Keyring(e.to_string())),
        }
    }

    /// Save credentials to secure storage
    pub fn save(&self) -> Result<(), ConfigError> {
        let entry = keyring::Entry::new(SERVICE_NAME, "credentials")
            .map_err(|e| ConfigError::Keyring(e.to_string()))?;

        let json = serde_json::to_string(self).map_err(|e| ConfigError::Invalid(e.to_string()))?;

        entry
            .set_password(&json)
            .map_err(|e| ConfigError::Keyring(e.to_string()))?;

        Ok(())
    }

    /// Delete stored credentials
    pub fn delete() -> Result<(), ConfigError> {
        let entry = keyring::Entry::new(SERVICE_NAME, "credentials")
            .map_err(|e| ConfigError::Keyring(e.to_string()))?;

        match entry.delete_credential() {
            Ok(_) => Ok(()),
            Err(keyring::Error::NoEntry) => Ok(()),
            Err(e) => Err(ConfigError::Keyring(e.to_string())),
        }
    }

    /// Check if credentials are configured
    pub fn is_configured(&self) -> bool {
        self.auth_method != AuthMethod::None
    }

    /// Check if access token is expired
    pub fn is_token_expired(&self) -> bool {
        match self.expires_at {
            Some(expires_at) => {
                let now = chrono::Utc::now().timestamp();
                // Consider expired if less than 60 seconds remaining
                now >= expires_at - 60
            }
            None => true,
        }
    }

    /// Check if we have a valid access token
    pub fn has_valid_token(&self) -> bool {
        self.access_token.is_some() && !self.is_token_expired()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn env_credentials_need_both_values() {
        assert!(Credentials::from_env_vars(Some("id".into()), None).is_none());
        assert!(Credentials::from_env_vars(Some("".into()), Some("s".into())).is_none());
        let c = Credentials::from_env_vars(Some("id".into()), Some("s".into())).unwrap();
        assert_eq!(c.auth_method, AuthMethod::ApiKey);
        assert_eq!(c.app_id.as_deref(), Some("id"));
    }

    #[test]
    fn debug_output_redacts_secrets() {
        let c = Credentials::from_env_vars(Some("id".into()), Some("topsecret".into())).unwrap();
        assert!(!format!("{:?}", c).contains("topsecret"));
    }
}
