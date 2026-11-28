# Configuration

xplan-cli uses a TOML configuration file for persistent settings, with environment variable overrides for flexibility.

## Quick Start

Initialize default configuration:

```bash
xplan config init
```

View current settings:

```bash
xplan config show
```

## Configuration Methods

### 1. Configuration File

The primary configuration method. Settings are stored in a TOML file.

**Location by platform:**

| Platform | Path |
|----------|------|
| Linux | `~/.config/xplan-cli/config.toml` |
| macOS | `~/Library/Application Support/xplan-cli/config.toml` |
| Windows | `%APPDATA%\xplan-cli\config.toml` |

### 2. Environment Variables

Override any setting with `XPLAN_` prefixed environment variables:

```bash
XPLAN_MOCK=true xplan client list
XPLAN_OUTPUT_DEFAULT_FORMAT=json xplan client list
```

### 3. Command-Line Arguments

Override settings per-command:

```bash
xplan --format json client list
xplan --mock client list
```

## Priority Order

Settings are applied in this order (highest priority first):

1. Command-line arguments
2. Environment variables
3. Configuration file
4. Default values

## Sections

- [Settings Reference](settings.md) - Complete configuration file reference
- [Credentials](credentials.md) - Secure credential storage
- [Environment Variables](environment.md) - Environment variable reference

## Common Tasks

### Switch to UAT Environment

```bash
xplan config set api.use_uat true
```

### Change Default Output Format

```bash
xplan config set output.default_format json
```

### Enable Mock Mode

```bash
xplan config set mock.enabled true
```

### Reset to Defaults

```bash
xplan config init --force
```
