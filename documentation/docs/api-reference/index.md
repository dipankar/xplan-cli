# API Reference

Technical reference for xplan-cli internals and output formats.

## Sections

### [Authentication](authentication.md)

Detailed documentation of authentication methods:

- API Key authentication
- Basic authentication with 2FA
- OAuth 2.0 flow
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
| `1` | General error |
| `2` | Authentication error |
| `3` | Not found |
| `4` | Validation error |
| `5` | Network error |

### Output Format Summary

| Format | Use Case |
|--------|----------|
| `table` | Human-readable terminal output |
| `json` | Programmatic access, readable |
| `json-compact` | Piping, storage efficiency |
| `csv` | Spreadsheet import |
| `minimal` | Shell scripting |

### HTTP Status Mapping

When using HTTP transport for MCP:

| Status | Meaning |
|--------|---------|
| `200` | Success |
| `400` | Bad request |
| `401` | Unauthorized |
| `404` | Not found |
| `500` | Server error |
