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
| `--transport <TYPE>` | Transport type: `stdio` (`http` is accepted but not implemented yet) | stdio |
| `--port <PORT>` | Reserved for the future HTTP transport | 3000 |
| `--host <HOST>` | Reserved for the future HTTP transport | 127.0.0.1 |

**Examples:**

```bash
# Start with stdio transport (for Claude Desktop)
xplan mcp serve

# Explicitly specify stdio
xplan mcp serve --transport stdio
```

!!! note "HTTP transport not implemented"
    `--transport http` currently prints a notice and waits for Ctrl-C without serving requests. Use stdio.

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
      "args": ["mcp", "serve", "--transport", "stdio"]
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
      "args": ["--mock", "mcp", "serve", "--transport", "stdio"]
    }
  }
}
```

### Full Path (if not in PATH)

```json
{
  "mcpServers": {
    "xplan": {
      "command": "/home/you/.cargo/bin/xplan",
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
- "List all documents for client CLI001"

## Security Considerations

!!! warning "Authentication Required"
    Ensure you have authenticated (`xplan auth login`) before starting the MCP server. The server uses your stored credentials.

!!! note "Startup message on stdout"
    `xplan mcp serve` currently prints `Starting MCP server on stdio...` to stdout before the first JSON-RPC message. Some MCP clients may log this as a parse error.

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

### Debugging

Enable debug logging (log lines are written to stdout and will interleave with protocol messages, so use this only when testing by hand):
```bash
RUST_LOG=debug xplan mcp serve
```
