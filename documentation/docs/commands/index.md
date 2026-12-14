# Commands Reference

xplan-cli provides 10 command groups.

## Global Options

These options are available for all commands:

| Option | Description |
|--------|-------------|
| `-v, --verbose` | Debug logging on stderr |
| `-f, --format <FORMAT>` | Output format: table, json, json-compact, csv, minimal (default: `output.default_format`, else table) |
| `--mock` | Use mock data instead of real API (also `XPLAN_MOCK=true` or `mock.enabled`) |
| `-h, --help` | Print help information |
| `-V, --version` | Print version |

## Command Groups

### Core Commands

| Command | Description | Page |
|---------|-------------|------|
| `auth` | Authentication management | [auth](auth.md) |
| `config` | Configuration management | [config](config.md) |

### Client Management

| Command | Description | Page |
|---------|-------------|------|
| `client` | Client CRUD operations | [client](client.md) |
| `risk` | Risk profile management | [risk](risk.md) |
| `document` | Document management | [document](document.md) |

### Financial Data

| Command | Description | Page |
|---------|-------------|------|
| `portfolio` | Portfolio management | [portfolio](portfolio.md) |
| `insurance` | Insurance policies | [insurance](insurance.md) |
| `super` | Superannuation funds | [super](super.md) |

### Reports & Integration

| Command | Description | Page |
|---------|-------------|------|
| `report` | Report generation | [report](report.md) |
| `mcp` | MCP server for AI agents | [mcp](mcp.md) |

## Output Formats

All list and get commands support multiple output formats:

```bash
# Pretty table (default)
xplan client list

# JSON with indentation
xplan client list --format json

# Compact JSON (no whitespace)
xplan client list --format json-compact

# CSV for spreadsheets
xplan client list --format csv

# IDs only for scripting
xplan client list --format minimal
```

## Getting Help

```bash
# General help
xplan --help

# Command help
xplan client --help

# Subcommand help
xplan client list --help
```
