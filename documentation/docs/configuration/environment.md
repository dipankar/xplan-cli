# Environment Variables

Override any xplan-cli setting using environment variables.

## Naming Convention

Environment variables use the `XPLAN_` prefix with uppercase, underscored names:

```
Config Key              → Environment Variable
api.base_url           → XPLAN_API_BASE_URL
output.default_format  → XPLAN_OUTPUT_DEFAULT_FORMAT
mock.enabled           → XPLAN_MOCK_ENABLED
```

## Variable Reference

### API Settings

| Variable | Type | Default | Description |
|----------|------|---------|-------------|
| `XPLAN_API_BASE_URL` | string | `https://api.iressopen.com.au` | Production API URL |
| `XPLAN_API_UAT_URL` | string | `https://api.uat.iressopen.com.au` | UAT API URL |
| `XPLAN_API_TIMEOUT_SECONDS` | integer | `30` | Request timeout |
| `XPLAN_API_USE_UAT` | boolean | `false` | Use UAT environment |

### Output Settings

| Variable | Type | Default | Description |
|----------|------|---------|-------------|
| `XPLAN_OUTPUT_DEFAULT_FORMAT` | string | `table` | Default format |
| `XPLAN_OUTPUT_COLOR` | boolean | `true` | Enable colors |
| `XPLAN_OUTPUT_PRETTY` | boolean | `true` | Pretty-print JSON |

### Mock Settings

| Variable | Type | Default | Description |
|----------|------|---------|-------------|
| `XPLAN_MOCK` | boolean | `false` | Enable mock mode |
| `XPLAN_MOCK_ENABLED` | boolean | `false` | Enable mock mode (alias) |
| `XPLAN_MOCK_DATA_PATH` | string | - | Custom mock data path |

### Authentication (Optional)

| Variable | Type | Description |
|----------|------|-------------|
| `XPLAN_API_KEY` | string | API Key (App ID) |
| `XPLAN_API_SECRET` | string | API Secret |

!!! note
    Authentication via environment variables is primarily for CI/CD. Prefer `xplan auth login` for interactive use.

## Usage Examples

### Single Command Override

```bash
# Use JSON output for this command only
XPLAN_OUTPUT_DEFAULT_FORMAT=json xplan client list

# Use mock mode for this command
XPLAN_MOCK=true xplan client list

# Use UAT environment
XPLAN_API_USE_UAT=true xplan client list
```

### Session Override

```bash
# Set for entire shell session
export XPLAN_OUTPUT_DEFAULT_FORMAT=json
export XPLAN_OUTPUT_COLOR=false

xplan client list
xplan portfolio list --client CLI001
```

### Combining Variables

```bash
# Multiple overrides
XPLAN_MOCK=true \
XPLAN_OUTPUT_DEFAULT_FORMAT=json \
XPLAN_OUTPUT_PRETTY=false \
xplan client list
```

## CI/CD Examples

### GitHub Actions

```yaml
name: Xplan Integration
on: [push]

jobs:
  test:
    runs-on: ubuntu-latest
    env:
      XPLAN_API_KEY: ${{ secrets.XPLAN_API_KEY }}
      XPLAN_API_SECRET: ${{ secrets.XPLAN_API_SECRET }}
      XPLAN_API_USE_UAT: true
      XPLAN_OUTPUT_DEFAULT_FORMAT: json-compact
      XPLAN_OUTPUT_COLOR: false

    steps:
      - uses: actions/checkout@v4

      - name: Install xplan-cli
        run: cargo install xplan-cli

      - name: Run tests
        run: |
          xplan auth status
          xplan client list --limit 5
```

### GitLab CI

```yaml
test:
  image: rust:latest
  variables:
    XPLAN_API_KEY: $XPLAN_API_KEY
    XPLAN_API_SECRET: $XPLAN_API_SECRET
    XPLAN_API_USE_UAT: "true"
    XPLAN_OUTPUT_DEFAULT_FORMAT: "json"
  script:
    - cargo install xplan-cli
    - xplan client list
```

### Docker

```dockerfile
FROM rust:latest

RUN cargo install xplan-cli

ENV XPLAN_OUTPUT_DEFAULT_FORMAT=json
ENV XPLAN_OUTPUT_COLOR=false

ENTRYPOINT ["xplan"]
```

```bash
docker run -e XPLAN_API_KEY=xxx -e XPLAN_API_SECRET=yyy xplan-cli client list
```

## Shell Configuration

### Bash

Add to `~/.bashrc`:

```bash
# xplan-cli defaults
export XPLAN_OUTPUT_DEFAULT_FORMAT=table
export XPLAN_OUTPUT_COLOR=true

# Aliases for common tasks
alias xplan-uat='XPLAN_API_USE_UAT=true xplan'
alias xplan-mock='XPLAN_MOCK=true xplan'
alias xplan-json='XPLAN_OUTPUT_DEFAULT_FORMAT=json xplan'
```

### Zsh

Add to `~/.zshrc`:

```zsh
# xplan-cli defaults
export XPLAN_OUTPUT_DEFAULT_FORMAT=table
export XPLAN_OUTPUT_COLOR=true

# Functions for environment switching
xplan-uat() { XPLAN_API_USE_UAT=true xplan "$@" }
xplan-mock() { XPLAN_MOCK=true xplan "$@" }
```

### Fish

Add to `~/.config/fish/config.fish`:

```fish
set -x XPLAN_OUTPUT_DEFAULT_FORMAT table
set -x XPLAN_OUTPUT_COLOR true

function xplan-uat
    XPLAN_API_USE_UAT=true xplan $argv
end

function xplan-mock
    XPLAN_MOCK=true xplan $argv
end
```

## Priority

Environment variables override config file settings but are overridden by command-line arguments:

```
Command-line args  (highest)
    ↓
Environment variables
    ↓
Config file (config.toml)
    ↓
Default values     (lowest)
```

**Example:**

```bash
# Config file has: default_format = "table"
# Environment has: XPLAN_OUTPUT_DEFAULT_FORMAT=json
# Command line has: --format csv

# Result: CSV format is used (command-line wins)
xplan client list --format csv
```

## Boolean Values

Boolean environment variables accept:

| True | False |
|------|-------|
| `true` | `false` |
| `1` | `0` |
| `yes` | `no` |

```bash
XPLAN_MOCK=true xplan client list
XPLAN_MOCK=1 xplan client list
XPLAN_MOCK=yes xplan client list
```
