# Settings Reference

Complete reference for xplan-cli configuration file.

## Configuration File

### Location

Find your configuration file path:

```bash
xplan config path
```

### Default Locations

| Platform | Path |
|----------|------|
| Linux | `~/.config/xplan-cli/config.toml` |
| macOS | `~/Library/Application Support/com.xplan.xplan-cli/config.toml` |
| Windows | `%APPDATA%\xplan\xplan-cli\config\config.toml` |

## Complete Configuration

```toml
# xplan-cli configuration file

[api]
# Production API endpoint
base_url = "https://api.iressopen.com.au"

# UAT/Testing endpoint
uat_url = "https://api.uat.iressopen.com.au"

# HTTP request timeout in seconds
timeout_seconds = 30

# Use UAT environment instead of production
use_uat = false

[output]
# Default output format
# Options: table, json, json-compact, csv, minimal
default_format = "table"

# Enable ANSI color codes in terminal output
color = true

# Pretty-print JSON output with indentation
pretty = true

[mock]
# Enable mock mode (no real API calls)
enabled = false

# Custom path to mock data files (optional)
# data_path = "/path/to/mock/data"
```

## Section Reference

### [api]

API connection settings.

| Key | Type | Default | Description |
|-----|------|---------|-------------|
| `base_url` | string | `https://api.iressopen.com.au` | Production Xplan API endpoint |
| `uat_url` | string | `https://api.uat.iressopen.com.au` | UAT environment endpoint |
| `timeout_seconds` | integer | `30` | HTTP request timeout (max: 300) |
| `use_uat` | boolean | `false` | Use UAT instead of production |

**Examples:**

```toml
[api]
# Custom API endpoint
base_url = "https://custom-xplan-api.example.com"

# Longer timeout for slow connections
timeout_seconds = 60

# Enable UAT mode
use_uat = true
```

### [output]

Output formatting settings.

!!! note "Not yet applied"
    `output.default_format`, `output.color`, `output.pretty` and `mock.enabled` are stored but not yet read by the commands. Use the `--format` and `--mock` flags instead.

| Key | Type | Default | Description |
|-----|------|---------|-------------|
| `default_format` | string | `table` | Default output format |
| `color` | boolean | `true` | Enable ANSI colors |
| `pretty` | boolean | `true` | Pretty-print JSON |

**Format Options:**

| Format | Description |
|--------|-------------|
| `table` | Human-readable tables with borders |
| `json` | Pretty-printed JSON with indentation |
| `json-compact` | Minified JSON (no whitespace) |
| `csv` | Comma-separated values |
| `minimal` | IDs only, one per line |

**Examples:**

```toml
[output]
# Always output JSON
default_format = "json"

# Disable colors (for piping)
color = false

# Compact JSON output
pretty = false
```

### [mock]

Mock mode settings for development and testing.

| Key | Type | Default | Description |
|-----|------|---------|-------------|
| `enabled` | boolean | `false` | Enable mock mode |
| `data_path` | string | `null` | Custom mock data directory |

**Examples:**

```toml
[mock]
# Enable mock mode by default
enabled = true

# Use custom mock data
data_path = "/home/user/xplan-mock-data"
```

## Managing Settings

### View All Settings

```bash
xplan config show
```

### Get a Setting

```bash
xplan config get api.base_url
xplan config get output.default_format
```

### Set a Setting

```bash
xplan config set api.timeout_seconds 60
xplan config set api.use_uat true
```

### Reset to Defaults

```bash
xplan config init --force
```

## Tips

### CI/CD Pipelines

Environment-variable overrides (`XPLAN_*`) are not working yet; see [Environment Variables](environment.md). Write a `config.toml` in the pipeline (or use `xplan config set`) and pass `--format json-compact` on each command.

### Multiple Environments

Create environment-specific config files and symlink:

```bash
# Create environment configs
cp ~/.config/xplan-cli/config.toml ~/.config/xplan-cli/config.prod.toml
cp ~/.config/xplan-cli/config.toml ~/.config/xplan-cli/config.uat.toml

# Edit UAT config
vim ~/.config/xplan-cli/config.uat.toml
# Set use_uat = true

# Switch environments
ln -sf ~/.config/xplan-cli/config.uat.toml ~/.config/xplan-cli/config.toml
```

### Testing Changes

```bash
# Test with mock data (no API calls)
xplan --mock client list
```
