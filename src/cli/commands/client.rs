//! Client management commands

use anyhow::Result;
use clap::{Args, Subcommand};

use crate::api::models::*;
use crate::api::XplanClient;
use crate::cli::error::usage;
use crate::cli::{OutputFormat, Outputter};

#[derive(Args)]
pub struct ClientArgs {
    #[command(subcommand)]
    pub command: ClientCommand,
}

#[derive(Subcommand)]
pub enum ClientCommand {
    /// List all clients
    List {
        /// Filter by status
        #[arg(long)]
        status: Option<String>,

        /// Filter by adviser ID
        #[arg(long)]
        adviser: Option<String>,

        /// Include archived clients
        #[arg(long)]
        include_archived: bool,

        /// Maximum number of results
        #[arg(long, default_value = "50")]
        limit: u32,
    },

    /// Get client details
    Get {
        /// Client ID
        id: String,

        /// Include related data
        #[arg(long, value_delimiter = ',')]
        include: Vec<String>,
    },

    /// Search clients
    Search {
        /// Search query
        query: String,

        /// Search specific fields (accepted but not yet applied)
        #[arg(long, value_delimiter = ',')]
        fields: Vec<String>,

        /// Maximum results
        #[arg(long, default_value = "20")]
        limit: u32,
    },

    /// Create a new client
    Create {
        /// First name
        #[arg(long)]
        first_name: String,

        /// Last name
        #[arg(long)]
        last_name: String,

        /// Email address
        #[arg(long)]
        email: Option<String>,

        /// Phone number
        #[arg(long)]
        phone: Option<String>,

        /// Date of birth (YYYY-MM-DD)
        #[arg(long)]
        dob: Option<String>,

        /// Adviser ID
        #[arg(long)]
        adviser: Option<String>,
    },

    /// Update a client
    Update {
        /// Client ID
        id: String,

        /// First name
        #[arg(long)]
        first_name: Option<String>,

        /// Last name
        #[arg(long)]
        last_name: Option<String>,

        /// Email address
        #[arg(long)]
        email: Option<String>,

        /// Phone number
        #[arg(long)]
        phone: Option<String>,

        /// Status
        #[arg(long)]
        status: Option<String>,
    },
}

pub async fn execute(args: ClientArgs, client: &XplanClient, format: OutputFormat) -> Result<()> {
    let out = Outputter::new(format);

    match args.command {
        ClientCommand::List {
            status,
            adviser,
            include_archived,
            limit,
        } => {
            let mut filter = ClientFilter::new();

            if let Some(s) = status {
                filter.status = Some(parse_status(&s)?);
            }

            if let Some(adv) = adviser {
                filter = filter.with_adviser(adv);
            }

            if include_archived {
                filter = filter.include_archived();
            }

            let clients = client.clients().search(filter).await?;
            let limited: Vec<_> = clients.into_iter().take(limit as usize).collect();
            out.output_list(&limited)?;
        }

        ClientCommand::Get { id, include } if format.is_json() && !include.is_empty() => {
            // Emit a single JSON document: the client plus requested related data.
            let client_data = client.clients().get(&id).await?;
            let mut value = serde_json::to_value(&client_data)?;
            for inc in include {
                match inc.to_lowercase().as_str() {
                    "portfolio" | "portfolios" => {
                        value["portfolios"] =
                            serde_json::to_value(client.portfolios().list_for_client(&id).await?)?;
                    }
                    "insurance" => {
                        value["insurance"] =
                            serde_json::to_value(client.insurance().list_for_client(&id).await?)?;
                    }
                    "super" | "superannuation" => {
                        value["superannuation"] = serde_json::to_value(
                            client.superannuation().list_for_client(&id).await?,
                        )?;
                    }
                    "risk" => {
                        value["risk_profile"] = match client.risk_profiles().get(&id).await {
                            Ok(p) => serde_json::to_value(p)?,
                            Err(_) => serde_json::Value::Null,
                        };
                    }
                    other => {
                        return Err(usage(format!(
                            "Unknown include '{}' (expected portfolio, insurance, super or risk)",
                            other
                        )))
                    }
                }
            }
            if matches!(format, OutputFormat::Json) {
                println!("{}", serde_json::to_string_pretty(&value)?);
            } else {
                println!("{}", value);
            }
        }

        ClientCommand::Get { id, include } => {
            let client_data = client.clients().get(&id).await?;
            out.output(&client_data)?;

            // If requested, include related data
            for inc in include {
                match inc.to_lowercase().as_str() {
                    "portfolio" | "portfolios" => {
                        println!("\nPortfolios:");
                        let portfolios = client.portfolios().list_for_client(&id).await?;
                        out.output_list(&portfolios)?;
                    }
                    "insurance" => {
                        println!("\nInsurance:");
                        let policies = client.insurance().list_for_client(&id).await?;
                        out.output_list(&policies)?;
                    }
                    "super" | "superannuation" => {
                        println!("\nSuperannuation:");
                        let funds = client.superannuation().list_for_client(&id).await?;
                        out.output_list(&funds)?;
                    }
                    "risk" => {
                        println!("\nRisk Profile:");
                        if let Ok(profile) = client.risk_profiles().get(&id).await {
                            out.output(&profile)?;
                        }
                    }
                    other => {
                        return Err(usage(format!(
                            "Unknown include '{}' (expected portfolio, insurance, super or risk)",
                            other
                        )))
                    }
                }
            }
        }

        ClientCommand::Search {
            query,
            fields: _,
            limit,
        } => {
            let filter = ClientFilter::new().with_query(&query);
            let results = client.clients().search(filter).await?;
            let limited: Vec<_> = results.into_iter().take(limit as usize).collect();
            out.output_list(&limited)?;
        }

        ClientCommand::Create {
            first_name,
            last_name,
            email,
            phone,
            dob,
            adviser,
        } => {
            let dob_parsed =
                dob.and_then(|d| chrono::NaiveDate::parse_from_str(&d, "%Y-%m-%d").ok());

            let request = CreateClientRequest {
                first_name,
                last_name,
                email,
                phone,
                date_of_birth: dob_parsed,
                adviser_id: adviser,
            };

            let created = client.clients().create(request).await?;
            out.success(&format!("Client created with ID: {}", created.id));
            out.output(&created)?;
        }

        ClientCommand::Update {
            id,
            first_name,
            last_name,
            email,
            phone,
            status,
        } => {
            let status_parsed = status.as_deref().map(parse_status).transpose()?;

            let request = UpdateClientRequest {
                first_name,
                last_name,
                email,
                phone,
                status: status_parsed,
                adviser_id: None,
            };

            let updated = client.clients().update(&id, request).await?;
            out.success(&format!("Client {} updated", id));
            out.output(&updated)?;
        }
    }

    Ok(())
}

fn parse_status(s: &str) -> Result<EntityStatus> {
    match s.to_lowercase().as_str() {
        "active" => Ok(EntityStatus::Active),
        "archived" => Ok(EntityStatus::Archived),
        "prospect" => Ok(EntityStatus::Prospect),
        "deceased" => Ok(EntityStatus::Deceased),
        other => Err(usage(format!(
            "Invalid status '{}' (expected active, archived, prospect or deceased)",
            other
        ))),
    }
}
