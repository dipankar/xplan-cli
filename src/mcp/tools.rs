//! MCP tool definitions

use anyhow::Result;
use serde_json::json;
use std::sync::Arc;
use tokio::sync::RwLock;

use crate::api::models::*;
use crate::api::XplanClient;

/// Xplan MCP tools
pub struct XplanTools {
    client: Arc<RwLock<XplanClient>>,
}

impl XplanTools {
    pub fn new(client: Arc<RwLock<XplanClient>>) -> Self {
        Self { client }
    }

    /// List all available tools
    pub fn list_tools(&self) -> Vec<serde_json::Value> {
        vec![
            json!({
                "name": "search_clients",
                "description": "Search for clients in Xplan by name, email, or other criteria",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "query": {
                            "type": "string",
                            "description": "Search query (name, email, etc.)"
                        },
                        "status": {
                            "type": "string",
                            "description": "Filter by status: active, archived, prospect, deceased",
                            "enum": ["active", "archived", "prospect", "deceased"]
                        },
                        "limit": {
                            "type": "integer",
                            "description": "Maximum number of results",
                            "default": 20
                        }
                    },
                    "required": ["query"]
                }
            }),
            json!({
                "name": "get_client_details",
                "description": "Get full client profile with optional related data",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "client_id": {
                            "type": "string",
                            "description": "The client ID"
                        },
                        "include": {
                            "type": "array",
                            "items": { "type": "string" },
                            "description": "Related data to include: portfolio, insurance, super, risk"
                        }
                    },
                    "required": ["client_id"]
                }
            }),
            json!({
                "name": "get_portfolio_summary",
                "description": "Get portfolio holdings and current valuation for a client",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "client_id": {
                            "type": "string",
                            "description": "The client ID"
                        },
                        "include_transactions": {
                            "type": "boolean",
                            "description": "Include recent transactions",
                            "default": false
                        }
                    },
                    "required": ["client_id"]
                }
            }),
            json!({
                "name": "get_insurance_coverage",
                "description": "Get client's insurance coverage summary",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "client_id": {
                            "type": "string",
                            "description": "The client ID"
                        }
                    },
                    "required": ["client_id"]
                }
            }),
            json!({
                "name": "get_superannuation_balance",
                "description": "Get super fund details and balances for a client",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "client_id": {
                            "type": "string",
                            "description": "The client ID"
                        }
                    },
                    "required": ["client_id"]
                }
            }),
            json!({
                "name": "get_risk_profile",
                "description": "Get client's risk profile and assessment details",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "client_id": {
                            "type": "string",
                            "description": "The client ID"
                        }
                    },
                    "required": ["client_id"]
                }
            }),
            json!({
                "name": "update_risk_profile",
                "description": "Update a client's risk profile",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "client_id": {
                            "type": "string",
                            "description": "The client ID"
                        },
                        "profile": {
                            "type": "string",
                            "description": "Risk profile level",
                            "enum": ["defensive", "conservative", "moderate", "balanced", "growth", "high_growth", "aggressive"]
                        },
                        "notes": {
                            "type": "string",
                            "description": "Assessment notes"
                        }
                    },
                    "required": ["client_id", "profile"]
                }
            }),
            json!({
                "name": "list_documents",
                "description": "List documents for a client",
                "inputSchema": {
                    "type": "object",
                    "properties": {
                        "client_id": {
                            "type": "string",
                            "description": "The client ID"
                        },
                        "type": {
                            "type": "string",
                            "description": "Document type filter: soa, fsg, invoice, etc."
                        }
                    },
                    "required": ["client_id"]
                }
            }),
        ]
    }

    /// Call a tool by name
    pub async fn call_tool(
        &self,
        name: &str,
        args: serde_json::Value,
    ) -> Result<serde_json::Value> {
        let client = self.client.read().await;

        match name {
            "search_clients" => self.search_clients(&client, args).await,
            "get_client_details" => self.get_client_details(&client, args).await,
            "get_portfolio_summary" => self.get_portfolio_summary(&client, args).await,
            "get_insurance_coverage" => self.get_insurance_coverage(&client, args).await,
            "get_superannuation_balance" => self.get_superannuation_balance(&client, args).await,
            "get_risk_profile" => self.get_risk_profile(&client, args).await,
            "update_risk_profile" => {
                drop(client);
                self.update_risk_profile(args).await
            }
            "list_documents" => self.list_documents(&client, args).await,
            _ => Err(anyhow::anyhow!("Unknown tool: {}", name)),
        }
    }

    async fn search_clients(
        &self,
        client: &XplanClient,
        args: serde_json::Value,
    ) -> Result<serde_json::Value> {
        let query = args
            .get("query")
            .and_then(|q| q.as_str())
            .ok_or_else(|| anyhow::anyhow!("Missing query"))?;

        let mut filter = ClientFilter::new().with_query(query);

        if let Some(status) = args.get("status").and_then(|s| s.as_str()) {
            filter.status = match status {
                "active" => Some(EntityStatus::Active),
                "archived" => Some(EntityStatus::Archived),
                "prospect" => Some(EntityStatus::Prospect),
                "deceased" => Some(EntityStatus::Deceased),
                _ => None,
            };
        }

        let limit = args.get("limit").and_then(|l| l.as_u64()).unwrap_or(20) as usize;

        let results = client.clients().search(filter).await?;
        let limited: Vec<_> = results.into_iter().take(limit).collect();

        Ok(json!({
            "content": [{
                "type": "text",
                "text": serde_json::to_string_pretty(&limited)?
            }]
        }))
    }

    async fn get_client_details(
        &self,
        client: &XplanClient,
        args: serde_json::Value,
    ) -> Result<serde_json::Value> {
        let client_id = args
            .get("client_id")
            .and_then(|c| c.as_str())
            .ok_or_else(|| anyhow::anyhow!("Missing client_id"))?;

        let client_data = client.clients().get(client_id).await?;

        let include = args
            .get("include")
            .and_then(|i| i.as_array())
            .map(|a| a.iter().filter_map(|v| v.as_str()).collect::<Vec<_>>())
            .unwrap_or_default();

        let mut result = serde_json::to_value(&client_data)?;

        for inc in include {
            match inc {
                "portfolio" | "portfolios" => {
                    let portfolios = client.portfolios().list_for_client(client_id).await?;
                    result["portfolios"] = serde_json::to_value(&portfolios)?;
                }
                "insurance" => {
                    let insurance = client.insurance().coverage(client_id).await?;
                    result["insurance"] = serde_json::to_value(&insurance)?;
                }
                "super" | "superannuation" => {
                    let super_funds = client.superannuation().list_for_client(client_id).await?;
                    result["superannuation"] = serde_json::to_value(&super_funds)?;
                }
                "risk" => {
                    if let Ok(risk) = client.risk_profiles().get(client_id).await {
                        result["risk_profile"] = serde_json::to_value(&risk)?;
                    }
                }
                _ => {}
            }
        }

        Ok(json!({
            "content": [{
                "type": "text",
                "text": serde_json::to_string_pretty(&result)?
            }]
        }))
    }

    async fn get_portfolio_summary(
        &self,
        client: &XplanClient,
        args: serde_json::Value,
    ) -> Result<serde_json::Value> {
        let client_id = args
            .get("client_id")
            .and_then(|c| c.as_str())
            .ok_or_else(|| anyhow::anyhow!("Missing client_id"))?;

        let portfolios = client.portfolios().list_for_client(client_id).await?;

        let include_transactions = args
            .get("include_transactions")
            .and_then(|i| i.as_bool())
            .unwrap_or(false);

        let mut result = json!({
            "portfolios": portfolios,
            "total_value": portfolios.iter().map(|p| p.total_value.amount).sum::<f64>()
        });

        if include_transactions && !portfolios.is_empty() {
            let mut all_transactions = Vec::new();
            for p in &portfolios {
                let txns = client
                    .portfolios()
                    .transactions(&p.id, None, None, None)
                    .await?;
                all_transactions.extend(txns);
            }
            result["recent_transactions"] = serde_json::to_value(&all_transactions)?;
        }

        Ok(json!({
            "content": [{
                "type": "text",
                "text": serde_json::to_string_pretty(&result)?
            }]
        }))
    }

    async fn get_insurance_coverage(
        &self,
        client: &XplanClient,
        args: serde_json::Value,
    ) -> Result<serde_json::Value> {
        let client_id = args
            .get("client_id")
            .and_then(|c| c.as_str())
            .ok_or_else(|| anyhow::anyhow!("Missing client_id"))?;

        let coverage = client.insurance().coverage(client_id).await?;

        Ok(json!({
            "content": [{
                "type": "text",
                "text": serde_json::to_string_pretty(&coverage)?
            }]
        }))
    }

    async fn get_superannuation_balance(
        &self,
        client: &XplanClient,
        args: serde_json::Value,
    ) -> Result<serde_json::Value> {
        let client_id = args
            .get("client_id")
            .and_then(|c| c.as_str())
            .ok_or_else(|| anyhow::anyhow!("Missing client_id"))?;

        let funds = client.superannuation().list_for_client(client_id).await?;
        let caps = client
            .superannuation()
            .contribution_caps(client_id, None)
            .await?;

        let total_balance: f64 = funds.iter().map(|f| f.balance.amount).sum();

        Ok(json!({
            "content": [{
                "type": "text",
                "text": serde_json::to_string_pretty(&json!({
                    "funds": funds,
                    "total_balance": total_balance,
                    "contribution_caps": caps
                }))?
            }]
        }))
    }

    async fn get_risk_profile(
        &self,
        client: &XplanClient,
        args: serde_json::Value,
    ) -> Result<serde_json::Value> {
        let client_id = args
            .get("client_id")
            .and_then(|c| c.as_str())
            .ok_or_else(|| anyhow::anyhow!("Missing client_id"))?;

        let profile = client.risk_profiles().get(client_id).await?;
        let allocation = profile.profile.typical_allocation();

        Ok(json!({
            "content": [{
                "type": "text",
                "text": serde_json::to_string_pretty(&json!({
                    "profile": profile,
                    "typical_allocation": {
                        "growth_assets": allocation.growth_assets.0,
                        "defensive_assets": allocation.defensive_assets.0
                    }
                }))?
            }]
        }))
    }

    async fn update_risk_profile(&self, args: serde_json::Value) -> Result<serde_json::Value> {
        let client = self.client.read().await;

        let client_id = args
            .get("client_id")
            .and_then(|c| c.as_str())
            .ok_or_else(|| anyhow::anyhow!("Missing client_id"))?;

        let profile_str = args
            .get("profile")
            .and_then(|p| p.as_str())
            .ok_or_else(|| anyhow::anyhow!("Missing profile"))?;

        let profile_level = RiskProfileLevel::from_str_loose(profile_str)
            .ok_or_else(|| anyhow::anyhow!("Invalid risk profile: {}", profile_str))?;

        let notes = args.get("notes").and_then(|n| n.as_str()).map(String::from);

        let request = UpdateRiskProfileRequest {
            profile: profile_level,
            notes,
            assessment_method: Some("MCP Tool".to_string()),
            time_horizon: None,
        };

        let updated = client.risk_profiles().update(client_id, request).await?;

        Ok(json!({
            "content": [{
                "type": "text",
                "text": format!("Risk profile updated to: {}", updated.profile)
            }]
        }))
    }

    async fn list_documents(
        &self,
        client: &XplanClient,
        args: serde_json::Value,
    ) -> Result<serde_json::Value> {
        let client_id = args
            .get("client_id")
            .and_then(|c| c.as_str())
            .ok_or_else(|| anyhow::anyhow!("Missing client_id"))?;

        let mut filter = DocumentFilter::for_client(client_id);

        if let Some(doc_type) = args.get("type").and_then(|t| t.as_str()) {
            filter.document_type = DocumentType::from_str_loose(doc_type);
        }

        let documents = client.documents().list(filter, None).await?;

        Ok(json!({
            "content": [{
                "type": "text",
                "text": serde_json::to_string_pretty(&documents)?
            }]
        }))
    }
}
