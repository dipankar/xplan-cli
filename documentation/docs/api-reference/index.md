# API Reference

Technical reference for xplan-cli internals and output formats.

## Sections

### [Authentication](authentication.md)

Detailed documentation of authentication methods:

- API Key authentication
- Basic authentication with 2FA (incomplete)
- OAuth 2.0 flow (not implemented)
- Token management

### [Output Formats](output-formats.md)

Complete reference for all output formats:

- Table format
- JSON format
- JSON-compact format
- CSV format
- Minimal format

### [Error Handling](error-handling.md)

Error codes, messages, and troubleshooting:

- Exit codes
- Error message format
- Common errors and solutions

## Quick Reference

### Exit Codes

| Code | Meaning |
|------|---------|
| `0` | Success |
| `1` | General or API error (server error, rejected request, invalid response) |
| `2` | Usage error (invalid arguments or values) |
| `3` | Authentication or configuration error (missing/invalid credentials, access denied, keyring or config file problems) |
| `4` | Not found |
| `5` | Rate limited (after retries) |
| `6` | Network error or timeout (after retries) |

See [Error Handling](error-handling.md).

### Output Format Summary

| Format | Use Case |
|--------|----------|
| `table` | Human-readable terminal output |
| `json` | Programmatic access, readable |
| `json-compact` | Piping, storage efficiency |
| `csv` | Spreadsheet import |
| `minimal` | Shell scripting |

