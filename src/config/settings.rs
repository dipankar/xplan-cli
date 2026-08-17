//! Application settings management

use config::{Config, Environment, File};
use directories::ProjectDirs;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

use super::ConfigError;

/// Main application settings
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Settings {
    /// API configuration
    pub api: ApiSettings,

    /// Output configuration
    pub output: OutputSettings,

    /// Mock mode configuration
    pub mock: MockSettings,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ApiSettings {
    /// Base URL for Xplan API
    #[serde(default = "default_base_url")]
    pub base_url: String,

    /// UAT Base URL
    #[serde(default = "default_uat_url")]
    pub uat_url: String,

    /// Request timeout in seconds
    #[serde(default = "default_timeout")]
    pub timeout_seconds: u64,

    /// Use UAT environment
    #[serde(default)]
    pub use_uat: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OutputSettings {
    /// Default output format
    #[serde(default = "default_format")]
    pub default_format: String,

    /// Enable colored output
    #[serde(default = "default_true")]
    pub color: bool,

    /// Pretty print JSON output
    #[serde(default = "default_true")]
    pub pretty: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MockSettings {
    /// Enable mock mode by default
    #[serde(default)]
    pub enabled: bool,

    /// Path to mock data directory
    pub data_path: Option<PathBuf>,
}

fn default_base_url() -> String {
    "https://api.iressopen.com.au".to_string()
}

fn default_uat_url() -> String {
    "https://api.uat.iressopen.com.au".to_string()
}

fn default_timeout() -> u64 {
    30
}

fn default_format() -> String {
    "table".to_string()
}

fn default_true() -> bool {
    true
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            api: ApiSettings {
                base_url: default_base_url(),
                uat_url: default_uat_url(),
                timeout_seconds: default_timeout(),
                use_uat: false,
            },
            output: OutputSettings {
                default_format: default_format(),
                color: true,
                pretty: true,
            },
            mock: MockSettings {
                enabled: false,
                data_path: None,
            },
        }
    }
}

impl Settings {
    /// Load settings from configuration files and environment
    pub fn load() -> Result<Self, ConfigError> {
        let config_path = Self::config_path();

        let builder = Config::builder()
            // Start with defaults
            .set_default("api.base_url", default_base_url())?
            .set_default("api.uat_url", default_uat_url())?
            .set_default("api.timeout_seconds", default_timeout() as i64)?
            .set_default("api.use_uat", false)?
            .set_default("output.default_format", default_format())?
            .set_default("output.color", true)?
            .set_default("output.pretty", true)?
            .set_default("mock.enabled", false)?;

        // Add config file if it exists
        let builder = if config_path.exists() {
            builder.add_source(File::from(config_path))
        } else {
            builder
        };

        // Add environment variables with XPLAN_ prefix
        let builder = builder.add_source(
            Environment::with_prefix("XPLAN")
                .separator("_")
                .try_parsing(true),
        );

        let config = builder.build()?;
        let settings: Settings = config.try_deserialize()?;

        Ok(settings)
    }

    /// Get the configuration directory path
    pub fn config_dir() -> PathBuf {
        if let Some(proj_dirs) = ProjectDirs::from("com", "xplan", "xplan-cli") {
            proj_dirs.config_dir().to_path_buf()
        } else {
            PathBuf::from(".config/xplan-cli")
        }
    }

    /// Get the configuration file path
    pub fn config_path() -> PathBuf {
        Self::config_dir().join("config.toml")
    }

    /// Get the effective API base URL
    pub fn api_base_url(&self) -> &str {
        if self.api.use_uat {
            &self.api.uat_url
        } else {
            &self.api.base_url
        }
    }

    /// Save settings to configuration file
    pub fn save(&self) -> Result<(), ConfigError> {
        let config_dir = Self::config_dir();
        std::fs::create_dir_all(&config_dir)?;

        let config_path = Self::config_path();
        let toml = toml::to_string_pretty(self)
            .map_err(|e| ConfigError::Invalid(e.to_string()))?;

        std::fs::write(config_path, toml)?;
        Ok(())
    }
}

// Add toml serialization
use serde::ser::Serialize as _;

mod toml {
    use serde::Serialize;

    pub fn to_string_pretty<T: Serialize>(value: &T) -> Result<String, toml_edit::ser::Error> {
        toml_edit::ser::to_string_pretty(value)
    }
}
