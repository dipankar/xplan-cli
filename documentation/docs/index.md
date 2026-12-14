# xplan-cli

Agent-focused CLI for IRESS Xplan financial planning software with MCP (Model Context Protocol) support.

!!! note "Unofficial"
    Unofficial. Not affiliated with or endorsed by IRESS. "IRESS" and "Xplan" are trademarks of their respective owner.

!!! warning "Early development"
    Mock mode works without credentials. API-key authentication is implemented. OAuth login and the HTTP MCP transport are not implemented yet, and basic-auth/2FA settings are stored but not yet used to obtain a session.

## Overview

xplan-cli provides a command-line interface to interact with the IRESS Xplan API. It's designed for both direct command-line usage and as a backend for AI agents via the Model Context Protocol.

## Key Features

- **10 Command Groups** - auth, client, portfolio, insurance, super, risk, document, report, mcp, config
- **MCP Integration** - Model Context Protocol server (stdio) with 8 tools, 7 resources and 3 prompts
- **Authentication** - API Key (implemented); Basic Auth + 2FA and OAuth are planned
- **5 Output Formats** - table, json, json-compact, csv, minimal
- **Report Generation** (PDF, CSV, JSON) - Client summaries and portfolio valuations, plus draft fee-disclosure and SOA templates with placeholder content
- **Secure Credential Storage** - OS-native keyring integration

## Quick Links

<div class="grid cards" markdown>

-   :material-download:{ .lg .middle } **Installation**

    ---

    Install xplan-cli from GitHub with Cargo or build from source

    [:octicons-arrow-right-24: Getting Started](getting-started/installation.md)

-   :material-rocket-launch:{ .lg .middle } **Quick Start**

    ---

    Get up and running in 5 minutes

    [:octicons-arrow-right-24: Quick Start](getting-started/quick-start.md)

-   :material-console:{ .lg .middle } **Commands**

    ---

    Full command reference documentation

    [:octicons-arrow-right-24: Commands](commands/index.md)

-   :material-robot:{ .lg .middle } **MCP Integration**

    ---

    Use with Claude and other AI agents

    [:octicons-arrow-right-24: MCP Integration](mcp-integration/index.md)

</div>

## Command Groups

| Command | Description |
|---------|-------------|
| [`auth`](commands/auth.md) | Authentication management |
| [`client`](commands/client.md) | Client management |
| [`portfolio`](commands/portfolio.md) | Portfolio management |
| [`insurance`](commands/insurance.md) | Insurance policies |
| [`super`](commands/super.md) | Superannuation funds |
| [`risk`](commands/risk.md) | Risk profiles |
| [`document`](commands/document.md) | Document management |
| [`report`](commands/report.md) | Report generation |
| [`mcp`](commands/mcp.md) | MCP server |
| [`config`](commands/config.md) | Configuration |

## Requirements

- **A recent stable Rust toolchain** (for building and installing)
- **IRESS Xplan API access** with valid credentials
- **OS keyring support** for secure credential storage

## Getting Help

```bash
# General help
xplan --help

# Command-specific help
xplan client --help
xplan client list --help
```
