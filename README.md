# xplan-cli

[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](LICENSE)
[![Language: Rust](https://img.shields.io/badge/language-Rust-orange.svg)](https://www.rust-lang.org)

A command-line tool and MCP (Model Context Protocol) server that lets scripts and AI agents read and update data in IRESS Xplan financial planning software.

**Unofficial. Not affiliated with or endorsed by IRESS.** "IRESS" and "Xplan" are trademarks of their respective owner.

> **Status: early development.** Mock mode works without any credentials. API-key authentication is implemented; OAuth login and the HTTP MCP transport are not implemented yet, and basic-auth/2FA settings are stored but not yet used to obtain a session.

## Features

- **10 command groups**: `auth`, `client`, `portfolio`, `insurance`, `super`, `risk`, `document`, `report`, `mcp`, `config`
- **MCP server over stdio** with 8 tools, 7 resources and 3 prompts for AI agents (Claude Desktop and other MCP clients)
- **5 output formats**: `table`, `json`, `json-compact`, `csv`, `minimal`
- **Report generation** (PDF, CSV or JSON): client summary, portfolio valuation, and draft fee-disclosure and Statement of Advice (SOA) templates. The fee-disclosure and SOA reports contain placeholder text and example fees, not real advice content. PDF output needs the Liberation Sans fonts installed; otherwise a `.txt` file is written instead.
- **Credential storage in the OS keyring** (macOS Keychain, Secret Service on Linux, Windows Credential Manager)
- **Mock mode** with built-in sample data for development and testing

## Install

The crate is not published on crates.io. Install from GitHub:

```bash
cargo install --git https://github.com/dipankar/xplan-cli
```

Or build from source:

```bash
git clone https://github.com/dipankar/xplan-cli
cd xplan-cli
cargo build --release
# Binary: target/release/xplan
```

On Linux the keyring backend needs libsecret (`sudo apt install libsecret-1-dev` on Debian/Ubuntu).

## Quick start

Try it without credentials using mock data:

```bash
xplan --mock client list
xplan --mock client get C001 --include portfolio,insurance
xplan --mock report client-summary C001 --report-format json
```

Against a real Xplan API:

```bash
xplan config init
xplan auth login --api-key <APP_ID> --api-secret <APP_SECRET>
xplan auth status

xplan client list --limit 10
xplan client search "John Smith"
CLIENT_ID=$(xplan client search "John Smith" --format minimal | head -1)
xplan client get "$CLIENT_ID" --format json
```

## Commands

| Command | Subcommands |
|---------|-------------|
| `xplan auth` | `login`, `logout`, `status` |
| `xplan client` | `list`, `get`, `search`, `create`, `update` |
| `xplan portfolio` | `list`, `get`, `holdings`, `transactions`, `performance` |
| `xplan insurance` | `list`, `get`, `policies`, `coverage` |
| `xplan super` | `list`, `get`, `contributions`, `caps`, `options` |
| `xplan risk` | `get`, `update`, `options` |
| `xplan document` | `list`, `get`, `upload`, `download`, `delete` |
| `xplan report` | `client-summary`, `portfolio-valuation`, `fee-disclosure`, `soa`, `types` |
| `xplan mcp` | `serve`, `tools`, `resources` |
| `xplan config` | `show`, `get`, `set`, `path`, `init` |

Global options: `-f/--format <FORMAT>`, `--mock`, `-v/--verbose` (debug logs on stderr).

## Configuration

The config file lives at `~/.config/xplan-cli/config.toml` on Linux (run `xplan config path` to see the location on your system):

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

Use `xplan config set <key> <value>` (for example `xplan config set api.use_uat true`) to change values; the file is written with mode 0600. Every key can be overridden by an environment variable (`XPLAN_API_USE_UAT`, `XPLAN_OUTPUT_DEFAULT_FORMAT`, `XPLAN_MOCK`, ...); see [documentation/docs/configuration/environment.md](documentation/docs/configuration/environment.md). Credentials come from the OS keyring, or from `XPLAN_API_KEY` + `XPLAN_API_SECRET` when both are set.

## MCP server

```bash
xplan mcp serve            # stdio transport (default)
xplan mcp tools            # list tools
xplan mcp resources        # list resources
```

Claude Desktop config (`~/Library/Application Support/Claude/claude_desktop_config.json` on macOS):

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

Add `"--mock"` before `"mcp"` in `args` to try it with sample data.

**Tools:** `search_clients`, `get_client_details`, `get_portfolio_summary`, `get_insurance_coverage`, `get_superannuation_balance`, `get_risk_profile`, `update_risk_profile`, `list_documents`

**Resources:** `xplan://clients`, `xplan://client/{id}`, and `/portfolio`, `/insurance`, `/super`, `/risk`, `/documents` under each client

**Prompts:** `client_review`, `portfolio_analysis`, `insurance_needs`

## Scripting and agents

- Command output is the only thing on stdout; logs and errors go to stderr.
- With `--format json` (or `json-compact`), errors are one JSON object on stderr: `{"error":{"code":"not_found","message":"...","hint":"..."}}`.
- Exit codes: `0` ok, `1` general/API error, `2` usage error, `3` auth/config error, `4` not found, `5` rate limited, `6` network/timeout.
- Idempotent requests are retried on 429/502/503/504 and connection errors with exponential backoff, honouring `Retry-After`.

## Development

```bash
cargo build
cargo test
```

## Documentation

Detailed guides are in the [`documentation/`](documentation/docs/index.md) folder (an MkDocs site; run `mkdocs serve` inside `documentation/` to browse it locally).

## Releasing

Move the `[Unreleased]` entries in `CHANGELOG.md` under a new `## [X.Y.Z] - YYYY-MM-DD` heading, bump the version in `Cargo.toml`, and merge that to `main`.
Then tag the merge commit and push the tag: `git tag vX.Y.Z && git push origin vX.Y.Z`.
The release workflow creates the GitHub Release with that `CHANGELOG.md` section as its notes, and fails if the section is missing.

## License

MIT. See [LICENSE](LICENSE).
