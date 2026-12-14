//! Application settings management

use config::{Config, File};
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

/// Environment variables that override configuration keys.
///
/// Names use a single underscore between words (e.g. `XPLAN_API_USE_UAT`),
/// so they are mapped explicitly rather than by splitting on `_`.
pub const ENV_OVERRIDES: &[(&str, &str)] = &[
    ("XPLAN_API_BASE_URL", "api.base_url"),
    ("XPLAN_API_UAT_URL", "api.uat_url"),
    ("XPLAN_API_TIMEOUT_SECONDS", "api.timeout_seconds"),
    ("XPLAN_API_USE_UAT", "api.use_uat"),
    ("XPLAN_OUTPUT_DEFAULT_FORMAT", "output.default_format"),
    ("XPLAN_OUTPUT_COLOR", "output.color"),
    ("XPLAN_OUTPUT_PRETTY", "output.pretty"),
    ("XPLAN_MOCK", "mock.enabled"),
    ("XPLAN_MOCK_ENABLED", "mock.enabled"),
    ("XPLAN_MOCK_DATA_PATH", "mock.data_path"),
];

/// Normalise boolean-ish strings ("1", "yes", "on", ...) to "true"/"false".
fn normalize_value(key: &str, value: &str) -> String {
    let is_bool = matches!(
        key,
        "api.use_uat" | "output.color" | "output.pretty" | "mock.enabled"
    );
    if is_bool {
        match value.trim().to_ascii_lowercase().as_str() {
            "1" | "true" | "yes" | "on" => return "true".to_string(),
            "0" | "false" | "no" | "off" | "" => return "false".to_string(),
            _ => {}
        }
    }
    value.to_string()
}

impl Settings {
    /// Load settings from the config file and `XPLAN_*` environment variables
    pub fn load() -> Result<Self, ConfigError> {
        Self::load_from(Some(&Self::config_path()), std::env::vars())
    }

    /// Load settings from the config file only, ignoring environment overrides
    /// (used when writing the config file back).
    pub fn load_file_only() -> Result<Self, ConfigError> {
        Self::load_from(Some(&Self::config_path()), std::iter::empty())
    }

    /// Load settings from an optional config file plus the given environment.
    ///
    /// Precedence: environment > config file > defaults. When an override
    /// is given by more than one variable, the later entry in
    /// [`ENV_OVERRIDES`] wins (`XPLAN_MOCK_ENABLED` over `XPLAN_MOCK`).
    pub fn load_from<I>(config_path: Option<&std::path::Path>, env: I) -> Result<Self, ConfigError>
    where
        I: IntoIterator<Item = (String, String)>,
    {
        let mut builder = Config::builder()
            .set_default("api.base_url", default_base_url())?
            .set_default("api.uat_url", default_uat_url())?
            .set_default("api.timeout_seconds", default_timeout() as i64)?
            .set_default("api.use_uat", false)?
            .set_default("output.default_format", default_format())?
            .set_default("output.color", true)?
            .set_default("output.pretty", true)?
            .set_default("mock.enabled", false)?;

        if let Some(path) = config_path {
            if path.exists() {
                builder = builder.add_source(File::from(path.to_path_buf()));
            }
        }

        let env: std::collections::HashMap<String, String> = env.into_iter().collect();
        for (var, key) in ENV_OVERRIDES {
            if let Some(value) = env.get(*var) {
                builder = builder.set_override(*key, normalize_value(key, value))?;
            }
        }

        let settings: Settings = builder.build()?.try_deserialize()?;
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

    /// Save settings to the configuration file (mode 0600 on Unix)
    pub fn save(&self) -> Result<(), ConfigError> {
        self.save_to(&Self::config_path())
    }

    /// Save settings to a specific path (mode 0600 on Unix)
    pub fn save_to(&self, path: &std::path::Path) -> Result<(), ConfigError> {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }

        let toml = toml::to_string_pretty(self).map_err(|e| ConfigError::Invalid(e.to_string()))?;

        std::fs::write(path, toml)?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600))?;
        }
        Ok(())
    }
}

// Add toml serialization
mod toml {
    use serde::Serialize;

    pub fn to_string_pretty<T: Serialize>(value: &T) -> Result<String, toml_edit::ser::Error> {
        toml_edit::ser::to_string_pretty(value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn env(pairs: &[(&str, &str)]) -> Vec<(String, String)> {
        pairs
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect()
    }

    #[test]
    fn defaults_without_file_or_env() {
        let s = Settings::load_from(None, env(&[])).unwrap();
        assert_eq!(s.api.base_url, "https://api.iressopen.com.au");
        assert!(!s.api.use_uat);
        assert_eq!(s.output.default_format, "table");
        assert!(!s.mock.enabled);
    }

    #[test]
    fn xplan_mock_true_does_not_crash() {
        let s = Settings::load_from(None, env(&[("XPLAN_MOCK", "true")])).unwrap();
        assert!(s.mock.enabled);
    }

    #[test]
    fn single_underscore_names_are_applied() {
        let s = Settings::load_from(
            None,
            env(&[
                ("XPLAN_API_USE_UAT", "true"),
                ("XPLAN_API_BASE_URL", "https://example.test"),
                ("XPLAN_API_TIMEOUT_SECONDS", "5"),
                ("XPLAN_OUTPUT_DEFAULT_FORMAT", "json"),
                ("XPLAN_OUTPUT_COLOR", "0"),
                ("XPLAN_OUTPUT_PRETTY", "no"),
            ]),
        )
        .unwrap();
        assert!(s.api.use_uat);
        assert_eq!(s.api.base_url, "https://example.test");
        assert_eq!(s.api.timeout_seconds, 5);
        assert_eq!(s.api_base_url(), s.api.uat_url);
        assert_eq!(s.output.default_format, "json");
        assert!(!s.output.color);
        assert!(!s.output.pretty);
    }

    #[test]
    fn env_overrides_file_and_unrelated_vars_are_ignored() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("config.toml");
        let mut file_settings = Settings::default();
        file_settings.api.timeout_seconds = 99;
        file_settings.output.default_format = "csv".into();
        file_settings.save_to(&path).unwrap();

        let s = Settings::load_from(
            Some(&path),
            env(&[
                ("XPLAN_OUTPUT_DEFAULT_FORMAT", "minimal"),
                ("XPLAN_UNKNOWN_THING", "x"),
            ]),
        )
        .unwrap();
        assert_eq!(s.api.timeout_seconds, 99);
        assert_eq!(s.output.default_format, "minimal");
    }

    #[cfg(unix)]
    #[test]
    fn saved_config_is_private() {
        use std::os::unix::fs::PermissionsExt;
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("sub").join("config.toml");
        Settings::default().save_to(&path).unwrap();
        let mode = std::fs::metadata(&path).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode, 0o600);
    }
}
