//! Xplan API client module

pub mod auth;
pub mod client;
pub mod endpoints;
pub mod models;

pub use client::XplanClient;

use thiserror::Error;

#[derive(Debug, Error)]
pub enum ApiError {
    #[error("Authentication required")]
    AuthRequired,

    #[error("Authentication failed: {0}")]
    AuthFailed(String),

    #[error("Token expired")]
    TokenExpired,

    #[error("Access denied: {0}")]
    AccessDenied(String),

    #[error("Resource not found: {0}")]
    NotFound(String),

    #[error("Validation error: {0}")]
    Validation(String),

    #[error("Rate limited: retry after {0} seconds")]
    RateLimited(u64),

    #[error("Server error: {0}")]
    Server(String),

    #[error("Network error: {0}")]
    Network(#[from] reqwest::Error),

    #[error("Serialization error: {0}")]
    Serialization(#[from] serde_json::Error),

    #[error("Mock mode: {0}")]
    Mock(String),
}

/// API response wrapper
#[derive(Debug, Clone, serde::Deserialize)]
pub struct ApiResponse<T> {
    pub data: T,
    #[serde(default)]
    pub bookmark: Option<String>,
    #[serde(default)]
    pub total_count: Option<u64>,
}

/// Pagination parameters
#[derive(Debug, Clone, Default)]
pub struct Pagination {
    pub limit: Option<u32>,
    pub offset: Option<u32>,
    pub bookmark: Option<String>,
}

impl Pagination {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_limit(mut self, limit: u32) -> Self {
        self.limit = Some(limit);
        self
    }

    pub fn with_offset(mut self, offset: u32) -> Self {
        self.offset = Some(offset);
        self
    }

    pub fn with_bookmark(mut self, bookmark: impl Into<String>) -> Self {
        self.bookmark = Some(bookmark.into());
        self
    }
}
