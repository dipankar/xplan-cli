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
| macOS | `~/Library/Application Support/com.xplan.xplan-cli/config.toml` |
| Windows | `%APPDATA%\xplan\xplan-cli\config\config.toml` |

### 2. Environment Variables

Environment-variable overrides (`XPLAN_*`) are not working yet; see [Environment Variables](environment.md).

### 3. Command-Line Arguments

Override settings per-command:

```bash
xplan --format json client list
xplan --mock client list
```

## Priority Order

Settings are applied in this order (highest priority first):

1. Command-line arguments
2. Configuration file
3. Default values

## Sections

- [Settings Reference](settings.md) - Complete configuration file reference
- [Credentials](credentials.md) - Secure credential storage
- [Environment Variables](environment.md) - Environment variable reference

## Common Tasks

### Switch to UAT Environment

```bash
xplan config set api.use_uat true
```

### Change Output Format

```bash
xplan client list --format json
```

### Use Mock Mode

```bash
xplan --mock client list
```

### Reset to Defaults

```bash
xplan config init --force
```
