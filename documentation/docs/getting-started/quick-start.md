# Quick Start

Get up and running with xplan-cli in 5 minutes.

## 1. Initialize Configuration

Create the default configuration file:

```bash
xplan config init
```

This creates `~/.config/xplan-cli/config.toml` with default settings.

## 2. Configure Authentication

Choose your authentication method:

=== "API Key (Recommended)"

    ```bash
    xplan auth login --api-key <YOUR_APP_ID> --api-secret <YOUR_SECRET>
    ```

=== "Basic Auth + 2FA"

    ```bash
    xplan auth login --username <USER> --totp-secret <TOTP_SECRET>
    ```

=== "Basic Auth (No 2FA)"

    ```bash
    xplan auth login --username <USER>
    # You'll be prompted for password
    ```

## 3. Verify Connection

Check that authentication is working:

```bash
xplan auth status
```

Expected output:
```
Authentication Status
---------------------
Method: API Key
App ID: YOUR_A****
Status: Authenticated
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
