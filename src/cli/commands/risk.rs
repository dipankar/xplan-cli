//! Risk profile management commands

use anyhow::Result;
use clap::{Args, Subcommand};

use crate::api::models::{RiskProfileLevel, UpdateRiskProfileRequest};
use crate::api::XplanClient;
use crate::cli::{OutputFormat, Outputter};

#[derive(Args)]
pub struct RiskArgs {
    #[command(subcommand)]
    pub command: RiskCommand,
}

#[derive(Subcommand)]
pub enum RiskCommand {
    /// Get risk profile for a client
    Get {
        /// Client ID
        client_id: String,
    },

    /// Update risk profile for a client
    Update {
        /// Client ID
        client_id: String,

        /// Risk profile level
        #[arg(long)]
        profile: String,

        /// Assessment notes
        #[arg(long)]
        notes: Option<String>,

        /// Time horizon in years
        #[arg(long)]
        time_horizon: Option<u32>,
    },

    /// List available risk profile options
    Options,
}

pub async fn execute(args: RiskArgs, client: &XplanClient, format: OutputFormat) -> Result<()> {
    let out = Outputter::new(format);

    match args.command {
        RiskCommand::Get { client_id } => {
            let profile = client.risk_profiles().get(&client_id).await?;
            out.output(&profile)?;

            // Show typical allocation
            let allocation = profile.profile.typical_allocation();
            println!("\nTypical Asset Allocation:");
            println!("  Growth Assets:    {}", allocation.growth_assets);
            println!("  Defensive Assets: {}", allocation.defensive_assets);
        }

        RiskCommand::Update {
            client_id,
            profile,
            notes,
            time_horizon,
        } => {
            let profile_level = RiskProfileLevel::from_str_loose(&profile).ok_or_else(|| {
                crate::cli::error::usage(format!("Invalid risk profile: {}", profile))
            })?;

            let request = UpdateRiskProfileRequest {
                profile: profile_level,
                notes,
                assessment_method: Some("CLI Update".to_string()),
                time_horizon,
            };

            let updated = client.risk_profiles().update(&client_id, request).await?;
            out.output_with_success(
                &updated,
                &format!("Risk profile updated to: {}", updated.profile),
            )?;
        }

        RiskCommand::Options => {
            let options = client.risk_profiles().list_options().await?;

            println!("Available Risk Profile Options:");
            println!("================================");
            for option in options {
                let alloc = option.typical_allocation();
                println!(
                    "  {:15} - Growth: {:5}, Defensive: {:5}",
                    option.to_string(),
                    alloc.growth_assets,
                    alloc.defensive_assets
                );
            }
        }
    }

    Ok(())
}
