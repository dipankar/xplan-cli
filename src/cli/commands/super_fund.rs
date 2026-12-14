//! Superannuation management commands

use anyhow::Result;
use clap::{Args, Subcommand};

use crate::api::XplanClient;
use crate::cli::{OutputFormat, Outputter};

#[derive(Args)]
pub struct SuperArgs {
    #[command(subcommand)]
    pub command: SuperCommand,
}

#[derive(Subcommand)]
pub enum SuperCommand {
    /// List super funds for a client
    List {
        /// Client ID
        #[arg(long)]
        client: String,
    },

    /// Get super fund details
    Get {
        /// Fund ID
        id: String,
    },

    /// Get contributions for a fund
    Contributions {
        /// Fund ID
        fund_id: String,

        /// Financial year (e.g., 2024)
        #[arg(long)]
        year: Option<String>,
    },

    /// Get contribution caps for a client
    Caps {
        /// Client ID
        client_id: String,

        /// Financial year
        #[arg(long)]
        year: Option<String>,
    },

    /// Get investment options for a fund
    Options {
        /// Fund ID
        fund_id: String,
    },
}

pub async fn execute(args: SuperArgs, client: &XplanClient, format: OutputFormat) -> Result<()> {
    let out = Outputter::new(format);

    match args.command {
        SuperCommand::List { client: client_id } => {
            let funds = client.superannuation().list_for_client(&client_id).await?;
            out.output_list(&funds)?;
        }

        SuperCommand::Get { id } => {
            let fund = client.superannuation().get(&id).await?;
            println!("{}", serde_json::to_string_pretty(&fund)?);
        }

        SuperCommand::Contributions { fund_id, year } => {
            let contributions = client
                .superannuation()
                .contributions(&fund_id, year.as_deref())
                .await?;
            println!("{}", serde_json::to_string_pretty(&contributions)?);
        }

        SuperCommand::Caps { client_id, year } => {
            let caps = client
                .superannuation()
                .contribution_caps(&client_id, year.as_deref())
                .await?;

            println!("Contribution Caps for FY{}", caps.financial_year);
            println!("================================");
            println!();
            println!("Concessional (before-tax):");
            println!("  Cap:       {}", caps.concessional_cap);
            println!("  Used:      {}", caps.concessional_used);
            println!("  Remaining: {}", caps.concessional_remaining);
            println!();
            println!("Non-Concessional (after-tax):");
            println!("  Cap:       {}", caps.non_concessional_cap);
            println!("  Used:      {}", caps.non_concessional_used);
            println!("  Remaining: {}", caps.non_concessional_remaining);
            println!();
            if caps.bring_forward_available {
                if let Some(ref amount) = caps.bring_forward_amount {
                    println!("Bring-forward available: {}", amount);
                }
            }
        }

        SuperCommand::Options { fund_id } => {
            let options = client.superannuation().investment_options(&fund_id).await?;
            println!("{}", serde_json::to_string_pretty(&options)?);
        }
    }

    Ok(())
}
