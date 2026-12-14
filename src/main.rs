use std::io::IsTerminal;

use clap::{Parser, Subcommand};
use tracing_subscriber::{fmt, prelude::*, EnvFilter};

use xplan_cli::cli::{commands, error, OutputFormat};
use xplan_cli::{api, config};

/// Unofficial agent-focused CLI for IRESS Xplan financial planning software
#[derive(Parser)]
#[command(name = "xplan")]
#[command(author, version, about, long_about = None)]
#[command(propagate_version = true)]
pub struct Cli {
    /// Enable verbose (debug) logging on stderr
    #[arg(short, long, global = true)]
    verbose: bool,

    /// Output format [default: output.default_format from config, else table]
    #[arg(short, long, global = true)]
    format: Option<OutputFormat>,

    /// Use mock data instead of real API (also: XPLAN_MOCK=true or mock.enabled)
    #[arg(long, global = true)]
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

fn init_logging(verbose: bool, color: bool) {
    let default = if verbose { "debug" } else { "warn" };
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new(default));

    // All diagnostics go to stderr so stdout carries only command output
    // (and, for `mcp serve`, only JSON-RPC messages).
    let _ = tracing_subscriber::registry()
        .with(
            fmt::layer()
                .with_writer(std::io::stderr)
                .with_ansi(color && std::io::stderr().is_terminal()),
        )
        .with(filter)
        .try_init();
}

#[tokio::main]
async fn main() {
    let cli = Cli::parse();

    // Settings errors are reported in the requested format (or table).
    let settings = match config::Settings::load() {
        Ok(s) => s,
        Err(e) => {
            let format = cli.format.unwrap_or_default();
            let err = anyhow::Error::from(e);
            eprintln!("{}", error::render(&err, format));
            std::process::exit(error::classify(&err).exit_code);
        }
    };

    init_logging(cli.verbose, settings.output.color);

    let format = resolve_format(cli.format, &settings);
    let mock = cli.mock || settings.mock.enabled;

    let result = run(cli.command, format, mock, &settings).await;

    if let Err(err) = result {
        eprintln!("{}", error::render(&err, format));
        std::process::exit(error::classify(&err).exit_code);
    }
}

/// `--format` wins; otherwise `output.default_format`. With `output.pretty = false`,
/// `json` is emitted compactly.
fn resolve_format(flag: Option<OutputFormat>, settings: &config::Settings) -> OutputFormat {
    let format = flag.unwrap_or_else(|| {
        OutputFormat::parse_name(&settings.output.default_format).unwrap_or_else(|| {
            tracing::warn!(
                "Ignoring unknown output.default_format '{}'",
                settings.output.default_format
            );
            OutputFormat::Table
        })
    });
    match format {
        OutputFormat::Json if !settings.output.pretty => OutputFormat::JsonCompact,
        other => other,
    }
}

async fn run(
    command: Commands,
    format: OutputFormat,
    mock: bool,
    settings: &config::Settings,
) -> anyhow::Result<()> {
    // `config` commands must work even when credentials are unavailable.
    if let Commands::Config(args) = command {
        return commands::config::execute(args, settings, format).await;
    }

    let client = if mock {
        api::XplanClient::mock()
    } else {
        api::XplanClient::new(settings)?
    };

    match command {
        Commands::Auth(args) => commands::auth::execute(args, &client, settings).await,
        Commands::Client(args) => commands::client::execute(args, &client, format).await,
        Commands::Portfolio(args) => commands::portfolio::execute(args, &client, format).await,
        Commands::Insurance(args) => commands::insurance::execute(args, &client, format).await,
        Commands::Super(args) => commands::super_fund::execute(args, &client, format).await,
        Commands::Risk(args) => commands::risk::execute(args, &client, format).await,
        Commands::Document(args) => commands::document::execute(args, &client, format).await,
        Commands::Report(args) => commands::report::execute(args, &client).await,
        Commands::Mcp(args) => commands::mcp::execute(args, client).await,
        Commands::Config(_) => unreachable!("handled above"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cli_definition_is_valid() {
        use clap::CommandFactory;
        Cli::command().debug_assert();
    }

    #[test]
    fn format_resolution() {
        let mut s = config::Settings::default();
        assert!(matches!(resolve_format(None, &s), OutputFormat::Table));
        s.output.default_format = "json".into();
        assert!(matches!(resolve_format(None, &s), OutputFormat::Json));
        s.output.pretty = false;
        assert!(matches!(
            resolve_format(None, &s),
            OutputFormat::JsonCompact
        ));
        assert!(matches!(
            resolve_format(Some(OutputFormat::Csv), &s),
            OutputFormat::Csv
        ));
        s.output.default_format = "bogus".into();
        assert!(matches!(resolve_format(None, &s), OutputFormat::Table));
    }
}
