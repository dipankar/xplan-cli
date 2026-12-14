# Environment Variables

Environment variables override the config file, and command-line flags override both.

## Configuration overrides

| Variable | Config key | Type |
|----------|------------|------|
| `XPLAN_API_BASE_URL` | `api.base_url` | string |
| `XPLAN_API_UAT_URL` | `api.uat_url` | string |
| `XPLAN_API_TIMEOUT_SECONDS` | `api.timeout_seconds` | integer |
| `XPLAN_API_USE_UAT` | `api.use_uat` | boolean |
| `XPLAN_OUTPUT_DEFAULT_FORMAT` | `output.default_format` | `table`, `json`, `json-compact`, `csv`, `minimal` |
| `XPLAN_OUTPUT_COLOR` | `output.color` | boolean (ANSI colour in log output on stderr) |
| `XPLAN_OUTPUT_PRETTY` | `output.pretty` | boolean (`false` makes `json` compact) |
| `XPLAN_MOCK` | `mock.enabled` | boolean |
| `XPLAN_MOCK_ENABLED` | `mock.enabled` | boolean (takes precedence over `XPLAN_MOCK`) |

Booleans accept `true`/`false`, `1`/`0`, `yes`/`no` and `on`/`off`. An invalid value (for example a non-numeric timeout) is a configuration error and exits with code `3`.

## Credentials

| Variable | Description |
|----------|-------------|
| `XPLAN_API_KEY` | API key (App ID) |
| `XPLAN_API_SECRET` | API secret |

When both are set and non-empty, they are used instead of the OS keyring, which is useful for CI and headless servers. Environment variables are visible to other processes run by the same user, so prefer the keyring on shared machines.

## Logging

| Variable | Description |
|----------|-------------|
| `RUST_LOG` | Log filter, e.g. `RUST_LOG=debug`. Default `warn` (`debug` with `--verbose`). Logs always go to stderr. |

## Examples

```bash
# Use UAT for one command
XPLAN_API_USE_UAT=true xplan client list

# JSON by default for a script
export XPLAN_OUTPUT_DEFAULT_FORMAT=json
xplan client list

# Mock mode
XPLAN_MOCK=true xplan client list
```

### GitHub Actions

```yaml
env:
  XPLAN_API_KEY: ${{ secrets.XPLAN_API_KEY }}
  XPLAN_API_SECRET: ${{ secrets.XPLAN_API_SECRET }}
  XPLAN_API_USE_UAT: "true"
  XPLAN_OUTPUT_DEFAULT_FORMAT: json-compact
steps:
  - run: cargo install --git https://github.com/dipankar/xplan-cli
  - run: xplan client list --limit 5
```

## Priority

```
Command-line flags (--format, --mock)   highest
Environment variables (XPLAN_*)
Config file (config.toml)
Built-in defaults                         lowest
```

`xplan config set` writes only the values from the config file plus your change; it never persists temporary `XPLAN_*` overrides.
