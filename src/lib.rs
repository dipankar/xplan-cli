//! xplan-cli - Agent-focused CLI for IRESS Xplan
//!
//! This crate provides a command-line interface and MCP server for interacting
//! with IRESS Xplan financial planning software. It is designed to be used by
//! AI agents as well as human operators.

pub mod api;
pub mod cli;
pub mod config;
pub mod mcp;
pub mod mock;
pub mod reports;

pub use api::XplanClient;
pub use config::Settings;

/// Result type alias for xplan-cli operations
pub type Result<T> = std::result::Result<T, Error>;

/// Main error type for xplan-cli
#[derive(Debug, thiserror::Error)]
pub enum Error {
    #[error("API error: {0}")]
    Api(#[from] api::ApiError),

    #[error("Configuration error: {0}")]
    Config(#[from] config::ConfigError),

    #[error("Authentication error: {0}")]
    Auth(String),

    #[error("Report generation error: {0}")]
    Report(String),

    #[error("IO error: {0}")]
    Io(#[from] std::io::Error),

    #[error("Serialization error: {0}")]
    Serialization(#[from] serde_json::Error),

    #[error("{0}")]
    Other(String),
}
