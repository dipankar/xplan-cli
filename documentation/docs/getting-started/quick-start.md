# Quick Start

Get up and running with xplan-cli in 5 minutes.

## 1. Initialize Configuration

Create the default configuration file:

```bash
xplan config init
```

This creates `config.toml` with default settings (`~/.config/xplan-cli/config.toml` on Linux; run `xplan config path` to see the location).

## 2. Configure Authentication

API key authentication is the only method that works today:

```bash
xplan auth login --api-key <YOUR_APP_ID> --api-secret <YOUR_SECRET>
```

No credentials? Skip this step and add `--mock` to any command to use built-in sample data (client IDs `C001`-`C003`).

## 3. Verify Connection

Check that authentication is working:

```bash
xplan auth status
```

Expected output:
```
Authentication Status
=====================
Method: API Key
App ID: YOUR_APP...
Status: Configured
```

## 4. Run Your First Commands

### List Clients

```bash
xplan client list --limit 5
```

### Search for a Client

```bash
xplan client search "Smith"
```

### Get Client Details

```bash
xplan client get CLI001
```

### Include Related Data

```bash
xplan client get CLI001 --include portfolio,insurance
```

## 5. Try Different Output Formats

```bash
# Default table format
xplan client list

# JSON output
xplan client list --format json

# CSV for spreadsheets
xplan client list --format csv

# Compact JSON for piping
xplan client list --format json-compact | jq '.[] | .id'
```

## 6. Generate a Report

```bash
# Generate client summary PDF
xplan report client-summary CLI001 --output ./reports/

# Generate portfolio valuation
xplan report portfolio-valuation CLI001 --date 2024-01-31
```

## Next Steps

- [First Steps](first-steps.md) - Explore more functionality
- [Commands Reference](../commands/index.md) - Full command documentation
- [Configuration](../configuration/index.md) - Customize settings
- [MCP Integration](../mcp-integration/index.md) - Use with AI agents
