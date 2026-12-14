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

    /// Retry policy for idempotent requests
    retry: RetryPolicy,
}

/// Retry policy for transient failures (429, 502, 503, 504, connect/timeout errors).
///
/// Only idempotent methods (GET, HEAD, PUT, DELETE, OPTIONS) are retried.
#[derive(Debug, Clone, Copy)]
pub struct RetryPolicy {
    /// Number of retries after the first attempt
    pub max_retries: u32,
    /// Base delay for exponential backoff
    pub base_delay: Duration,
    /// Upper bound for any single wait (including `Retry-After`)
    pub max_delay: Duration,
}

impl Default for RetryPolicy {
    fn default() -> Self {
        Self {
            max_retries: 3,
            base_delay: Duration::from_millis(500),
            max_delay: Duration::from_secs(30),
        }
    }
}

impl RetryPolicy {
    /// No retries (useful in tests)
    pub fn none() -> Self {
        Self {
            max_retries: 0,
            ..Self::default()
        }
    }

    /// Backoff for the given retry attempt (0-based): base * 2^attempt plus up to 50% jitter.
    pub fn backoff(&self, attempt: u32) -> Duration {
        let exp = self.base_delay.saturating_mul(1u32 << attempt.min(16));
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.subsec_nanos())
            .unwrap_or(0);
        let jitter = exp.mul_f64((nanos % 500) as f64 / 1000.0);
        (exp + jitter).min(self.max_delay)
    }
}

fn is_retryable_status(status: reqwest::StatusCode) -> bool {
    matches!(status.as_u16(), 429 | 502 | 503 | 504)
}

fn is_idempotent(method: &reqwest::Method) -> bool {
    use reqwest::Method;
    [
        Method::GET,
        Method::HEAD,
        Method::PUT,
        Method::DELETE,
        Method::OPTIONS,
    ]
    .contains(method)
}

/// Parse a `Retry-After` header given in seconds.
fn retry_after(response: &Response) -> Option<Duration> {
    response
        .headers()
        .get(reqwest::header::RETRY_AFTER)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.trim().parse::<u64>().ok())
        .map(Duration::from_secs)
}

impl XplanClient {
    /// Create a new API client
    ///
    /// Credentials come from `XPLAN_API_KEY` + `XPLAN_API_SECRET` when both are
    /// set, otherwise from the OS keyring.
    pub fn new(settings: &Settings) -> Result<Self, ApiError> {
        let credentials = match Credentials::from_env() {
            Some(creds) => creds,
            None => Credentials::load().map_err(|e| ApiError::AuthFailed(e.to_string()))?,
        };
        Self::with_credentials(
            settings.api_base_url(),
            credentials,
            Duration::from_secs(settings.api.timeout_seconds),
            RetryPolicy::default(),
        )
    }

    /// Create a client for an explicit base URL and credentials (no keyring access).
    pub fn with_credentials(
        base_url: &str,
        credentials: Credentials,
        timeout: Duration,
        retry: RetryPolicy,
    ) -> Result<Self, ApiError> {
        let http = Client::builder()
            .timeout(timeout)
            .connect_timeout(timeout.min(Duration::from_secs(10)))
            .user_agent(concat!("xplan-cli/", env!("CARGO_PKG_VERSION")))
            .build()?;

        Ok(Self {
            http,
            base_url: base_url.trim_end_matches('/').to_string(),
            auth: Arc::new(RwLock::new(AuthHandler::new(credentials))),
            mock: None,
            retry,
        })
    }

    /// Create a mock client for testing
    pub fn mock() -> Self {
        Self {
            http: Client::new(),
            base_url: "https://mock.xplan.local".to_string(),
            auth: Arc::new(RwLock::new(AuthHandler::new(Credentials::default()))),
            mock: Some(MockClient::new()),
            retry: RetryPolicy::none(),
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
    ///
    /// Idempotent requests are retried on 429/502/503/504 and on connection
    /// errors or timeouts, with exponential backoff and jitter, honouring
    /// `Retry-After` (capped at the policy's `max_delay`).
    pub async fn execute(&self, request: RequestBuilder) -> Result<Response, ApiError> {
        let retryable = request
            .try_clone()
            .and_then(|r| r.build().ok())
            .map(|r| is_idempotent(r.method()))
            .unwrap_or(false);

        let mut attempt = 0u32;
        let mut current = request;
        loop {
            let next = if retryable && attempt < self.retry.max_retries {
                current.try_clone()
            } else {
                None
            };

            match current.send().await {
                Ok(response) if is_retryable_status(response.status()) && next.is_some() => {
                    let wait = retry_after(&response)
                        .map(|d| d.min(self.retry.max_delay))
                        .unwrap_or_else(|| self.retry.backoff(attempt));
                    tracing::debug!(status = %response.status(), ?wait, attempt, "retrying request");
                    tokio::time::sleep(wait).await;
                }
                Ok(response) => return Self::check_status(response).await,
                Err(e) if (e.is_connect() || e.is_timeout()) && next.is_some() => {
                    let wait = self.retry.backoff(attempt);
                    tracing::debug!(error = %e, ?wait, attempt, "retrying after network error");
                    tokio::time::sleep(wait).await;
                }
                Err(e) => return Err(ApiError::Network(e)),
            }

            attempt += 1;
            current = next.expect("checked above");
        }
    }

    async fn check_status(response: Response) -> Result<Response, ApiError> {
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
            let secs = retry_after(&response).map(|d| d.as_secs()).unwrap_or(60);
            Err(ApiError::RateLimited(secs))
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
