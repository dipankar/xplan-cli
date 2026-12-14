//! Insurance policy management commands

use anyhow::Result;
use clap::{Args, Subcommand};

use crate::api::models::InsurancePolicyType;
use crate::api::XplanClient;
use crate::cli::{OutputFormat, Outputter};

#[derive(Args)]
pub struct InsuranceArgs {
    #[command(subcommand)]
    pub command: InsuranceCommand,
}

#[derive(Subcommand)]
pub enum InsuranceCommand {
    /// List insurance policies for a client
    List {
        /// Client ID
        #[arg(long)]
        client: String,
    },

    /// Get insurance policy details
    Get {
        /// Policy ID
        id: String,
    },

    /// List policies by type
    Policies {
        /// Policy type (life, tpd, income, trauma)
        #[arg(long, short)]
        r#type: String,
    },

    /// Get insurance coverage summary for a client
    Coverage {
        /// Client ID
        client_id: String,
    },
}

pub async fn execute(
    args: InsuranceArgs,
    client: &XplanClient,
    format: OutputFormat,
) -> Result<()> {
    let out = Outputter::new(format);

    match args.command {
        InsuranceCommand::List { client: client_id } => {
            let policies = client.insurance().list_for_client(&client_id).await?;
            out.output_list(&policies)?;
        }

        InsuranceCommand::Get { id } => {
            let policy = client.insurance().get(&id).await?;
            println!("{}", serde_json::to_string_pretty(&policy)?);
        }

        InsuranceCommand::Policies { r#type } => {
            let policy_type = match r#type.to_lowercase().as_str() {
                "life" => InsurancePolicyType::Life,
                "tpd" => InsurancePolicyType::Tpd,
                "income" => InsurancePolicyType::Income,
                "trauma" => InsurancePolicyType::Trauma,
                "child" | "childcover" => InsurancePolicyType::ChildCover,
                "buysell" | "buy-sell" => InsurancePolicyType::BuySell,
                "keyperson" | "key-person" => InsurancePolicyType::KeyPerson,
                _ => InsurancePolicyType::Other,
            };

            let policies = client.insurance().list_by_type(policy_type).await?;
            out.output_list(&policies)?;
        }

        InsuranceCommand::Coverage { client_id } => {
            let coverage = client.insurance().coverage(&client_id).await?;

            println!("Insurance Coverage Summary for {}", client_id);
            println!("=========================================");
            println!("Life Cover:      {}", coverage.total_life_cover);
            println!("TPD Cover:       {}", coverage.total_tpd_cover);
            println!("Income Cover:    {}", coverage.total_income_cover);
            println!("Trauma Cover:    {}", coverage.total_trauma_cover);
            println!("-----------------------------------------");
            println!("Annual Premium:  {}", coverage.total_annual_premium);
            println!();
            println!("Policies ({}):", coverage.policies.len());
            out.output_list(&coverage.policies)?;
        }
    }

    Ok(())
}
