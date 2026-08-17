//! MCP resource definitions

use std::sync::Arc;
use anyhow::Result;
use serde_json::json;
use tokio::sync::RwLock;

use crate::api::models::*;
use crate::api::XplanClient;

/// Xplan MCP resources
pub struct XplanResources {
    client: Arc<RwLock<XplanClient>>,
}

impl XplanResources {
    pub fn new(client: Arc<RwLock<XplanClient>>) -> Self {
        Self { client }
    }

    /// List available resources
    pub fn list_resources(&self) -> Vec<serde_json::Value> {
        vec![
            json!({
                "uri": "xplan://clients",
                "name": "All Clients",
                "description": "List of all clients in Xplan",
                "mimeType": "application/json"
            }),
            json!({
                "uri": "xplan://client/{id}",
                "name": "Client Profile",
                "description": "Individual client profile data",
                "mimeType": "application/json"
            }),
            json!({
                "uri": "xplan://client/{id}/portfolio",
                "name": "Client Portfolio",
                "description": "Client's portfolio summary",
                "mimeType": "application/json"
            }),
            json!({
                "uri": "xplan://client/{id}/insurance",
                "name": "Client Insurance",
                "description": "Client's insurance coverage",
                "mimeType": "application/json"
            }),
            json!({
                "uri": "xplan://client/{id}/super",
                "name": "Client Superannuation",
                "description": "Client's superannuation details",
                "mimeType": "application/json"
            }),
            json!({
                "uri": "xplan://client/{id}/risk",
                "name": "Client Risk Profile",
                "description": "Client's risk profile",
                "mimeType": "application/json"
            }),
            json!({
                "uri": "xplan://client/{id}/documents",
                "name": "Client Documents",
                "description": "Client's document list",
                "mimeType": "application/json"
            }),
        ]
    }

    /// Read a resource by URI
    pub async fn read_resource(&self, uri: &str) -> Result<serde_json::Value> {
        let client = self.client.read().await;

        // Parse the URI
        let parts: Vec<&str> = uri.trim_start_matches("xplan://").split('/').collect();

        match parts.as_slice() {
            ["clients"] => {
                let clients = client.clients().list(None).await?;
                Ok(json!({
                    "contents": [{
                        "uri": uri,
                        "mimeType": "application/json",
                        "text": serde_json::to_string_pretty(&clients)?
                    }]
                }))
            }
            ["client", id] => {
                let client_data = client.clients().get(id).await?;
                Ok(json!({
                    "contents": [{
                        "uri": uri,
                        "mimeType": "application/json",
                        "text": serde_json::to_string_pretty(&client_data)?
                    }]
                }))
            }
            ["client", id, "portfolio"] => {
                let portfolios = client.portfolios().list_for_client(id).await?;
                let total: f64 = portfolios.iter().map(|p| p.total_value.amount).sum();
                Ok(json!({
                    "contents": [{
                        "uri": uri,
                        "mimeType": "application/json",
                        "text": serde_json::to_string_pretty(&json!({
                            "portfolios": portfolios,
                            "total_value": total
                        }))?
                    }]
                }))
            }
            ["client", id, "insurance"] => {
                let coverage = client.insurance().coverage(id).await?;
                Ok(json!({
                    "contents": [{
                        "uri": uri,
                        "mimeType": "application/json",
                        "text": serde_json::to_string_pretty(&coverage)?
                    }]
                }))
            }
            ["client", id, "super"] => {
                let funds = client.superannuation().list_for_client(id).await?;
                Ok(json!({
                    "contents": [{
                        "uri": uri,
                        "mimeType": "application/json",
                        "text": serde_json::to_string_pretty(&funds)?
                    }]
                }))
            }
            ["client", id, "risk"] => {
                let profile = client.risk_profiles().get(id).await?;
                Ok(json!({
                    "contents": [{
                        "uri": uri,
                        "mimeType": "application/json",
                        "text": serde_json::to_string_pretty(&profile)?
                    }]
                }))
            }
            ["client", id, "documents"] => {
                let filter = DocumentFilter::for_client(*id);
                let documents = client.documents().list(filter, None).await?;
                Ok(json!({
                    "contents": [{
                        "uri": uri,
                        "mimeType": "application/json",
                        "text": serde_json::to_string_pretty(&documents)?
                    }]
                }))
            }
            _ => Err(anyhow::anyhow!("Unknown resource URI: {}", uri)),
        }
    }
}
