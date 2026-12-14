//! Authentication commands

use anyhow::Result;
use clap::{Args, Subcommand};

use crate::api::XplanClient;
use crate::config::{AuthMethod, Credentials, Settings};

#[derive(Args)]
pub struct AuthArgs {
    #[command(subcommand)]
    pub command: AuthCommand,
}

#[derive(Subcommand)]
pub enum AuthCommand {
    /// Login to Xplan
    Login {
        /// API Key (App ID)
        #[arg(long)]
        api_key: Option<String>,

        /// API Secret
        #[arg(long)]
        api_secret: Option<String>,

        /// Username for basic auth
        #[arg(short, long)]
        username: Option<String>,

        /// TOTP secret for 2FA
        #[arg(long)]
        totp_secret: Option<String>,

        /// Use OAuth flow
        #[arg(long)]
        oauth: bool,
    },

    /// Logout and clear credentials
    Logout,

    /// Show authentication status
    Status,
}

pub async fn execute(args: AuthArgs, client: &XplanClient, _settings: &Settings) -> Result<()> {
    match args.command {
        AuthCommand::Login {
            api_key,
            api_secret,
            username,
            totp_secret,
            oauth,
        } => login(api_key, api_secret, username, totp_secret, oauth).await,
        AuthCommand::Logout => logout().await,
        AuthCommand::Status => status(client).await,
    }
}

async fn login(
    api_key: Option<String>,
    api_secret: Option<String>,
    username: Option<String>,
    totp_secret: Option<String>,
    oauth: bool,
) -> Result<()> {
    let mut credentials = Credentials::default();

    if oauth {
        // OAuth flow would be implemented here
        println!("OAuth login flow not yet implemented.");
        println!("Please use API key authentication with --api-key and --api-secret");
        return Ok(());
    }

    if let (Some(key), Some(secret)) = (api_key, api_secret) {
        credentials.app_id = Some(key);
        credentials.app_secret = Some(secret);
        credentials.auth_method = AuthMethod::ApiKey;
        println!("Configured API key authentication.");
    } else if let Some(user) = username {
        credentials.username = Some(user);
        credentials.totp_secret = totp_secret;
        credentials.auth_method = AuthMethod::Basic;
        println!("Configured basic authentication.");
        println!("Note: You will need to complete login with your password on first API call.");
    } else {
        println!("Please provide authentication credentials:");
        println!("  --api-key <KEY> --api-secret <SECRET>  for API key auth");
        println!("  --username <USER> [--totp-secret <SECRET>]  for basic auth");
        println!("  --oauth  for OAuth2 flow");
        return Ok(());
    }

    credentials.save()?;
    println!("Credentials saved successfully.");

    Ok(())
}

async fn logout() -> Result<()> {
    Credentials::delete()?;
    println!("Logged out successfully. Credentials cleared.");
    Ok(())
}

async fn status(client: &XplanClient) -> Result<()> {
    let auth = client.auth_handler().await;
    let creds = auth.credentials();

    println!("Authentication Status");
    println!("=====================");

    if client.is_mock() {
        println!("Mode: Mock (no authentication required)");
        return Ok(());
    }

    match creds.auth_method {
        AuthMethod::None => {
            println!("Status: Not authenticated");
            println!("Run 'xplan auth login' to configure credentials.");
        }
        AuthMethod::OAuth => {
            println!("Method: OAuth 2.0");
            if creds.has_valid_token() {
                println!("Status: Authenticated");
                if let Some(expires) = creds.expires_at {
                    let dt = chrono::DateTime::from_timestamp(expires, 0);
                    if let Some(dt) = dt {
                        println!("Token expires: {}", dt.format("%Y-%m-%d %H:%M:%S UTC"));
                    }
                }
            } else if creds.access_token.is_some() {
                println!("Status: Token expired");
                println!("Run 'xplan auth login --oauth' to refresh.");
            } else {
                println!("Status: Not authenticated");
            }
        }
        AuthMethod::Basic => {
            println!("Method: Basic Authentication");
            if let Some(ref user) = creds.username {
                println!("Username: {}", user);
            }
            if creds.totp_secret.is_some() {
                println!("2FA: Configured");
            }
            if auth.is_authenticated() {
                println!("Status: Authenticated");
            } else {
                println!("Status: Credentials configured, not yet authenticated");
            }
        }
        AuthMethod::ApiKey => {
            println!("Method: API Key");
            if let Some(ref app_id) = creds.app_id {
                // Show only first 8 characters
                let masked = if app_id.len() > 8 {
                    format!("{}...", &app_id[..8])
                } else {
                    app_id.clone()
                };
                println!("App ID: {}", masked);
            }
            println!("Status: Configured");
        }
    }

    Ok(())
}
