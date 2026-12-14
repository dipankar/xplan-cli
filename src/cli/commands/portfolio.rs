//! Portfolio management commands

use anyhow::Result;
use chrono::NaiveDate;
use clap::{Args, Subcommand};

use crate::api::XplanClient;
use crate::cli::{OutputFormat, Outputter};

#[derive(Args)]
pub struct PortfolioArgs {
    #[command(subcommand)]
    pub command: PortfolioCommand,
}

#[derive(Subcommand)]
pub enum PortfolioCommand {
    /// List portfolios for a client
    List {
        /// Client ID
        #[arg(long)]
        client: String,
    },

    /// Get portfolio details
    Get {
        /// Portfolio ID
        id: String,

        /// Include additional data
        #[arg(long, value_delimiter = ',')]
        include: Vec<String>,
    },

    /// Get portfolio holdings
    Holdings {
        /// Portfolio ID
        id: String,

        /// As-of date (YYYY-MM-DD)
        #[arg(long)]
        date: Option<String>,
    },

    /// Get portfolio transactions
    Transactions {
        /// Portfolio ID
        id: String,

        /// Start date (YYYY-MM-DD)
        #[arg(long)]
        start: Option<String>,

        /// End date (YYYY-MM-DD)
        #[arg(long)]
        end: Option<String>,

        /// Maximum results
        #[arg(long, default_value = "50")]
        limit: u32,
    },

    /// Get portfolio performance
    Performance {
        /// Portfolio ID
        id: String,

        /// Performance period (1y, 3y, 5y, ytd)
        #[arg(long, default_value = "1y")]
        period: String,
    },
}

pub async fn execute(
    args: PortfolioArgs,
    client: &XplanClient,
    format: OutputFormat,
) -> Result<()> {
    let out = Outputter::new(format);

    match args.command {
        PortfolioCommand::List { client: client_id } => {
            let portfolios = client.portfolios().list_for_client(&client_id).await?;
            out.output_list(&portfolios)?;
        }

        PortfolioCommand::Get { id, include } => {
            let portfolio = client.portfolios().get(&id).await?;
            out.output(&portfolio)?;

            for inc in include {
                match inc.to_lowercase().as_str() {
                    "holdings" => {
                        println!("\nHoldings:");
                        let holdings = client.portfolios().holdings(&id, None).await?;
                        out.output_list(&holdings)?;
                    }
                    "transactions" => {
                        println!("\nRecent Transactions:");
                        let txns = client
                            .portfolios()
                            .transactions(&id, None, None, None)
                            .await?;
                        // Print as JSON for now
                        println!("{}", serde_json::to_string_pretty(&txns)?);
                    }
                    _ => {}
                }
            }
        }

        PortfolioCommand::Holdings { id, date } => {
            let date_parsed = date.and_then(|d| NaiveDate::parse_from_str(&d, "%Y-%m-%d").ok());
            let holdings = client.portfolios().holdings(&id, date_parsed).await?;
            out.output_list(&holdings)?;
        }

        PortfolioCommand::Transactions {
            id,
            start,
            end,
            limit,
        } => {
            let start_date = start.and_then(|d| NaiveDate::parse_from_str(&d, "%Y-%m-%d").ok());
            let end_date = end.and_then(|d| NaiveDate::parse_from_str(&d, "%Y-%m-%d").ok());

            let pagination = Some(crate::api::Pagination::new().with_limit(limit));
            let transactions = client
                .portfolios()
                .transactions(&id, start_date, end_date, pagination)
                .await?;

            // Output as JSON for transactions
            println!("{}", serde_json::to_string_pretty(&transactions)?);
        }

        PortfolioCommand::Performance { id, period } => {
            let performance = client.portfolios().performance(&id, Some(&period)).await?;
            println!("{}", serde_json::to_string_pretty(&performance)?);
        }
    }

    Ok(())
}
