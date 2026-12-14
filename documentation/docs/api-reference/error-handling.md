# Error Handling

Reference for xplan-cli error codes, messages, and troubleshooting.

## Exit Codes

| Code | Meaning |
|------|---------|
| `0` | Success |
| `1` | General or API error (server error, rejected request, invalid response) |
| `2` | Usage error (invalid arguments or values) |
| `3` | Authentication or configuration error (missing/invalid credentials, access denied, keyring or config file problems) |
| `4` | Not found |
| `5` | Rate limited (after retries) |
| `6` | Network error or timeout (after retries) |

### Using Exit Codes in Scripts

```bash
xplan client get CLI001 --format json > client.json
case $? in
  0) echo "ok" ;;
  3) echo "Not authenticated - run: xplan auth login" ;;
  4) echo "Client not found" ;;
  5|6) echo "Transient failure, try again later" ;;
  *) echo "Error" ;;
esac
```

## Error Output

Errors are written to stderr; stdout stays empty on failure.

Text formats (`table`, `csv`, `minimal`):

```
Error: Resource not found: Client CLI999 not found
Hint: Use 'xplan client search' to find IDs
```

JSON formats (`json`, `json-compact`) print a single JSON object on one line:

```json
{"error":{"code":"not_found","message":"Resource not found: Client CLI999 not found","hint":"Use 'xplan client search' to find IDs"}}
```

Error codes: `auth_required`, `auth_failed`, `token_expired`, `access_denied`, `not_found`, `validation_error`, `rate_limited`, `server_error`, `network_error`, `invalid_response`, `usage_error`, `config_error`, `unsupported_in_mock_mode`, `error`. The `hint` field is omitted when there is none.

## Retries

Idempotent requests (GET, PUT, DELETE) are retried up to 3 times on HTTP 429, 502, 503 and 504 and on connection errors or timeouts, with exponential backoff (0.5 s base, with jitter) and honouring `Retry-After` (capped at 30 s). POST and PATCH requests are never retried.

## Common Errors

### Authentication Errors

#### "Authentication required"

**Cause:** No credentials stored

**Solution:**
```bash
xplan auth login --api-key <APP_ID> --api-secret <SECRET>
```

#### "Invalid credentials"

**Cause:** Credentials are incorrect or expired

**Solution:**
```bash
xplan auth logout
xplan auth login --api-key <APP_ID> --api-secret <SECRET>
```

#### "Token expired"

**Cause:** Access token expired and couldn't be refreshed

**Solution:**
```bash
xplan auth logout
xplan auth login --api-key <APP_ID> --api-secret <SECRET>
```

#### "2FA code invalid"

**Cause:** TOTP code is incorrect or expired

**Solution:**
- Verify system clock is accurate
- Check TOTP secret is correct
- Wait for next 30-second window

---

### Not Found Errors

#### "Client {id} not found"

**Cause:** Client ID doesn't exist

**Solution:**
```bash
# Search for correct client
xplan client search "name"
```

#### "Portfolio {id} not found"

**Cause:** Portfolio ID doesn't exist or belongs to different client

**Solution:**
```bash
# List client portfolios
xplan portfolio list --client CLI001
```

#### "Document {id} not found"

**Cause:** Document doesn't exist or was deleted

**Solution:**
```bash
# List client documents
xplan document list --client CLI001
```

---

### Validation Errors

#### "Invalid date format"

**Cause:** Date not in YYYY-MM-DD format

**Solution:**
```bash
# Correct format
xplan portfolio holdings PF001 --date 2024-01-31
```

#### "Invalid format option"

**Cause:** Unknown output format specified

**Solution:**
```bash
# Valid formats: table, json, json-compact, csv, minimal
xplan client list --format json
```

#### "Required option missing"

**Cause:** Required parameter not provided

**Solution:**
```bash
# Check command help
xplan client create --help
```

---

### Network Errors

#### "Connection refused"

**Cause:** Cannot reach API server

**Solution:**
- Check internet connection
- Verify API URL is correct: `xplan config get api.base_url`
- Check if UAT mode is incorrectly enabled

#### "Request timeout"

**Cause:** Server took too long to respond

**Solution:**
```bash
# Increase timeout
xplan config set api.timeout_seconds 60
```

#### "SSL certificate error"

**Cause:** Certificate validation failed

**Solution:**
- Check system date/time
- Update CA certificates
- Verify you're using the correct API URL

---

### API Errors

#### "Rate limit exceeded"

**Cause:** Too many requests to API

**Solution:**
- Wait and retry
- Reduce request frequency in scripts

#### "Permission denied"

**Cause:** Insufficient permissions for operation

**Solution:**
- Check your API credentials have required permissions
- Contact administrator to grant access

#### "Server error"

**Cause:** Xplan API returned an error

**Solution:**
- Retry the request
- Check Xplan system status
- Contact support if persistent

## Verbose Mode

`--verbose` enables debug logging on stderr (equivalent to `RUST_LOG=debug`), including retry attempts.

## Logging

Set log level via environment:

```bash
RUST_LOG=debug xplan client list
```

Log levels:

| Level | Description |
|-------|-------------|
| `error` | Errors only |
| `warn` | Warnings and errors |
| `info` | Informational messages |
| `debug` | Detailed debugging |
| `trace` | Very detailed tracing |

## Error Handling in Scripts

### Check for Success

```bash
if xplan client get CLI001 > /dev/null 2>&1; then
  echo "Client exists"
else
  echo "Client not found or error"
fi
```

### Capture Error Messages

```bash
output=$(xplan client get CLI999 2>&1)
exit_code=$?

if [ $exit_code -ne 0 ]; then
  echo "Error: $output"
fi
```

### Retry on Transient Failure

```bash
for attempt in 1 2 3; do
  xplan client list && break
  code=$?
  [ $code -eq 5 ] || [ $code -eq 6 ] || exit $code
  sleep 10
done
```

## Reporting Issues

When reporting issues, include:

1. **Command executed:**
   ```bash
   xplan --verbose client get CLI001
   ```

2. **Exit code:**
   ```bash
   echo $?
   ```

3. **Version:**
   ```bash
   xplan --version
   ```

4. **Configuration:**
   ```bash
   xplan config show
   ```

5. **Environment:**
   - Operating system
   - Shell being used
