//! Document management commands

use std::path::PathBuf;

use anyhow::Result;
use clap::{Args, Subcommand};

use crate::api::models::{DocumentFilter, DocumentType, UploadDocumentRequest};
use crate::api::XplanClient;
use crate::cli::{OutputFormat, Outputter};

#[derive(Args)]
pub struct DocumentArgs {
    #[command(subcommand)]
    pub command: DocumentCommand,
}

#[derive(Subcommand)]
pub enum DocumentCommand {
    /// List documents
    List {
        /// Client ID
        #[arg(long)]
        client: Option<String>,

        /// Document type filter
        #[arg(long, short)]
        r#type: Option<String>,

        /// Maximum results
        #[arg(long, default_value = "50")]
        limit: u32,
    },

    /// Get document details
    Get {
        /// Document ID
        id: String,
    },

    /// Upload a document
    Upload {
        /// Client ID
        client_id: String,

        /// Path to file
        #[arg(long)]
        file: PathBuf,

        /// Document type
        #[arg(long, short)]
        r#type: String,

        /// Document name/title
        #[arg(long)]
        name: Option<String>,

        /// Description
        #[arg(long)]
        description: Option<String>,

        /// Category
        #[arg(long)]
        category: Option<String>,
    },

    /// Download a document
    Download {
        /// Document ID
        doc_id: String,

        /// Output directory
        #[arg(long, short, default_value = ".")]
        output: PathBuf,
    },

    /// Delete a document
    Delete {
        /// Document ID
        doc_id: String,

        /// Skip confirmation
        #[arg(long)]
        force: bool,
    },
}

pub async fn execute(args: DocumentArgs, client: &XplanClient, format: OutputFormat) -> Result<()> {
    let out = Outputter::new(format);

    match args.command {
        DocumentCommand::List {
            client: client_id,
            r#type,
            limit,
        } => {
            let mut filter = DocumentFilter::default();

            if let Some(cid) = client_id {
                filter.client_id = Some(cid);
            }

            if let Some(t) = r#type {
                filter.document_type = DocumentType::from_str_loose(&t);
            }

            let pagination = Some(crate::api::Pagination::new().with_limit(limit));
            let documents = client.documents().list(filter, pagination).await?;
            out.output_list(&documents)?;
        }

        DocumentCommand::Get { id } => {
            let document = client.documents().get(&id).await?;
            println!("{}", serde_json::to_string_pretty(&document)?);
        }

        DocumentCommand::Upload {
            client_id,
            file,
            r#type,
            name,
            description,
            category,
        } => {
            if !file.exists() {
                return Err(crate::cli::error::usage(format!(
                    "File not found: {}",
                    file.display()
                )));
            }

            let doc_type = DocumentType::from_str_loose(&r#type).unwrap_or(DocumentType::Other);

            let doc_name = name.unwrap_or_else(|| {
                file.file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("Untitled")
                    .to_string()
            });

            let request = UploadDocumentRequest {
                client_id,
                name: doc_name,
                document_type: doc_type,
                file_path: file,
                description,
                category,
                tags: vec![],
            };

            let uploaded = client.documents().upload(request).await?;
            out.success(&format!("Document uploaded with ID: {}", uploaded.id));
        }

        DocumentCommand::Download { doc_id, output } => {
            let content = client.documents().download(&doc_id).await?;

            let output_path = if output.is_dir() {
                output.join(&content.file_name)
            } else {
                output
            };

            std::fs::write(&output_path, &content.data)?;
            println!("Downloaded to: {}", output_path.display());
        }

        DocumentCommand::Delete { doc_id, force } => {
            if !force {
                println!("Are you sure you want to delete document {}?", doc_id);
                println!("Use --force to skip this confirmation.");
                return Ok(());
            }

            client.documents().delete(&doc_id).await?;
            out.success(&format!("Document {} deleted", doc_id));
        }
    }

    Ok(())
}
