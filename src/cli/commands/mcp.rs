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
        McpCommand::Serve {
            transport,
            port,
            host,
        } => {
            let server = McpServer::new(client);

            match transport.to_lowercase().as_str() {
                "stdio" => {
                    // stdout is reserved for JSON-RPC messages.
                    tracing::info!("Starting MCP server on stdio");
                    server.serve_stdio().await?;
                }
                "http" | "sse" => {
                    server.serve_http(&host, port).await?;
                }
                _ => {
                    return Err(crate::cli::error::usage(format!(
                        "Unknown transport: {}. Use 'stdio' or 'http'.",
                        transport
                    )));
                }
            }
        }

        McpCommand::Tools => {
            let tools = McpServer::new(client).tool_definitions();
            println!("Available MCP Tools:");
            println!("====================");
            for tool in tools {
                let name = tool["name"].as_str().unwrap_or_default();
                let desc = tool["description"].as_str().unwrap_or_default();
                let required: Vec<&str> = tool["inputSchema"]["required"]
                    .as_array()
                    .map(|a| a.iter().filter_map(|v| v.as_str()).collect())
                    .unwrap_or_default();
                let params: Vec<String> = tool["inputSchema"]["properties"]
                    .as_object()
                    .map(|o| {
                        o.keys()
                            .map(|k| {
                                if required.contains(&k.as_str()) {
                                    k.clone()
                                } else {
                                    format!("{k}?")
                                }
                            })
                            .collect()
                    })
                    .unwrap_or_default();
                println!();
                println!("  {name}");
                println!("    {desc}");
                println!("    Parameters: {}", params.join(", "));
            }
        }

        McpCommand::Resources => {
            println!("Available MCP Resources:");
            println!("========================");
            println!();
            println!("  xplan://clients");
            println!("    List of all clients");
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
