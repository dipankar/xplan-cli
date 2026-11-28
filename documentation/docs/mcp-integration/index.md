# MCP Integration

xplan-cli implements the [Model Context Protocol](https://modelcontextprotocol.io/) (MCP), enabling AI assistants like Claude to interact with Xplan data.

## What is MCP?

The Model Context Protocol is an open standard that allows AI assistants to:

- **Execute tools** - Perform actions like searching clients or generating reports
- **Read resources** - Access data via structured URIs
- **Use prompts** - Leverage pre-built prompts for common workflows

## Quick Start

### Start the MCP Server

```bash
# stdio transport (for Claude Desktop)
xplan mcp serve

# HTTP transport (for other integrations)
xplan mcp serve --transport http --port 3000
```

### Configure Claude Desktop

Add to your Claude Desktop configuration:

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

### Use with Claude

Once configured, ask Claude:

- "Search for clients named Smith"
- "Show me the portfolio for client CLI001"
- "What's the insurance coverage for CLI002?"
- "Generate a client summary report for CLI001"

## Capabilities

### Tools

Actions that AI agents can execute:

| Tool | Description |
|------|-------------|
| `search_clients` | Search for clients |
| `get_client_details` | Get client profile |
| `get_portfolio_summary` | Get portfolio data |
| `get_insurance_coverage` | Get insurance info |
| `get_superannuation_balance` | Get super balances |
| `get_risk_profile` | Get risk profile |
| `update_risk_profile` | Update risk profile |
| `generate_report` | Generate reports |
| `list_documents` | List documents |

[View all tools →](tools.md)

### Resources

Data endpoints accessible via URI:

| URI | Description |
|-----|-------------|
| `xplan://clients` | All clients |
| `xplan://client/{id}` | Client profile |
| `xplan://client/{id}/portfolio` | Portfolio |
| `xplan://client/{id}/insurance` | Insurance |
| `xplan://client/{id}/super` | Superannuation |
| `xplan://client/{id}/risk` | Risk profile |
| `xplan://client/{id}/documents` | Documents |

[View all resources →](resources.md)

## Transport Options

### stdio (Recommended)

Standard input/output transport for local integration:

```bash
xplan mcp serve --transport stdio
```

Best for: Claude Desktop, local AI applications

### HTTP

HTTP-based transport for remote/network access:

```bash
xplan mcp serve --transport http --port 3000
```

Best for: Web applications, distributed systems

## Documentation

- [Tools Reference](tools.md) - Complete tool documentation
- [Resources Reference](resources.md) - Available data resources
- [Claude Desktop Setup](claude-desktop.md) - Detailed integration guide

## Security

!!! warning "Authentication Required"
    The MCP server uses your stored credentials. Ensure you've authenticated with `xplan auth login` before starting the server.

!!! warning "HTTP Transport"
    HTTP transport binds to localhost by default. Use caution when exposing to network access.
