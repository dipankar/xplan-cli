# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

No version has been tagged yet. The current state of the project:

### Added

- `xplan` command-line tool with ten command groups: `auth`, `client`, `portfolio`, `insurance`, `super`, `risk`, `document`, `report`, `mcp` and `config`.
- MCP server over stdio with 8 tools, 7 resources and 3 prompts for AI agents.
- Output as `table`, `json`, `json-compact`, `csv` or `minimal`.
- Report generation (PDF, CSV or JSON): client summary, portfolio valuation, and draft fee-disclosure and Statement of Advice templates.
- API-key authentication, with credentials stored in the OS keyring.
- Mock mode with built-in sample data, usable without credentials.
- Retries with exponential backoff for idempotent requests on 429/502/503/504 and connection errors, honouring `Retry-After`.
- Documented environment overrides, exit codes and the JSON error format.

### Fixed

- In JSON formats, `client create`, `client update` and `risk update` now print a single JSON object, and success and error messages are properly escaped (#9).

[Unreleased]: https://github.com/dipankar/xplan-cli/commits/main
