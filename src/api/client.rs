//! Main Xplan API client

use reqwest::{Client, RequestBuilder, Response};
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::RwLock;

use crate::config::{Credentials, Settings};
use crate::mock::MockClient;

use super::auth::AuthHandler;
use super::endpoints::*;
use super::ApiError;

/// Main Xplan API client
pub struct XplanClient {
    /// HTTP client
    http: Client,

    /// Base URL for API
    base_url: String,

    /// Authentication handler
    auth: Arc<RwLock<AuthHandler>>,

    /// Mock client (if in mock mode)
    mock: Option<MockClient>,

    /// Request timeout
    timeout: Duration,
}

impl XplanClient {
    /// Create a new API client
    pub fn new(settings: &Settings) -> Result<Self, ApiError> {
        let credentials = Credentials::load()
            .map_err(|e| ApiError::AuthFailed(e.to_string()))?;

        let http = Client::builder()
            .timeout(Duration::from_secs(settings.api.timeout_seconds))
            .build()?;

        let auth = AuthHandler::new(credentials);

        Ok(Self {
            http,
            base_url: settings.api_base_url().to_string(),
            auth: Arc::new(RwLock::new(auth)),
            mock: None,
            timeout: Duration::from_secs(settings.api.timeout_seconds),
        })
    }

    /// Create a mock client for testing
    pub fn mock() -> Self {
        Self {
            http: Client::new(),
            base_url: "https://mock.xplan.local".to_string(),
            auth: Arc::new(RwLock::new(AuthHandler::new(Credentials::default()))),
            mock: Some(MockClient::new()),
            timeout: Duration::from_secs(30),
        }
    }

    /// Check if running in mock mode
    pub fn is_mock(&self) -> bool {
        self.mock.is_some()
    }

    /// Get reference to mock client
    pub fn mock_client(&self) -> Option<&MockClient> {
        self.mock.as_ref()
    }

    /// Get the base URL
    pub fn base_url(&self) -> &str {
        &self.base_url
    }

    /// Build a GET request
    pub async fn get(&self, path: &str) -> Result<RequestBuilder, ApiError> {
        let url = format!("{}/{}", self.base_url, path.trim_start_matches('/'));
        let mut request = self.http.get(&url);

        // Add authentication headers
        let auth = self.auth.read().await;
        request = auth.apply_auth(request)?;

        Ok(request)
    }

    /// Build a POST request
    pub async fn post(&self, path: &str) -> Result<RequestBuilder, ApiError> {
        let url = format!("{}/{}", self.base_url, path.trim_start_matches('/'));
        let mut request = self.http.post(&url);

        let auth = self.auth.read().await;
        request = auth.apply_auth(request)?;

        Ok(request)
    }

    /// Build a PUT request
    pub async fn put(&self, path: &str) -> Result<RequestBuilder, ApiError> {
        let url = format!("{}/{}", self.base_url, path.trim_start_matches('/'));
        let mut request = self.http.put(&url);

        let auth = self.auth.read().await;
        request = auth.apply_auth(request)?;

        Ok(request)
    }

    /// Build a PATCH request
    pub async fn patch(&self, path: &str) -> Result<RequestBuilder, ApiError> {
        let url = format!("{}/{}", self.base_url, path.trim_start_matches('/'));
        let mut request = self.http.patch(&url);

        let auth = self.auth.read().await;
        request = auth.apply_auth(request)?;

        Ok(request)
    }

    /// Build a DELETE request
    pub async fn delete(&self, path: &str) -> Result<RequestBuilder, ApiError> {
        let url = format!("{}/{}", self.base_url, path.trim_start_matches('/'));
        let mut request = self.http.delete(&url);

        let auth = self.auth.read().await;
        request = auth.apply_auth(request)?;

        Ok(request)
    }

    /// Execute a request and handle the response
    pub async fn execute(&self, request: RequestBuilder) -> Result<Response, ApiError> {
        let response = request.send().await?;

        let status = response.status();

        if status.is_success() {
            Ok(response)
        } else if status == reqwest::StatusCode::UNAUTHORIZED {
            Err(ApiError::AuthRequired)
        } else if status == reqwest::StatusCode::FORBIDDEN {
            let text = response.text().await.unwrap_or_default();
            Err(ApiError::AccessDenied(text))
        } else if status == reqwest::StatusCode::NOT_FOUND {
            let text = response.text().await.unwrap_or_default();
            Err(ApiError::NotFound(text))
        } else if status == reqwest::StatusCode::TOO_MANY_REQUESTS {
            let retry_after = response
                .headers()
                .get("Retry-After")
                .and_then(|v| v.to_str().ok())
                .and_then(|v| v.parse().ok())
                .unwrap_or(60);
            Err(ApiError::RateLimited(retry_after))
        } else if status.is_client_error() {
            let text = response.text().await.unwrap_or_default();
            Err(ApiError::Validation(text))
        } else {
            let text = response.text().await.unwrap_or_default();
            Err(ApiError::Server(format!("{}: {}", status, text)))
        }
    }

    /// Get the auth handler for login operations
    pub async fn auth_handler(&self) -> tokio::sync::RwLockReadGuard<'_, AuthHandler> {
        self.auth.read().await
    }

    /// Get mutable auth handler for login operations
    pub async fn auth_handler_mut(&self) -> tokio::sync::RwLockWriteGuard<'_, AuthHandler> {
        self.auth.write().await
    }

    // ==================== Entity API Methods ====================

    /// Get clients endpoint
    pub fn clients(&self) -> ClientsEndpoint<'_> {
        ClientsEndpoint::new(self)
    }

    /// Get portfolios endpoint
    pub fn portfolios(&self) -> PortfoliosEndpoint<'_> {
        PortfoliosEndpoint::new(self)
    }

    /// Get insurance endpoint
    pub fn insurance(&self) -> InsuranceEndpoint<'_> {
        InsuranceEndpoint::new(self)
    }

    /// Get superannuation endpoint
    pub fn superannuation(&self) -> SuperannuationEndpoint<'_> {
        SuperannuationEndpoint::new(self)
    }

    /// Get risk profiles endpoint
    pub fn risk_profiles(&self) -> RiskProfilesEndpoint<'_> {
        RiskProfilesEndpoint::new(self)
    }

    /// Get documents endpoint
    pub fn documents(&self) -> DocumentsEndpoint<'_> {
        DocumentsEndpoint::new(self)
    }
}
