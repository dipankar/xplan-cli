use anyhow::Result;
use clap::{Parser, Subcommand};
use tracing_subscriber::{fmt, prelude::*, EnvFilter};

mod api;
mod cli;
mod config;
mod mcp;
mod mock;
mod reports;

use cli::commands;

/// Agent-focused CLI for IRESS Xplan financial planning software
#[derive(Parser)]
#[command(name = "xplan")]
#[command(author, version, about, long_about = None)]
#[command(propagate_version = true)]
pub struct Cli {
    /// Enable verbose output
    #[arg(short, long, global = true)]
    verbose: bool,

    /// Output format
    #[arg(short, long, global = true, default_value = "table")]
    format: cli::OutputFormat,

    /// Use mock data instead of real API
    #[arg(long, global = true, env = "XPLAN_MOCK")]
    mock: bool,

    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
pub enum Commands {
    /// Authentication management
    Auth(commands::auth::AuthArgs),

    /// Client management
    Client(commands::client::ClientArgs),

    /// Portfolio management
    Portfolio(commands::portfolio::PortfolioArgs),

    /// Insurance policy management
    Insurance(commands::insurance::InsuranceArgs),

    /// Superannuation management
    Super(commands::super_fund::SuperArgs),

    /// Risk profile management
    Risk(commands::risk::RiskArgs),

    /// Document management
    Document(commands::document::DocumentArgs),

    /// Report generation
    Report(commands::report::ReportArgs),

    /// MCP server commands
    Mcp(commands::mcp::McpArgs),

    /// Configuration management
    Config(commands::config::ConfigArgs),
}

#[tokio::main]
async fn main() -> Result<()> {
    // Initialize logging
    let filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| EnvFilter::new("info"));

    tracing_subscriber::registry()
        .with(fmt::layer())
        .with(filter)
        .init();

    let cli = Cli::parse();

    // Load configuration
    let settings = config::Settings::load()?;

    // Create API client (with mock mode if specified)
    let client = if cli.mock {
        api::XplanClient::mock()
    } else {
        api::XplanClient::new(&settings)?
    };

    // Execute command
    let result = match cli.command {
        Commands::Auth(args) => commands::auth::execute(args, &client, &settings).await,
        Commands::Client(args) => commands::client::execute(args, &client, cli.format).await,
        Commands::Portfolio(args) => commands::portfolio::execute(args, &client, cli.format).await,
        Commands::Insurance(args) => commands::insurance::execute(args, &client, cli.format).await,
        Commands::Super(args) => commands::super_fund::execute(args, &client, cli.format).await,
        Commands::Risk(args) => commands::risk::execute(args, &client, cli.format).await,
        Commands::Document(args) => commands::document::execute(args, &client, cli.format).await,
        Commands::Report(args) => commands::report::execute(args, &client).await,
        Commands::Mcp(args) => commands::mcp::execute(args, client).await,
        Commands::Config(args) => commands::config::execute(args, &settings).await,
    };

    if let Err(e) = result {
        tracing::error!("Command failed: {}", e);
        std::process::exit(1);
    }

    Ok(())
}
