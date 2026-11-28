# Error Handling

Reference for xplan-cli error codes, messages, and troubleshooting.

## Exit Codes

| Code | Name | Description |
|------|------|-------------|
| `0` | Success | Command completed successfully |
| `1` | General Error | Unspecified error occurred |
| `2` | Auth Error | Authentication failed |
| `3` | Not Found | Resource not found |
| `4` | Validation Error | Invalid input or parameters |
| `5` | Network Error | Connection or network failure |

### Using Exit Codes in Scripts

```bash
xplan client get CLI001
case $? in
  0) echo "Success" ;;
  2) echo "Not authenticated - run: xplan auth login" ;;
  3) echo "Client not found" ;;
  *) echo "Error occurred" ;;
esac
```

## Error Message Format

### Standard Error Output

Errors are written to stderr:

```
Error: Client CLI999 not found

Hint: Use 'xplan client search' to find clients
```

### JSON Error Format

With `--format json`:

```json
{
  "error": {
    "code": "not_found",
    "message": "Client CLI999 not found",
    "hint": "Use 'xplan client search' to find clients"
  }
}
```

## Common Errors

### Authentication Errors

#### "Authentication required"

**Exit Code:** 2

**Cause:** No credentials stored

**Solution:**
```bash
xplan auth login --api-key <APP_ID> --api-secret <SECRET>
```

#### "Invalid credentials"

**Exit Code:** 2

**Cause:** Credentials are incorrect or expired

**Solution:**
```bash
xplan auth logout
xplan auth login --api-key <APP_ID> --api-secret <SECRET>
```

#### "Token expired"

**Exit Code:** 2

**Cause:** Access token expired and couldn't be refreshed

**Solution:**
```bash
xplan auth logout
xplan auth login --api-key <APP_ID> --api-secret <SECRET>
```

#### "2FA code invalid"

**Exit Code:** 2

**Cause:** TOTP code is incorrect or expired

**Solution:**
- Verify system clock is accurate
- Check TOTP secret is correct
- Wait for next 30-second window

---

### Not Found Errors

#### "Client {id} not found"

**Exit Code:** 3

**Cause:** Client ID doesn't exist

**Solution:**
```bash
# Search for correct client
xplan client search "name"
```

#### "Portfolio {id} not found"

**Exit Code:** 3

**Cause:** Portfolio ID doesn't exist or belongs to different client

**Solution:**
```bash
# List client portfolios
xplan portfolio list --client CLI001
```

#### "Document {id} not found"

**Exit Code:** 3

**Cause:** Document doesn't exist or was deleted

**Solution:**
```bash
# List client documents
xplan document list --client CLI001
```

---

### Validation Errors

#### "Invalid date format"

**Exit Code:** 4

**Cause:** Date not in YYYY-MM-DD format

**Solution:**
```bash
# Correct format
xplan portfolio holdings PF001 --date 2024-01-31
```

#### "Invalid format option"

**Exit Code:** 4

**Cause:** Unknown output format specified

**Solution:**
```bash
# Valid formats: table, json, json-compact, csv, minimal
xplan client list --format json
```

#### "Required option missing"

**Exit Code:** 4

**Cause:** Required parameter not provided

**Solution:**
```bash
# Check command help
xplan client create --help
```

---

### Network Errors

#### "Connection refused"

**Exit Code:** 5

**Cause:** Cannot reach API server

**Solution:**
- Check internet connection
- Verify API URL is correct: `xplan config get api.base_url`
- Check if UAT mode is incorrectly enabled

#### "Request timeout"

**Exit Code:** 5

**Cause:** Server took too long to respond

**Solution:**
```bash
# Increase timeout
xplan config set api.timeout_seconds 60
```

#### "SSL certificate error"

**Exit Code:** 5

**Cause:** Certificate validation failed

**Solution:**
- Check system date/time
- Update CA certificates
- Verify you're using the correct API URL

---

### API Errors

#### "Rate limit exceeded"

**Exit Code:** 1

**Cause:** Too many requests to API

**Solution:**
- Wait and retry
- Reduce request frequency in scripts

#### "Permission denied"

**Exit Code:** 1

**Cause:** Insufficient permissions for operation

**Solution:**
- Check your API credentials have required permissions
- Contact administrator to grant access

#### "Server error"

**Exit Code:** 1

**Cause:** Xplan API returned an error

**Solution:**
- Retry the request
- Check Xplan system status
- Contact support if persistent

## Verbose Mode

Enable verbose output for debugging:

```bash
xplan --verbose client list
```

This shows:

- Request URLs
- HTTP methods
- Response status codes
- Timing information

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

### Retry on Network Errors

```bash
max_retries=3
retry_count=0

while [ $retry_count -lt $max_retries ]; do
  if xplan client list; then
    break
  fi

  exit_code=$?
  if [ $exit_code -eq 5 ]; then  # Network error
    retry_count=$((retry_count + 1))
    echo "Network error, retrying ($retry_count/$max_retries)..."
    sleep 2
  else
    echo "Non-retryable error"
    exit $exit_code
  fi
done
```

### Handle JSON Errors

```bash
result=$(xplan client get CLI001 --format json 2>&1)

if echo "$result" | jq -e '.error' > /dev/null 2>&1; then
  error_code=$(echo "$result" | jq -r '.error.code')
  error_msg=$(echo "$result" | jq -r '.error.message')
  echo "Error [$error_code]: $error_msg"
  exit 1
fi

# Process successful result
echo "$result" | jq '.first_name'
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
