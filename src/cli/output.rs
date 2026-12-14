//! Output formatting for CLI

use comfy_table::{presets::UTF8_FULL, ContentArrangement, Table};
use serde::Serialize;

/// Output format options
#[derive(Debug, Clone, Copy, Default, clap::ValueEnum)]
pub enum OutputFormat {
    /// Pretty table output (default)
    #[default]
    Table,
    /// JSON output
    Json,
    /// Compact JSON (no pretty printing)
    JsonCompact,
    /// CSV output
    Csv,
    /// Minimal output (IDs only)
    Minimal,
}

/// Output helper for consistent formatting
pub struct Outputter {
    format: OutputFormat,
}

impl Outputter {
    pub fn new(format: OutputFormat) -> Self {
        Self { format }
    }

    /// Output a single item
    pub fn output<T: Serialize + TableDisplay>(&self, item: &T) -> anyhow::Result<()> {
        match self.format {
            OutputFormat::Table => {
                let table = item.to_table();
                println!("{table}");
            }
            OutputFormat::Json => {
                println!("{}", serde_json::to_string_pretty(item)?);
            }
            OutputFormat::JsonCompact => {
                println!("{}", serde_json::to_string(item)?);
            }
            OutputFormat::Csv => {
                let mut wtr = csv::Writer::from_writer(std::io::stdout());
                wtr.serialize(item)?;
                wtr.flush()?;
            }
            OutputFormat::Minimal => {
                if let Some(id) = item.id() {
                    println!("{}", id);
                }
            }
        }
        Ok(())
    }

    /// Output a list of items
    pub fn output_list<T: Serialize + TableDisplay>(&self, items: &[T]) -> anyhow::Result<()> {
        if items.is_empty() {
            match self.format {
                OutputFormat::Json | OutputFormat::JsonCompact => {
                    println!("[]");
                }
                _ => {
                    println!("No results found.");
                }
            }
            return Ok(());
        }

        match self.format {
            OutputFormat::Table => {
                let table = T::to_table_list(items);
                println!("{table}");
            }
            OutputFormat::Json => {
                println!("{}", serde_json::to_string_pretty(items)?);
            }
            OutputFormat::JsonCompact => {
                println!("{}", serde_json::to_string(items)?);
            }
            OutputFormat::Csv => {
                let mut wtr = csv::Writer::from_writer(std::io::stdout());
                for item in items {
                    wtr.serialize(item)?;
                }
                wtr.flush()?;
            }
            OutputFormat::Minimal => {
                for item in items {
                    if let Some(id) = item.id() {
                        println!("{}", id);
                    }
                }
            }
        }
        Ok(())
    }

    /// Output a success message
    pub fn success(&self, message: &str) {
        match self.format {
            OutputFormat::Json | OutputFormat::JsonCompact => {
                println!(r#"{{"status":"success","message":"{}"}}"#, message);
            }
            _ => {
                println!("Success: {}", message);
            }
        }
    }

    /// Output an error message
    pub fn error(&self, message: &str) {
        match self.format {
            OutputFormat::Json | OutputFormat::JsonCompact => {
                eprintln!(r#"{{"status":"error","message":"{}"}}"#, message);
            }
            _ => {
                eprintln!("Error: {}", message);
            }
        }
    }
}

/// Trait for types that can be displayed as tables
pub trait TableDisplay {
    /// Get the ID of the item (for minimal output)
    fn id(&self) -> Option<String> {
        None
    }

    /// Convert to a single-row detail table
    fn to_table(&self) -> Table {
        let mut table = Table::new();
        table.load_preset(UTF8_FULL);
        table.set_content_arrangement(ContentArrangement::Dynamic);
        table
    }

    /// Convert a list to a table
    fn to_table_list(_items: &[Self]) -> Table
    where
        Self: Sized,
    {
        let mut table = Table::new();
        table.load_preset(UTF8_FULL);
        table.set_content_arrangement(ContentArrangement::Dynamic);
        table
    }
}

// Implement TableDisplay for API models
use crate::api::models::*;

impl TableDisplay for ClientSummary {
    fn id(&self) -> Option<String> {
        Some(self.id.clone())
    }

    fn to_table(&self) -> Table {
        let mut table = Table::new();
        table.load_preset(UTF8_FULL);
        table.add_row(vec!["ID", &self.id]);
        table.add_row(vec!["Name", &self.entity_name]);
        table.add_row(vec!["Status", &self.status.to_string()]);
        if let Some(ref email) = self.email {
            table.add_row(vec!["Email", email]);
        }
        if let Some(ref phone) = self.phone {
            table.add_row(vec!["Phone", phone]);
        }
        table
    }

    fn to_table_list(items: &[Self]) -> Table {
        let mut table = Table::new();
        table.load_preset(UTF8_FULL);
        table.set_header(vec!["ID", "Name", "Status", "Email", "Phone"]);
        for item in items {
            table.add_row(vec![
                &item.id,
                &item.entity_name,
                &item.status.to_string(),
                item.email.as_deref().unwrap_or("-"),
                item.phone.as_deref().unwrap_or("-"),
            ]);
        }
        table
    }
}

impl TableDisplay for Client {
    fn id(&self) -> Option<String> {
        Some(self.id.clone())
    }

    fn to_table(&self) -> Table {
        let mut table = Table::new();
        table.load_preset(UTF8_FULL);
        table.add_row(vec!["ID", &self.id]);
        table.add_row(vec!["Name", &self.entity_name]);
        if let Some(ref first) = self.first_name {
            table.add_row(vec!["First Name", first]);
        }
        if let Some(ref last) = self.last_name {
            table.add_row(vec!["Last Name", last]);
        }
        table.add_row(vec!["Status", &self.status.to_string()]);
        if let Some(ref dob) = self.date_of_birth {
            table.add_row(vec!["Date of Birth", &dob.to_string()]);
        }
        if let Some(ref email) = self.contact.email {
            table.add_row(vec!["Email", email]);
        }
        if let Some(ref phone) = self.contact.phone_mobile {
            table.add_row(vec!["Mobile", phone]);
        }
        if let Some(ref addr) = self.residential_address {
            table.add_row(vec!["Address", &addr.format_single_line()]);
        }
        table
    }
}

impl TableDisplay for PortfolioSummary {
    fn id(&self) -> Option<String> {
        Some(self.id.clone())
    }

    fn to_table_list(items: &[Self]) -> Table {
        let mut table = Table::new();
        table.load_preset(UTF8_FULL);
        table.set_header(vec!["ID", "Name", "Type", "Value", "1Y Return"]);
        for item in items {
            table.add_row(vec![
                &item.id,
                &item.name,
                &item.portfolio_type.to_string(),
                &item.total_value.to_string(),
                item.return_1y
                    .map(|r| r.to_string())
                    .as_deref()
                    .unwrap_or("-"),
            ]);
        }
        table
    }
}

impl TableDisplay for Portfolio {
    fn id(&self) -> Option<String> {
        Some(self.id.clone())
    }

    fn to_table(&self) -> Table {
        let mut table = Table::new();
        table.load_preset(UTF8_FULL);
        table.add_row(vec!["ID", &self.id]);
        table.add_row(vec!["Name", &self.name]);
        table.add_row(vec!["Type", &self.portfolio_type.to_string()]);
        table.add_row(vec!["Total Value", &self.total_value.to_string()]);
        table.add_row(vec!["Holdings", &self.holdings.len().to_string()]);
        if let Some(ref perf) = self.performance {
            if let Some(ref ret) = perf.return_1y {
                table.add_row(vec!["1Y Return", &ret.to_string()]);
            }
        }
        table
    }
}

impl TableDisplay for Holding {
    fn id(&self) -> Option<String> {
        Some(self.id.clone())
    }

    fn to_table_list(items: &[Self]) -> Table {
        let mut table = Table::new();
        table.load_preset(UTF8_FULL);
        table.set_header(vec!["Code", "Name", "Units", "Price", "Value", "Weight"]);
        for item in items {
            table.add_row(vec![
                item.code.as_deref().unwrap_or("-"),
                &item.name,
                &format!("{:.2}", item.units),
                &item.unit_price.to_string(),
                &item.market_value.to_string(),
                &item.weight.to_string(),
            ]);
        }
        table
    }
}

impl TableDisplay for InsurancePolicySummary {
    fn id(&self) -> Option<String> {
        Some(self.id.clone())
    }

    fn to_table_list(items: &[Self]) -> Table {
        let mut table = Table::new();
        table.load_preset(UTF8_FULL);
        table.set_header(vec![
            "ID",
            "Type",
            "Provider",
            "Sum Insured",
            "Premium",
            "Status",
        ]);
        for item in items {
            table.add_row(vec![
                &item.id,
                &item.policy_type.to_string(),
                item.provider.as_deref().unwrap_or("-"),
                &item.sum_insured.to_string(),
                &item.premium.to_string(),
                &item.status.to_string(),
            ]);
        }
        table
    }
}

impl TableDisplay for SuperannuationSummary {
    fn id(&self) -> Option<String> {
        Some(self.id.clone())
    }

    fn to_table_list(items: &[Self]) -> Table {
        let mut table = Table::new();
        table.load_preset(UTF8_FULL);
        table.set_header(vec!["ID", "Fund Name", "Type", "Balance", "Status"]);
        for item in items {
            table.add_row(vec![
                &item.id,
                &item.name,
                &item.fund_type.to_string(),
                &item.balance.to_string(),
                &item.status.to_string(),
            ]);
        }
        table
    }
}

impl TableDisplay for RiskProfile {
    fn id(&self) -> Option<String> {
        Some(self.client_id.clone())
    }

    fn to_table(&self) -> Table {
        let mut table = Table::new();
        table.load_preset(UTF8_FULL);
        table.add_row(vec!["Client ID", &self.client_id]);
        table.add_row(vec!["Risk Profile", &self.profile.to_string()]);
        if let Some(ref prev) = self.previous_profile {
            table.add_row(vec!["Previous Profile", &prev.to_string()]);
        }
        if let Some(ref date) = self.assessment_date {
            table.add_row(vec!["Assessment Date", &date.to_string()]);
        }
        if let Some(ref date) = self.review_date {
            table.add_row(vec!["Next Review", &date.to_string()]);
        }
        if let Some(score) = self.questionnaire_score {
            table.add_row(vec!["Questionnaire Score", &score.to_string()]);
        }
        if let Some(horizon) = self.time_horizon {
            table.add_row(vec!["Time Horizon", &format!("{} years", horizon)]);
        }
        table
    }
}

impl TableDisplay for DocumentSummary {
    fn id(&self) -> Option<String> {
        Some(self.id.clone())
    }

    fn to_table_list(items: &[Self]) -> Table {
        let mut table = Table::new();
        table.load_preset(UTF8_FULL);
        table.set_header(vec!["ID", "Name", "Type", "File", "Size"]);
        for item in items {
            let size = item
                .file_size
                .map(|s| format_bytes(s))
                .unwrap_or_else(|| "-".to_string());
            table.add_row(vec![
                &item.id,
                &item.name,
                &item.document_type.to_string(),
                item.file_name.as_deref().unwrap_or("-"),
                &size,
            ]);
        }
        table
    }
}

fn format_bytes(bytes: u64) -> String {
    const KB: u64 = 1024;
    const MB: u64 = KB * 1024;
    const GB: u64 = MB * 1024;

    if bytes >= GB {
        format!("{:.1} GB", bytes as f64 / GB as f64)
    } else if bytes >= MB {
        format!("{:.1} MB", bytes as f64 / MB as f64)
    } else if bytes >= KB {
        format!("{:.1} KB", bytes as f64 / KB as f64)
    } else {
        format!("{} B", bytes)
    }
}
