//! MCP server implementation

use anyhow::Result;
use std::sync::Arc;
use tokio::sync::RwLock;

use crate::api::XplanClient;

use super::resources::XplanResources;
use super::tools::XplanTools;

/// MCP Server for Xplan
pub struct McpServer {
    tools: XplanTools,
    resources: XplanResources,
}

impl McpServer {
    pub fn new(client: XplanClient) -> Self {
        let client = Arc::new(RwLock::new(client));
        Self {
            tools: XplanTools::new(client.clone()),
            resources: XplanResources::new(client),
        }
    }

    /// Tool definitions as advertised by `tools/list`
    pub fn tool_definitions(&self) -> Vec<serde_json::Value> {
        self.tools.list_tools()
    }

    /// Serve MCP over stdio
    pub async fn serve_stdio(&self) -> Result<()> {
        // MCP stdio server implementation
        // This would use the rmcp crate to handle MCP protocol over stdin/stdout

        use tokio::io::{AsyncBufReadExt, AsyncWriteExt, BufReader};

        let stdin = tokio::io::stdin();
        let mut stdout = tokio::io::stdout();
        let mut reader = BufReader::new(stdin);
        let mut line = String::new();

        loop {
            line.clear();
            let n = reader.read_line(&mut line).await?;

            if n == 0 {
                break; // EOF
            }

            let line = line.trim();
            if line.is_empty() {
                continue;
            }

            match serde_json::from_str::<serde_json::Value>(line) {
                Ok(request) => {
                    // JSON-RPC notifications (no "id") never get a response.
                    if let Some(response) = self.handle_message(request).await {
                        stdout
                            .write_all(serde_json::to_string(&response)?.as_bytes())
                            .await?;
                        stdout.write_all(b"\n").await?;
                        stdout.flush().await?;
                    }
                }
                Err(e) => {
                    let error_response = serde_json::json!({
                        "jsonrpc": "2.0",
                        "id": null,
                        "error": {
                            "code": -32700,
                            "message": format!("Parse error: {}", e)
                        }
                    });
                    stdout
                        .write_all(serde_json::to_string(&error_response)?.as_bytes())
                        .await?;
                    stdout.write_all(b"\n").await?;
                    stdout.flush().await?;
                }
            }
        }

        Ok(())
    }

    /// Serve MCP over HTTP/SSE
    pub async fn serve_http(&self, host: &str, port: u16) -> Result<()> {
        // HTTP/SSE server would be implemented here
        // For now, just print a message
        let _ = (host, port);
        anyhow::bail!(
            "The HTTP transport is not implemented yet; use: xplan mcp serve --transport stdio"
        )
    }

    /// Handle one incoming JSON-RPC message. Returns `None` for notifications.
    pub async fn handle_message(&self, request: serde_json::Value) -> Option<serde_json::Value> {
        if request.get("id").is_none() {
            // Notifications such as `notifications/initialized` need no reply.
            return None;
        }
        Some(self.handle_request(request).await)
    }

    /// Handle a single MCP request
    async fn handle_request(&self, request: serde_json::Value) -> serde_json::Value {
        let id = request.get("id").cloned();
        let method = request.get("method").and_then(|m| m.as_str()).unwrap_or("");
        let params = request
            .get("params")
            .cloned()
            .unwrap_or(serde_json::json!({}));

        let result = match method {
            "ping" => Ok(serde_json::json!({})),
            "initialize" => self.handle_initialize(params).await,
            "tools/list" => self.handle_tools_list().await,
            "tools/call" => self.handle_tools_call(params).await,
            "resources/list" => self.handle_resources_list().await,
            "resources/read" => self.handle_resources_read(params).await,
            "prompts/list" => self.handle_prompts_list().await,
            _ => {
                return serde_json::json!({
                    "jsonrpc": "2.0",
                    "id": id,
                    "error": { "code": -32601, "message": format!("Method not found: {}", method) }
                });
            }
        };

        match result {
            Ok(result) => {
                let mut response = serde_json::json!({
                    "jsonrpc": "2.0",
                    "result": result
                });
                if let Some(id) = id {
                    response["id"] = id;
                }
                response
            }
            Err(e) => {
                let mut response = serde_json::json!({
                    "jsonrpc": "2.0",
                    "error": {
                        "code": -32000,
                        "message": e.to_string()
                    }
                });
                if let Some(id) = id {
                    response["id"] = id;
                }
                response
            }
        }
    }

    async fn handle_initialize(&self, _params: serde_json::Value) -> Result<serde_json::Value> {
        Ok(serde_json::json!({
            "protocolVersion": "2024-11-05",
            "serverInfo": {
                "name": "xplan-cli",
                "version": env!("CARGO_PKG_VERSION")
            },
            "capabilities": {
                "tools": {},
                "resources": {},
                "prompts": {}
            }
        }))
    }

    async fn handle_tools_list(&self) -> Result<serde_json::Value> {
        Ok(serde_json::json!({
            "tools": self.tools.list_tools()
        }))
    }

    async fn handle_tools_call(&self, params: serde_json::Value) -> Result<serde_json::Value> {
        let name = params
            .get("name")
            .and_then(|n| n.as_str())
            .ok_or_else(|| anyhow::anyhow!("Missing tool name"))?;

        let arguments = params
            .get("arguments")
            .cloned()
            .unwrap_or(serde_json::json!({}));

        // Tool failures are reported in the result (isError) so the model can see them.
        match self.tools.call_tool(name, arguments).await {
            Ok(result) => Ok(result),
            Err(e) => Ok(serde_json::json!({
                "content": [{ "type": "text", "text": format!("{:#}", e) }],
                "isError": true
            })),
        }
    }

    async fn handle_resources_list(&self) -> Result<serde_json::Value> {
        Ok(serde_json::json!({
            "resources": self.resources.list_resources()
        }))
    }

    async fn handle_resources_read(&self, params: serde_json::Value) -> Result<serde_json::Value> {
        let uri = params
            .get("uri")
            .and_then(|u| u.as_str())
            .ok_or_else(|| anyhow::anyhow!("Missing resource URI"))?;

        self.resources.read_resource(uri).await
    }

    async fn handle_prompts_list(&self) -> Result<serde_json::Value> {
        Ok(serde_json::json!({
            "prompts": [
                {
                    "name": "client_review",
                    "description": "Prepare a client review summary",
                    "arguments": [
                        {
                            "name": "client_id",
                            "description": "The client ID to review",
                            "required": true
                        }
                    ]
                },
                {
                    "name": "portfolio_analysis",
                    "description": "Analyze a client's portfolio",
                    "arguments": [
                        {
                            "name": "client_id",
                            "description": "The client ID",
                            "required": true
                        }
                    ]
                },
                {
                    "name": "insurance_needs",
                    "description": "Assess a client's insurance needs",
                    "arguments": [
                        {
                            "name": "client_id",
                            "description": "The client ID",
                            "required": true
                        }
                    ]
                }
            ]
        }))
    }
}
