# xplan-cli

[![Crates.io](https://img.shields.io/crates/v/xplan-cli.svg)](https://crates.io/crates/xplan-cli)
[![docs.rs](https://docs.rs/xplan-cli/badge.svg)](https://docs.rs/xplan-cli)
[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)
[![CI](https://github.com/dipankar/xplan-cli/actions/workflows/ci.yml/badge.svg)](https://github.com/dipankar/xplan-cli/actions/workflows/ci.yml)
[![Rust Version](https://img.shields.io/badge/rust-1.70%2B-blue.svg)](https://www.rust-lang.org)
[![Downloads](https://img.shields.io/crates/d/xplan-cli.svg)](https://crates.io/crates/xplan-cli)

Agent-focused CLI for IRESS Xplan financial planning software with MCP (Model Context Protocol) support for AI agent integration.

## Features

- **10 Command Groups**: auth, client, portfolio, insurance, super, risk, document, report, mcp, config
- **MCP Integration**: Model Context Protocol server for AI agent integration (Claude, etc.)
- **Multiple Auth Methods**: API Key, Basic Auth + 2FA (TOTP), OAuth
- **5 Output Formats**: table, json, json-compact, csv, minimal
- **PDF Report Generation**: Client summaries, portfolio valuations, fee disclosures, SOAs
- **Secure Credential Storage**: OS-native keyring integration (Keychain, GNOME Keyring, Windows Credential Manager)

## Installation

### From Crates.io

```bash
cargo install xplan-cli
```

### From Source

```bash
git clone https://github.com/dipankar/xplan-cli
cd xplan-cli
cargo build --release
# Binary available at target/release/xplan
```

### Platform Requirements

| Platform | Keyring Backend |
|----------|-----------------|
| Linux | libsecret (GNOME Keyring, KDE Wallet) |
| macOS | Keychain |
| Windows | Windows Credential Manager |

## Quick Start

```bash
# Initialize configuration
xplan config init

# Configure authentication (API Key method)
xplan auth login --api-key <YOUR_APP_ID> --api-secret <YOUR_SECRET>

# Or use Basic Auth with 2FA
xplan auth login --username <USER> --totp-secret <TOTP_SECRET>

# Verify authentication
xplan auth status

# List clients
xplan client list --limit 10

# Search for a client
xplan client search "John Smith"

# Get client details with portfolio and insurance
xplan client get CLI001 --include portfolio,insurance
```

## Commands Overview

| Command | Description |
|---------|-------------|
| `xplan auth` | Authentication management (login, logout, status) |
| `xplan client` | Client management (list, get, search, create, update) |
| `xplan portfolio` | Portfolio management (list, holdings, transactions, performance) |
| `xplan insurance` | Insurance policies (list, get, coverage summary) |
| `xplan super` | Superannuation (funds, contributions, caps, options) |
| `xplan risk` | Risk profiles (get, update, list options) |
| `xplan document` | Documents (list, upload, download, delete) |
| `xplan report` | Report generation (client-summary, portfolio-valuation, fee-disclosure, soa) |
| `xplan mcp` | MCP server for AI agents (serve, tools, resources) |
| `xplan config` | Configuration management (show, get, set, init) |

### Global Options

```bash
-v, --verbose          Enable verbose output
-f, --format <FMT>     Output format: table, json, json-compact, csv, minimal
    --mock             Use mock data instead of real API
-h, --help             Print help
-V, --version          Print version
```

## Output Formats

```bash
# Pretty table (default)
xplan client list

# JSON output
xplan client list --format json

# Compact JSON (for piping)
xplan client list --format json-compact

# CSV
xplan client list --format csv

# Minimal (IDs only, for scripting)
xplan client list --format minimal
```

### Scripting Example

```bash
# Get first matching client ID and fetch details
CLIENT_ID=$(xplan client search "John Smith" --format minimal | head -1)
xplan client get "$CLIENT_ID" --format json
```

## Configuration

Configuration file location: `~/.config/xplan-cli/config.toml`

```toml
[api]
base_url = "https://api.iressopen.com.au"
uat_url = "https://api.uat.iressopen.com.au"
timeout_seconds = 30
use_uat = false

[output]
default_format = "table"
color = true
pretty = true

[mock]
enabled = false
```

### Environment Variables

All settings can be overridden with `XPLAN_` prefix:

```bash
XPLAN_MOCK=true xplan client list
XPLAN_API_USE_UAT=true xplan client list
XPLAN_OUTPUT_DEFAULT_FORMAT=json xplan client list
```

| Variable | Description |
|----------|-------------|
| `XPLAN_MOCK` | Enable mock mode |
| `XPLAN_API_BASE_URL` | API base URL |
| `XPLAN_API_USE_UAT` | Use UAT environment |
| `XPLAN_API_TIMEOUT_SECONDS` | Request timeout |
| `XPLAN_OUTPUT_DEFAULT_FORMAT` | Default output format |
| `XPLAN_OUTPUT_COLOR` | Enable colored output |

## MCP Integration

xplan-cli implements the [Model Context Protocol](https://modelcontextprotocol.io/) for AI agent integration.

### Starting the MCP Server

```bash
# stdio transport (for Claude Desktop, etc.)
xplan mcp serve --transport stdio

# HTTP transport
xplan mcp serve --transport http --port 3000

# List available tools
xplan mcp tools

# List available resources
xplan mcp resources
```

### Claude Desktop Configuration

Add to your Claude Desktop config (`~/Library/Application Support/Claude/claude_desktop_config.json` on macOS):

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

### Available MCP Tools

| Tool | Description |
|------|-------------|
| `search_clients` | Search for clients by name or criteria |
| `get_client_details` | Get full client profile with related data |
| `get_portfolio_summary` | Get portfolio holdings and valuation |
| `get_insurance_coverage` | Get insurance coverage summary |
| `get_superannuation_balance` | Get super fund balances |
| `get_risk_profile` | Get client risk profile |
| `update_risk_profile` | Update client risk profile |
| `generate_report` | Generate PDF/CSV/JSON reports |
| `list_documents` | List client documents |

### Available MCP Resources

| URI | Description |
|-----|-------------|
| `xplan://clients` | List of all clients |
| `xplan://client/{id}` | Client profile |
| `xplan://client/{id}/portfolio` | Client portfolio |
| `xplan://client/{id}/insurance` | Client insurance |
| `xplan://client/{id}/super` | Client superannuation |
| `xplan://client/{id}/risk` | Client risk profile |
| `xplan://client/{id}/documents` | Client documents |

## Mock Mode

For development and testing without API access:

```bash
# Via command line flag
xplan --mock client list

# Via environment variable
XPLAN_MOCK=true xplan client list

# Via configuration
xplan config set mock.enabled true
```

## Development

### Building

```bash
cargo build
cargo build --release
```

### Running Tests

```bash
cargo test
cargo test --release
```

### Generating Shell Completions

```bash
xplan completions bash > /etc/bash_completion.d/xplan
xplan completions zsh > ~/.zfunc/_xplan
xplan completions fish > ~/.config/fish/completions/xplan.fish
```

## Contributing

Contributions are welcome! Please see [CONTRIBUTING.md](CONTRIBUTING.md) for guidelines.

1. Fork the repository
2. Create a feature branch (`git checkout -b feature/amazing-feature`)
3. Commit your changes (`git commit -m 'Add amazing feature'`)
4. Push to the branch (`git push origin feature/amazing-feature`)
5. Open a Pull Request

## License

This project is licensed under the MIT License - see the [LICENSE](LICENSE) file for details.

## Documentation

Full documentation: [https://dipankar.github.io/xplan-cli/](https://dipankar.github.io/xplan-cli/)
