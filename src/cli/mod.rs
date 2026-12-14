//! CLI module for xplan-cli

pub mod commands;
pub mod error;
mod output;

pub use output::{OutputFormat, Outputter, TableDisplay};

impl OutputFormat {
    /// Parse a format name such as `json` or `json-compact` (case-insensitive).
    pub fn parse_name(name: &str) -> Option<Self> {
        <Self as clap::ValueEnum>::from_str(name.trim(), true).ok()
    }

    /// Whether this format produces JSON.
    pub fn is_json(self) -> bool {
        matches!(self, OutputFormat::Json | OutputFormat::JsonCompact)
    }
}
