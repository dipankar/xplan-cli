# Error Handling

Reference for xplan-cli error codes, messages, and troubleshooting.

## Exit Codes

| Code | Meaning |
|------|---------|
| `0` | Success |
| `1` | The command failed (any runtime error: authentication, not found, network, validation) |
| `2` | Invalid command-line usage (reported by the argument parser) |

Distinct exit codes per error category are not implemented yet.

### Using Exit Codes in Scripts

```bash
if ! xplan client get CLI001 > /dev/null; then
  echo "Lookup failed"
fi
```

## Error Message Format

When a command fails, xplan-cli logs a line such as:

```
ERROR xplan: Command failed: <error message>
```

The log line is written by the logging layer (to stdout in the current build), and the process exits with code `1`. Errors are not emitted as JSON, even with `--format json`.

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

The `--verbose` flag is accepted but does not change output yet. Use `RUST_LOG` (below) instead.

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

### Retry on Failure

```bash
for attempt in 1 2 3; do
  xplan client list && break
  echo "Attempt $attempt failed, retrying..."
  sleep 2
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
