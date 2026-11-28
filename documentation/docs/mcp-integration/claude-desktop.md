# Claude Desktop Integration

Step-by-step guide to using xplan-cli with Claude Desktop.

## Prerequisites

1. **xplan-cli installed** and accessible in your PATH:
   ```bash
   xplan --version
   ```

2. **Authentication configured**:
   ```bash
   xplan auth login --api-key <APP_ID> --api-secret <SECRET>
   xplan auth status
   ```

3. **Claude Desktop installed** - Download from [claude.ai](https://claude.ai/download)

## Configuration

### Step 1: Locate Configuration File

**macOS:**
```
~/Library/Application Support/Claude/claude_desktop_config.json
```

**Windows:**
```
%APPDATA%\Claude\claude_desktop_config.json
```

**Linux:**
```
~/.config/Claude/claude_desktop_config.json
```

### Step 2: Edit Configuration

Create or edit the configuration file:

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

### Step 3: Restart Claude Desktop

Close and reopen Claude Desktop for changes to take effect.

## Configuration Options

### Basic Configuration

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

### With Environment Variables

```json
{
  "mcpServers": {
    "xplan": {
      "command": "xplan",
      "args": ["mcp", "serve", "--transport", "stdio"],
      "env": {
        "XPLAN_API_BASE_URL": "https://api.iressopen.com.au",
        "XPLAN_OUTPUT_DEFAULT_FORMAT": "json"
      }
    }
  }
}
```

### With Full Path

If xplan is not in your PATH:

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

**macOS (Homebrew):**
```json
{
  "mcpServers": {
    "xplan": {
      "command": "/opt/homebrew/bin/xplan",
      "args": ["mcp", "serve", "--transport", "stdio"]
    }
  }
}
```

**Windows:**
```json
{
  "mcpServers": {
    "xplan": {
      "command": "C:\\Users\\YourName\\.cargo\\bin\\xplan.exe",
      "args": ["mcp", "serve", "--transport", "stdio"]
    }
  }
}
```

### Mock Mode (Testing)

For testing without real API access:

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

### UAT Environment

```json
{
  "mcpServers": {
    "xplan": {
      "command": "xplan",
      "args": ["mcp", "serve", "--transport", "stdio"],
      "env": {
        "XPLAN_API_USE_UAT": "true"
      }
    }
  }
}
```

## Usage Examples

Once configured, you can ask Claude questions about Xplan data:

### Client Queries

> "Search for clients named Smith"

> "Show me the details for client CLI001"

> "Find all active prospects"

### Portfolio Queries

> "What's in John Smith's portfolio?"

> "Show me the holdings for client CLI001"

> "What's the total portfolio value for CLI002?"

### Insurance Queries

> "What insurance does client CLI001 have?"

> "Show me the life insurance coverage for John Smith"

> "What are the annual premiums for CLI002?"

### Superannuation Queries

> "What's the super balance for client CLI001?"

> "How much concessional contribution cap does CLI002 have left?"

> "Show me the investment options for CLI001's super"

### Risk Profile Queries

> "What's the risk profile for client CLI001?"

> "Update CLI002's risk profile to balanced"

> "Show me all available risk profile options"

### Document Queries

> "List all documents for client CLI001"

> "Show me the SOAs for CLI002"

### Report Generation

> "Generate a client summary report for CLI001"

> "Create a portfolio valuation for CLI002"

## Troubleshooting

### "MCP server not found"

1. Verify xplan is installed:
   ```bash
   which xplan
   xplan --version
   ```

2. Check the path in your config matches:
   ```json
   {
     "mcpServers": {
       "xplan": {
         "command": "/full/path/to/xplan",
         ...
       }
     }
   }
   ```

### "Authentication required"

Ensure you've authenticated before using Claude:

```bash
xplan auth login --api-key <APP_ID> --api-secret <SECRET>
xplan auth status
```

### "Connection refused"

1. Check for syntax errors in the config file
2. Ensure the file is valid JSON
3. Restart Claude Desktop

### Debugging

Enable verbose logging by adding to your shell profile:

```bash
export RUST_LOG=debug
```

Then check Claude Desktop logs.

### View Server Logs

**macOS:**
```
~/Library/Logs/Claude/
```

**Windows:**
```
%LOCALAPPDATA%\Claude\Logs\
```

## Multiple MCP Servers

You can configure multiple MCP servers:

```json
{
  "mcpServers": {
    "xplan": {
      "command": "xplan",
      "args": ["mcp", "serve", "--transport", "stdio"]
    },
    "another-server": {
      "command": "another-mcp-server",
      "args": ["serve"]
    }
  }
}
```

## Security Best Practices

1. **Don't commit credentials** - Authentication is handled by xplan-cli's keyring storage

2. **Use mock mode for demos** - Prevent accidental data modifications:
   ```json
   "env": {
     "XPLAN_MOCK": "true"
   }
   ```

3. **Logout when done** - Clear credentials on shared machines:
   ```bash
   xplan auth logout
   ```

4. **Review tool usage** - Claude will show which tools it's using. Review before approving actions that modify data.
