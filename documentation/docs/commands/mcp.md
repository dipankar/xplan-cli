# mcp

Run xplan-cli as an MCP (Model Context Protocol) server.

## Overview

The `mcp` command starts xplan-cli as an MCP server, enabling AI agents like Claude to interact with Xplan data and functionality.

## What is MCP?

The [Model Context Protocol](https://modelcontextprotocol.io/) (MCP) is an open standard that allows AI assistants to connect with external data sources and tools. xplan-cli implements MCP to expose Xplan functionality to AI agents.

## Subcommands

### serve

Start the MCP server.

```bash
xplan mcp serve [OPTIONS]
```

**Options:**

| Option | Description | Default |
|--------|-------------|---------|
| `--transport <TYPE>` | Transport type: stdio, http | stdio |
| `--port <PORT>` | HTTP server port | 3000 |
| `--host <HOST>` | HTTP server host | 127.0.0.1 |

**Examples:**

```bash
# Start with stdio transport (for Claude Desktop)
xplan mcp serve

# Explicitly specify stdio
xplan mcp serve --transport stdio

# Start HTTP server
xplan mcp serve --transport http --port 8080

# HTTP on all interfaces (use with caution)
xplan mcp serve --transport http --host 0.0.0.0 --port 3000
```

### tools

List available MCP tools.

```bash
xplan mcp tools
```

### resources

List available MCP resources.

```bash
xplan mcp resources
```

## MCP Tools

Tools are actions that AI agents can execute:

| Tool | Description |
|------|-------------|
| `search_clients` | Search for clients by name, email, or criteria |
| `get_client_details` | Get full client profile with optional related data |
| `get_portfolio_summary` | Get portfolio holdings and current valuation |
| `get_insurance_coverage` | Get client insurance coverage summary |
| `get_superannuation_balance` | Get super fund details and balances |
| `get_risk_profile` | Get client risk profile assessment |
| `update_risk_profile` | Update client risk profile |
| `generate_report` | Generate PDF/CSV/JSON reports |
| `list_documents` | List documents for a client |

### Tool Details

#### search_clients

```json
{
  "name": "search_clients",
  "description": "Search for clients by name, email, or other criteria",
  "parameters": {
    "query": "string (required) - Search query",
    "status": "string (optional) - Filter: active, archived, prospect",
    "limit": "integer (optional) - Maximum results, default 20"
  }
}
```

#### get_client_details

```json
{
  "name": "get_client_details",
  "description": "Get full client profile with optional related data",
  "parameters": {
    "client_id": "string (required) - The client ID",
    "include": "array (optional) - Related data: portfolio, insurance, super, risk"
  }
}
```

#### get_portfolio_summary

```json
{
  "name": "get_portfolio_summary",
  "description": "Get portfolio holdings and current valuation",
  "parameters": {
    "client_id": "string (required) - The client ID",
    "include_transactions": "boolean (optional) - Include recent transactions"
  }
}
```

#### update_risk_profile

```json
{
  "name": "update_risk_profile",
  "description": "Update client risk profile",
  "parameters": {
    "client_id": "string (required) - The client ID",
    "profile": "string (required) - Risk level: defensive, conservative, moderate, balanced, growth, high_growth, aggressive",
    "notes": "string (optional) - Assessment notes"
  }
}
```

#### generate_report

```json
{
  "name": "generate_report",
  "description": "Generate a client report",
  "parameters": {
    "client_id": "string (required) - The client ID",
    "report_type": "string (required) - Type: client_summary, portfolio_valuation, fee_disclosure, soa",
    "format": "string (optional) - Output format: pdf, csv, json (default: pdf)"
  }
}
```

## MCP Resources

Resources are data endpoints that AI agents can read:

| URI Pattern | Description |
|-------------|-------------|
| `xplan://clients` | List of all clients |
| `xplan://client/{id}` | Client profile |
| `xplan://client/{id}/portfolio` | Client portfolio summary |
| `xplan://client/{id}/insurance` | Client insurance coverage |
| `xplan://client/{id}/super` | Client superannuation |
| `xplan://client/{id}/risk` | Client risk profile |
| `xplan://client/{id}/documents` | Client documents |

All resources return JSON data.

## Claude Desktop Integration

### Configuration

Add xplan-cli to your Claude Desktop configuration:

**macOS**: `~/Library/Application Support/Claude/claude_desktop_config.json`

**Windows**: `%APPDATA%\Claude\claude_desktop_config.json`

**Linux**: `~/.config/Claude/claude_desktop_config.json`

```json
{
  "mcpServers": {
    "xplan": {
      "command": "xplan",
      "args": ["mcp", "serve", "--transport", "stdio"],
      "env": {
        "XPLAN_API_BASE_URL": "https://api.iressopen.com.au"
      }
    }
  }
}
```

### With Mock Mode

For testing without API access:

```json
{
  "mcpServers": {
    "xplan": {
      "command": "xplan",
      "args": ["mcp", "serve", "--transport", "stdio"],
      "env": {
        "XPLAN_MOCK": "true"
      }
    }
  }
}
```

### Full Path (if not in PATH)

```json
{
  "mcpServers": {
    "xplan": {
      "command": "/usr/local/bin/xplan",
      "args": ["mcp", "serve", "--transport", "stdio"]
    }
  }
}
```

## Usage with Claude

Once configured, you can ask Claude questions like:

- "Search for clients named Smith"
- "Show me John Smith's portfolio"
- "What is the insurance coverage for client CLI001?"
- "What's the risk profile for client CLI002?"
- "Update the risk profile for CLI001 to balanced"
- "Generate a client summary report for CLI001"
- "List all documents for client CLI001"

## HTTP Transport

For non-Claude integrations, use HTTP transport:

```bash
xplan mcp serve --transport http --port 3000
```

### Endpoints

| Method | Endpoint | Description |
|--------|----------|-------------|
| GET | `/` | Server info |
| POST | `/tools/{name}` | Execute a tool |
| GET | `/resources/{uri}` | Get a resource |
| GET | `/tools` | List available tools |
| GET | `/resources` | List available resources |

### Example Requests

```bash
# List tools
curl http://localhost:3000/tools

# Search clients
curl -X POST http://localhost:3000/tools/search_clients \
  -H "Content-Type: application/json" \
  -d '{"query": "Smith", "limit": 10}'

# Get client resource
curl http://localhost:3000/resources/xplan://client/CLI001
```

## Security Considerations

!!! warning "Authentication Required"
    Ensure you have authenticated (`xplan auth login`) before starting the MCP server. The server uses your stored credentials.

!!! warning "HTTP Transport"
    When using HTTP transport:
    - Default binding is `127.0.0.1` (localhost only)
    - Do not expose to public networks without additional security
    - Consider using reverse proxy with authentication for production

## Troubleshooting

### Server won't start

Check authentication status:
```bash
xplan auth status
```

### Tools not working

Verify tools are available:
```bash
xplan mcp tools
```

### Connection issues (HTTP)

Check if port is in use:
```bash
lsof -i :3000
```

### Debugging

Enable verbose logging:
```bash
xplan --verbose mcp serve
```
