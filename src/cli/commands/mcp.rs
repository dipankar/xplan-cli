//! MCP server commands

use anyhow::Result;
use clap::{Args, Subcommand};

use crate::api::XplanClient;
use crate::mcp::McpServer;

#[derive(Args)]
pub struct McpArgs {
    #[command(subcommand)]
    pub command: McpCommand,
}

#[derive(Subcommand)]
pub enum McpCommand {
    /// Start MCP server
    Serve {
        /// Transport type
        #[arg(long, default_value = "stdio")]
        transport: String,

        /// Port for HTTP transport
        #[arg(long, default_value = "3000")]
        port: u16,

        /// Host for HTTP transport
        #[arg(long, default_value = "127.0.0.1")]
        host: String,
    },

    /// List available MCP tools
    Tools,

    /// List available MCP resources
    Resources,
}

pub async fn execute(args: McpArgs, client: XplanClient) -> Result<()> {
    match args.command {
        McpCommand::Serve { transport, port, host } => {
            let server = McpServer::new(client);

            match transport.to_lowercase().as_str() {
                "stdio" => {
                    println!("Starting MCP server on stdio...");
                    server.serve_stdio().await?;
                }
                "http" | "sse" => {
                    println!("Starting MCP server on http://{}:{}", host, port);
                    server.serve_http(&host, port).await?;
                }
                _ => {
                    anyhow::bail!("Unknown transport: {}. Use 'stdio' or 'http'.", transport);
                }
            }
        }

        McpCommand::Tools => {
            println!("Available MCP Tools:");
            println!("====================");
            println!();
            println!("  search_clients");
            println!("    Search for clients by name, email, or other criteria");
            println!("    Parameters: query (string), status (optional), limit (optional)");
            println!();
            println!("  get_client_details");
            println!("    Get full client profile with related data");
            println!("    Parameters: client_id (string), include (optional array)");
            println!();
            println!("  get_portfolio_summary");
            println!("    Get portfolio holdings and valuation");
            println!("    Parameters: client_id (string), include_transactions (optional bool)");
            println!();
            println!("  get_insurance_coverage");
            println!("    Get client's insurance coverage summary");
            println!("    Parameters: client_id (string)");
            println!();
            println!("  get_superannuation_balance");
            println!("    Get super fund details and balances");
            println!("    Parameters: client_id (string)");
            println!();
            println!("  get_risk_profile");
            println!("    Get client's risk profile and assessment");
            println!("    Parameters: client_id (string)");
            println!();
            println!("  update_risk_profile");
            println!("    Update client's risk profile");
            println!("    Parameters: client_id (string), profile (string), notes (optional)");
            println!();
            println!("  generate_report");
            println!("    Generate a PDF/CSV report");
            println!("    Parameters: client_id (string), report_type (string), format (string)");
            println!();
            println!("  list_documents");
            println!("    List documents for a client");
            println!("    Parameters: client_id (string), type (optional)");
        }

        McpCommand::Resources => {
            println!("Available MCP Resources:");
            println!("========================");
            println!();
            println!("  xplan://client/{{id}}");
            println!("    Client profile data");
            println!();
            println!("  xplan://client/{{id}}/portfolio");
            println!("    Client's portfolio summary");
            println!();
            println!("  xplan://client/{{id}}/insurance");
            println!("    Client's insurance coverage");
            println!();
            println!("  xplan://client/{{id}}/super");
            println!("    Client's superannuation details");
            println!();
            println!("  xplan://client/{{id}}/risk");
            println!("    Client's risk profile");
            println!();
            println!("  xplan://client/{{id}}/documents");
            println!("    Client's document list");
        }
    }

    Ok(())
}
