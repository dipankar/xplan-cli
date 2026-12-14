# config

Manage xplan-cli configuration.

## Overview

The `config` command manages xplan-cli settings stored in the configuration file.

## Configuration File Location

| Platform | Path |
|----------|------|
| Linux | `~/.config/xplan-cli/config.toml` |
| macOS | `~/Library/Application Support/com.xplan.xplan-cli/config.toml` |
| Windows | `%APPDATA%\xplan\xplan-cli\config\config.toml` |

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
# Use UAT environment
xplan config set api.use_uat true

# Increase timeout
xplan config set api.timeout_seconds 60
```

`output.default_format` applies when `--format` is not given, `output.pretty = false` makes `json` compact, and `mock.enabled = true` turns on mock mode. Invalid keys or values exit with code `2`. The config file is written with mode `0600` on Unix.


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

`XPLAN_*` environment variables override the file; see [Environment Variables](../configuration/environment.md).

## Configuration Priority

1. **Command-line arguments** (e.g., `--format json`, `--mock`)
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
if [ "$(xplan config get api.use_uat)" = "true" ]; then
  echo "Using UAT environment"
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
