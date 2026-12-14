# Environment Variables

!!! warning "Known issue: environment overrides do not work yet"
    The settings loader reads variables with the `XPLAN_` prefix, but it splits names on every underscore, so names such as `XPLAN_API_USE_UAT` or `XPLAN_OUTPUT_DEFAULT_FORMAT` do not map to `api.use_uat` / `output.default_format` and are ignored. `XPLAN_MOCK=true` currently makes configuration loading fail with `invalid type: boolean, expected struct MockSettings`. Until this is fixed, use the config file (`xplan config set ...`) and command-line flags (`--mock`, `--format`).

## Variables that work today

| Variable | Description |
|----------|-------------|
| `RUST_LOG` | Log level filter for diagnostic output (e.g. `RUST_LOG=debug`). Default: `info`. |

## Intended mapping (not functional yet)

Once the loader is fixed, config keys are meant to map to environment variables like this:

| Config key | Environment variable |
|------------|----------------------|
| `api.base_url` | `XPLAN_API_BASE_URL` |
| `api.uat_url` | `XPLAN_API_UAT_URL` |
| `api.timeout_seconds` | `XPLAN_API_TIMEOUT_SECONDS` |
| `api.use_uat` | `XPLAN_API_USE_UAT` |

There are no environment variables for credentials. Credentials are read only from the OS keyring (see [Credentials](credentials.md)).

## Alternatives

```bash
# Switch to the UAT environment
xplan config set api.use_uat true

# Choose an output format per command
xplan client list --format json

# Use mock data
xplan --mock client list
```

Shell aliases work well for switching modes:

```bash
alias xplan-mock='xplan --mock'
alias xplan-json='xplan --format json'
```

## Priority

Command-line flags take precedence over the config file, which takes precedence over built-in defaults.

!!! note
    `output.default_format`, `output.color`, `output.pretty` and `mock.enabled` can be stored in the config file but are not yet read by the commands. Use `--format` and `--mock` instead.
