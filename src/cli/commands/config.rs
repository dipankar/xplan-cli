//! Configuration management commands

use anyhow::Result;
use clap::{Args, Subcommand};

use crate::cli::error::usage;
use crate::cli::OutputFormat;
use crate::config::Settings;

#[derive(Args)]
pub struct ConfigArgs {
    #[command(subcommand)]
    pub command: ConfigCommand,
}

#[derive(Subcommand)]
pub enum ConfigCommand {
    /// Show current configuration
    Show,

    /// Set a configuration value
    Set {
        /// Configuration key (e.g., api.base_url)
        key: String,

        /// Value to set
        value: String,
    },

    /// Get a configuration value
    Get {
        /// Configuration key
        key: String,
    },

    /// Show configuration file path
    Path,

    /// Initialize default configuration
    Init {
        /// Overwrite existing config
        #[arg(long)]
        force: bool,
    },
}

pub async fn execute(args: ConfigArgs, settings: &Settings, format: OutputFormat) -> Result<()> {
    match args.command {
        ConfigCommand::Show if format.is_json() => {
            let value = serde_json::to_value(settings)?;
            if matches!(format, OutputFormat::Json) {
                println!("{}", serde_json::to_string_pretty(&value)?);
            } else {
                println!("{}", value);
            }
        }

        ConfigCommand::Show => {
            println!("Current Configuration:");
            println!("======================");
            println!();
            println!("[api]");
            println!("  base_url = {}", settings.api.base_url);
            println!("  uat_url = {}", settings.api.uat_url);
            println!("  timeout_seconds = {}", settings.api.timeout_seconds);
            println!("  use_uat = {}", settings.api.use_uat);
            println!();
            println!("[output]");
            println!("  default_format = {}", settings.output.default_format);
            println!("  color = {}", settings.output.color);
            println!("  pretty = {}", settings.output.pretty);
            println!();
            println!("[mock]");
            println!("  enabled = {}", settings.mock.enabled);
            if let Some(ref path) = settings.mock.data_path {
                println!("  data_path = {}", path.display());
            }
        }

        ConfigCommand::Set { key, value } => {
            // Start from the file (not env overrides) so `set` never persists
            // temporary XPLAN_* values.
            let mut new_settings = Settings::load_file_only()?;
            let display_value = value.clone();

            match key.as_str() {
                "api.base_url" => new_settings.api.base_url = value,
                "api.uat_url" => new_settings.api.uat_url = value,
                "api.timeout_seconds" => {
                    new_settings.api.timeout_seconds = value
                        .parse()
                        .map_err(|_| usage("Invalid timeout value (expected whole seconds)"))?;
                }
                "api.use_uat" => {
                    new_settings.api.use_uat = value
                        .parse()
                        .map_err(|_| usage("Invalid boolean value (expected true or false)"))?;
                }
                "output.default_format" => {
                    if OutputFormat::parse_name(&value).is_none() {
                        return Err(usage(format!(
                            "Invalid format '{}' (expected table, json, json-compact, csv or minimal)",
                            value
                        )));
                    }
                    new_settings.output.default_format = value;
                }
                "output.color" => {
                    new_settings.output.color = value
                        .parse()
                        .map_err(|_| usage("Invalid boolean value (expected true or false)"))?;
                }
                "output.pretty" => {
                    new_settings.output.pretty = value
                        .parse()
                        .map_err(|_| usage("Invalid boolean value (expected true or false)"))?;
                }
                "mock.enabled" => {
                    new_settings.mock.enabled = value
                        .parse()
                        .map_err(|_| usage("Invalid boolean value (expected true or false)"))?;
                }
                _ => return Err(usage(format!("Unknown configuration key: {}", key))),
            }

            new_settings.save()?;
            println!("Configuration updated: {} = {}", key, display_value);
        }

        ConfigCommand::Get { key } => {
            let value = match key.as_str() {
                "api.base_url" => settings.api.base_url.clone(),
                "api.uat_url" => settings.api.uat_url.clone(),
                "api.timeout_seconds" => settings.api.timeout_seconds.to_string(),
                "api.use_uat" => settings.api.use_uat.to_string(),
                "output.default_format" => settings.output.default_format.clone(),
                "output.color" => settings.output.color.to_string(),
                "output.pretty" => settings.output.pretty.to_string(),
                "mock.enabled" => settings.mock.enabled.to_string(),
                _ => return Err(usage(format!("Unknown configuration key: {}", key))),
            };
            println!("{}", value);
        }

        ConfigCommand::Path => {
            println!("Config directory: {}", Settings::config_dir().display());
            println!("Config file: {}", Settings::config_path().display());
        }

        ConfigCommand::Init { force } => {
            let config_path = Settings::config_path();

            if config_path.exists() && !force {
                println!(
                    "Configuration file already exists at: {}",
                    config_path.display()
                );
                println!("Use --force to overwrite.");
                return Ok(());
            }

            let default_settings = Settings::default();
            default_settings.save()?;
            println!("Configuration initialized at: {}", config_path.display());
        }
    }

    Ok(())
}
