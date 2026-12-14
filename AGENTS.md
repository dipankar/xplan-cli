# AGENTS.md

Guidance for coding agents (and humans) working on xplan-cli, an unofficial Rust CLI and stdio MCP server for IRESS Xplan. The binary is `xplan`.

## Commands

There is no CI workflow yet (see the open `ci` issue). Run these before opening a pull request:

```sh
cargo build
cargo fmt --all -- --check
cargo clippy --all-targets -- -D warnings
cargo test
```

No Xplan account is needed:

- `tests/http_client.rs` mocks HTTP with `wiremock`.
- `tests/cli_mock.rs` runs the binary with `--mock`, which serves built-in sample data from `src/mock/` and needs no network or keyring.

Try commands by hand with `cargo run -- --mock --format json client list`. Mock mode rejects mutations (create, update, upload, delete) with `unsupported_in_mock_mode`.

## Layout

- `src/main.rs`: global flags (`--format`, `--mock`, `--verbose`), dispatch, and error reporting.
- `src/cli/commands/`: one module per command group (`client`, `portfolio`, `insurance`, `super_fund`, `risk`, `document`, `report`, `auth`, `config`, `mcp`).
- `src/cli/output.rs`: table and JSON output (`Outputter`).
- `src/cli/error.rs`: error classification, exit codes and the JSON error renderer.
- `src/api/`: the HTTP client (`client.rs`, with retries and backoff), auth headers (`auth.rs`), `endpoints/` and `models/`.
- `src/mcp/`: the stdio MCP server, tools and resources.
- `src/mock/`: sample data for `--mock`.
- `src/reports/`: report and PDF generation.
- `src/config/`: settings (`XPLAN_*` environment variables, config file) and keyring-backed credentials.
- `documentation/docs/`: user docs (MkDocs).

## Conventions

- Exit codes follow the shared agent-CLI contract (`src/cli/error.rs`): `0` ok, `1` general, `2` usage, `3` auth/config, `4` not found, `5` rate limited, `6` network.
- In JSON formats, errors go to stderr as `{"error": {"code", "message", "hint"}}`.
- Known differences from the shared contract:
  - The default output format is `table`, not JSON. Pass `--format json`, or set `output.default_format`.
  - Some commands still print plain text in JSON mode, or more than one JSON value (see the open `bug` issues).
  - There's no `--dry-run` yet (#3).

  Cross-CLI convergence is discussed at https://github.com/dipankar/.github/discussions/3.
- In JSON mode stdout must carry only the command's output, and diagnostics go to stderr. For `mcp serve`, stdout carries only JSON-RPC messages.
- Never log or print secrets (`X-App-Secret`, passwords, TOTP secrets, tokens).
- Only idempotent methods (GET, HEAD, PUT, DELETE, OPTIONS) are retried, on 429/502/503/504 and on connection errors or timeouts (`src/api/client.rs`). POST and PATCH are never retried.
- Update `documentation/docs/commands/` when you change a command's flags or output.

## What not to touch

- `README.md`: owned by the maintainer.
- The version in `Cargo.toml` and release tags: owned by the maintainer.
- Don't add tests that need a real Xplan instance or the OS keyring. Live checks are tracked in `needs-live-verification` issues.

## Picking work

- Open issues labelled `agent-ready` name the files involved and say what "done" means: https://github.com/dipankar/xplan-cli/issues?q=is%3Aopen+label%3Aagent-ready
- Roadmap board: https://github.com/users/dipankar/projects/4
- Contribution guide: https://github.com/dipankar/.github/blob/main/CONTRIBUTING.md

Comment on an issue to claim it before starting, and reference it in the pull request.
