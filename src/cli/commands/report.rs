//! Report generation commands

use std::path::PathBuf;

use anyhow::Result;
use clap::{Args, Subcommand};

use crate::api::XplanClient;
use crate::reports::{ReportFormat, ReportGenerator, ReportType};

#[derive(Args)]
pub struct ReportArgs {
    #[command(subcommand)]
    pub command: ReportCommand,
}

#[derive(Subcommand)]
pub enum ReportCommand {
    /// Generate client summary report
    ClientSummary {
        /// Client ID
        client_id: String,

        /// Report format (pdf, csv, json)
        #[arg(long = "report-format", default_value = "pdf")]
        report_format: String,

        /// Output directory
        #[arg(long, short, default_value = ".")]
        output: PathBuf,
    },

    /// Generate portfolio valuation report
    PortfolioValuation {
        /// Client ID
        client_id: String,

        /// As-of date (YYYY-MM-DD)
        #[arg(long)]
        date: Option<String>,

        /// Report format (pdf, csv, json)
        #[arg(long = "report-format", default_value = "pdf")]
        report_format: String,

        /// Output directory
        #[arg(long, short, default_value = ".")]
        output: PathBuf,
    },

    /// Generate fee disclosure statement
    FeeDisclosure {
        /// Client ID
        client_id: String,

        /// Period (e.g., "annual", "2024")
        #[arg(long, default_value = "annual")]
        period: String,

        /// Report format (pdf, csv, json)
        #[arg(long = "report-format", default_value = "pdf")]
        report_format: String,

        /// Output directory
        #[arg(long, short, default_value = ".")]
        output: PathBuf,
    },

    /// Generate Statement of Advice
    Soa {
        /// Client ID
        client_id: String,

        /// Adviser name
        #[arg(long)]
        adviser_name: Option<String>,

        /// Report format (pdf, csv, json)
        #[arg(long = "report-format", default_value = "pdf")]
        report_format: String,

        /// Output directory
        #[arg(long, short, default_value = ".")]
        output: PathBuf,
    },

    /// List available report types
    Types,
}

pub async fn execute(args: ReportArgs, client: &XplanClient) -> Result<()> {
    let generator = ReportGenerator::new(client);

    match args.command {
        ReportCommand::ClientSummary {
            client_id,
            report_format,
            output,
        } => {
            let fmt = parse_format(&report_format)?;
            let path = generator
                .generate(ReportType::ClientSummary, &client_id, fmt, &output)
                .await?;
            println!("Report generated: {}", path.display());
        }

        ReportCommand::PortfolioValuation {
            client_id,
            date,
            report_format,
            output,
        } => {
            let fmt = parse_format(&report_format)?;
            let path = generator
                .generate(
                    ReportType::PortfolioValuation { as_of_date: date },
                    &client_id,
                    fmt,
                    &output,
                )
                .await?;
            println!("Report generated: {}", path.display());
        }

        ReportCommand::FeeDisclosure {
            client_id,
            period,
            report_format,
            output,
        } => {
            let fmt = parse_format(&report_format)?;
            let path = generator
                .generate(
                    ReportType::FeeDisclosure { period },
                    &client_id,
                    fmt,
                    &output,
                )
                .await?;
            println!("Report generated: {}", path.display());
        }

        ReportCommand::Soa {
            client_id,
            adviser_name,
            report_format,
            output,
        } => {
            let fmt = parse_format(&report_format)?;
            let path = generator
                .generate(
                    ReportType::StatementOfAdvice { adviser_name },
                    &client_id,
                    fmt,
                    &output,
                )
                .await?;
            println!("Report generated: {}", path.display());
        }

        ReportCommand::Types => {
            println!("Available Report Types:");
            println!("========================");
            println!("  client-summary      - Overview of client profile and current position");
            println!("  portfolio-valuation - Holdings, asset allocation, and performance");
            println!("  fee-disclosure      - Annual fee disclosure statement");
            println!("  soa                 - Statement of Advice");
            println!();
            println!("Supported Formats:");
            println!("  pdf  - PDF document");
            println!("  csv  - CSV spreadsheet");
            println!("  json - JSON data");
        }
    }

    Ok(())
}

fn parse_format(format: &str) -> Result<ReportFormat> {
    match format.to_lowercase().as_str() {
        "pdf" => Ok(ReportFormat::Pdf),
        "csv" => Ok(ReportFormat::Csv),
        "json" => Ok(ReportFormat::Json),
        _ => Err(crate::cli::error::usage(format!(
            "Unsupported format: {}. Use pdf, csv, or json.",
            format
        ))),
    }
}
