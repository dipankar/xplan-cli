# config

Manage xplan-cli configuration.

## Overview

The `config` command manages xplan-cli settings stored in the configuration file.

## Configuration File Location

| Platform | Path |
|----------|------|
| Linux | `~/.config/xplan-cli/config.toml` |
| macOS | `~/Library/Application Support/xplan-cli/config.toml` |
| Windows | `%APPDATA%\xplan-cli\config.toml` |

## Subcommands

### show

Display current configuration.

```bash
xplan config show
```

**Example Output:**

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

### get

Get a specific configuration value.

```bash
xplan config get <KEY>
```

**Arguments:**

| Argument | Description |
|----------|-------------|
| `<KEY>` | Configuration key (dot notation) |

**Examples:**

```bash
xplan config get api.base_url
# Output: https://api.iressopen.com.au

xplan config get output.default_format
# Output: table

xplan config get mock.enabled
# Output: false
```

### set

Set a configuration value.

```bash
xplan config set <KEY> <VALUE>
```

**Arguments:**

| Argument | Description |
|----------|-------------|
| `<KEY>` | Configuration key (dot notation) |
| `<VALUE>` | New value |

**Examples:**

```bash
# Change default output format
xplan config set output.default_format json

# Use UAT environment
xplan config set api.use_uat true

# Enable mock mode
xplan config set mock.enabled true

# Increase timeout
xplan config set api.timeout_seconds 60

# Disable colored output
xplan config set output.color false
```

### path

Show the configuration file path.

```bash
xplan config path
```

**Example Output:**

```
/home/user/.config/xplan-cli/config.toml
```

### init

Initialize default configuration.

```bash
xplan config init [OPTIONS]
```

**Options:**

| Option | Description |
|--------|-------------|
| `--force` | Overwrite existing configuration |

**Examples:**

```bash
# Create config if it doesn't exist
xplan config init

# Overwrite existing config with defaults
xplan config init --force
```

## Configuration Reference

### [api] Section

| Key | Type | Default | Description |
|-----|------|---------|-------------|
| `base_url` | string | `https://api.iressopen.com.au` | Production API URL |
| `uat_url` | string | `https://api.uat.iressopen.com.au` | UAT API URL |
| `timeout_seconds` | integer | `30` | HTTP request timeout |
| `use_uat` | boolean | `false` | Use UAT environment |

### [output] Section

| Key | Type | Default | Description |
|-----|------|---------|-------------|
| `default_format` | string | `table` | Default output format |
| `color` | boolean | `true` | Enable ANSI colors |
| `pretty` | boolean | `true` | Pretty-print JSON output |

**Format Options:** `table`, `json`, `json-compact`, `csv`, `minimal`

### [mock] Section

| Key | Type | Default | Description |
|-----|------|---------|-------------|
| `enabled` | boolean | `false` | Enable mock mode |
| `data_path` | string | `null` | Path to mock data files |

## Environment Variables

Environment variables override configuration file settings. Use `XPLAN_` prefix with uppercase, underscored names:

| Variable | Config Key | Example |
|----------|------------|---------|
| `XPLAN_API_BASE_URL` | `api.base_url` | `https://custom.api.com` |
| `XPLAN_API_UAT_URL` | `api.uat_url` | `https://custom.uat.com` |
| `XPLAN_API_TIMEOUT_SECONDS` | `api.timeout_seconds` | `60` |
| `XPLAN_API_USE_UAT` | `api.use_uat` | `true` |
| `XPLAN_OUTPUT_DEFAULT_FORMAT` | `output.default_format` | `json` |
| `XPLAN_OUTPUT_COLOR` | `output.color` | `false` |
| `XPLAN_OUTPUT_PRETTY` | `output.pretty` | `false` |
| `XPLAN_MOCK` | `mock.enabled` | `true` |
| `XPLAN_MOCK_ENABLED` | `mock.enabled` | `true` |

**Examples:**

```bash
# Use UAT for this command
XPLAN_API_USE_UAT=true xplan client list

# Output JSON for this command
XPLAN_OUTPUT_DEFAULT_FORMAT=json xplan client list

# Enable mock mode for testing
XPLAN_MOCK=true xplan client list
```

## Configuration Priority

Settings are applied in this order (highest priority first):

1. **Command-line arguments** (e.g., `--format json`)
2. **Environment variables** (e.g., `XPLAN_OUTPUT_DEFAULT_FORMAT=json`)
3. **Configuration file** (`config.toml`)
4. **Default values**

## Complete Configuration Example

```toml
# ~/.config/xplan-cli/config.toml

[api]
# Production API endpoint
base_url = "https://api.iressopen.com.au"

# UAT/Testing endpoint
uat_url = "https://api.uat.iressopen.com.au"

# Request timeout in seconds
timeout_seconds = 30

# Use UAT environment instead of production
use_uat = false

[output]
# Default output format: table, json, json-compact, csv, minimal
default_format = "table"

# Enable colored terminal output
color = true

# Pretty-print JSON output
pretty = true

[mock]
# Enable mock mode (no API calls)
enabled = false

# Path to custom mock data (optional)
# data_path = "/path/to/mock/data"
```

## Scripting Examples

### Check Configuration

```bash
# Show all settings
xplan config show

# Check specific value
if [ "$(xplan config get mock.enabled)" = "true" ]; then
  echo "Running in mock mode"
fi
```

### Switch Environments

```bash
# Switch to UAT
xplan config set api.use_uat true

# Switch back to production
xplan config set api.use_uat false
```

### Reset Configuration

```bash
# Reset to defaults
xplan config init --force
```

### Backup Configuration

```bash
cp "$(xplan config path)" ~/.config/xplan-cli/config.toml.backup
```
