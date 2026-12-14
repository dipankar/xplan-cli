//! Authentication handling for Xplan API

use base64::Engine;
use reqwest::RequestBuilder;

use super::ApiError;
use crate::config::{AuthMethod, Credentials};

/// Authentication handler
pub struct AuthHandler {
    credentials: Credentials,
}

impl AuthHandler {
    pub fn new(credentials: Credentials) -> Self {
        Self { credentials }
    }

    /// Apply authentication to a request
    pub fn apply_auth(&self, request: RequestBuilder) -> Result<RequestBuilder, ApiError> {
        match self.credentials.auth_method {
            AuthMethod::None => {
                // No authentication configured
                Ok(request)
            }
            AuthMethod::OAuth => {
                // OAuth Bearer token
                if let Some(ref token) = self.credentials.access_token {
                    if self.credentials.is_token_expired() {
                        return Err(ApiError::TokenExpired);
                    }
                    Ok(request.bearer_auth(token))
                } else {
                    Err(ApiError::AuthRequired)
                }
            }
            AuthMethod::Basic => {
                // Basic auth with optional 2FA
                if let Some(ref username) = self.credentials.username {
                    // For basic auth, we need the access token as password
                    // (after initial login)
                    if let Some(ref token) = self.credentials.access_token {
                        let auth = format!("{}:{}", username, token);
                        let encoded = base64::engine::general_purpose::STANDARD.encode(auth);
                        Ok(request.header("Authorization", format!("Basic {}", encoded)))
                    } else {
                        Err(ApiError::AuthRequired)
                    }
                } else {
                    Err(ApiError::AuthRequired)
                }
            }
            AuthMethod::ApiKey => {
                // API Key authentication
                if let Some(ref app_id) = self.credentials.app_id {
                    if let Some(ref app_secret) = self.credentials.app_secret {
                        Ok(request
                            .header("X-App-ID", app_id)
                            .header("X-App-Secret", app_secret))
                    } else {
                        Err(ApiError::AuthRequired)
                    }
                } else {
                    Err(ApiError::AuthRequired)
                }
            }
        }
    }

    /// Get current credentials
    pub fn credentials(&self) -> &Credentials {
        &self.credentials
    }

    /// Update credentials
    pub fn set_credentials(&mut self, credentials: Credentials) {
        self.credentials = credentials;
    }

    /// Check if authenticated
    pub fn is_authenticated(&self) -> bool {
        match self.credentials.auth_method {
            AuthMethod::None => false,
            AuthMethod::OAuth => self.credentials.has_valid_token(),
            AuthMethod::Basic => {
                self.credentials.username.is_some() && self.credentials.access_token.is_some()
            }
            AuthMethod::ApiKey => {
                self.credentials.app_id.is_some() && self.credentials.app_secret.is_some()
            }
        }
    }

    /// Generate TOTP code if 2FA is configured
    pub fn generate_totp(&self) -> Option<String> {
        use totp_rs::{Algorithm, Secret, TOTP};

        self.credentials.totp_secret.as_ref().and_then(|secret| {
            // Try to parse as base32 secret first
            let secret_bytes = Secret::Encoded(secret.clone())
                .to_bytes()
                .ok()
                .unwrap_or_else(|| secret.as_bytes().to_vec());

            let totp = TOTP::new(
                Algorithm::SHA1,
                6,
                1,
                30,
                secret_bytes,
                None,                // issuer
                "xplan".to_string(), // account name
            )
            .ok()?;

            Some(totp.generate_current().ok()?)
        })
    }
}

/// OAuth2 token response
#[derive(Debug, serde::Deserialize)]
pub struct TokenResponse {
    pub access_token: String,
    pub token_type: String,
    pub expires_in: Option<u64>,
    pub refresh_token: Option<String>,
    pub scope: Option<String>,
}
