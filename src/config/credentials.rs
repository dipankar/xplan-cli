//! Secure credential storage using OS keyring

use serde::{Deserialize, Serialize};

use super::ConfigError;

const SERVICE_NAME: &str = "xplan-cli";

/// Stored credentials for Xplan API
#[derive(Debug, Clone, Serialize, Deserialize)]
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
    /// Load credentials from secure storage
    pub fn load() -> Result<Self, ConfigError> {
        let entry = keyring::Entry::new(SERVICE_NAME, "credentials")
            .map_err(|e| ConfigError::Keyring(e.to_string()))?;

        match entry.get_password() {
            Ok(json) => {
                serde_json::from_str(&json)
                    .map_err(|e| ConfigError::Invalid(e.to_string()))
            }
            Err(keyring::Error::NoEntry) => Ok(Self::default()),
            Err(e) => Err(ConfigError::Keyring(e.to_string())),
        }
    }

    /// Save credentials to secure storage
    pub fn save(&self) -> Result<(), ConfigError> {
        let entry = keyring::Entry::new(SERVICE_NAME, "credentials")
            .map_err(|e| ConfigError::Keyring(e.to_string()))?;

        let json = serde_json::to_string(self)
            .map_err(|e| ConfigError::Invalid(e.to_string()))?;

        entry.set_password(&json)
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
