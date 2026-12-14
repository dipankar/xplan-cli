# Credentials

xplan-cli stores authentication credentials securely using your operating system's native credential storage.

## Credential Storage

### Storage Backends

| Platform | Backend | Service Name |
|----------|---------|--------------|
| Linux | libsecret (GNOME Keyring, KDE Wallet) | `xplan-cli` |
| macOS | Keychain | `xplan-cli` |
| Windows | Windows Credential Manager | `xplan-cli` |

### Stored Data

When you authenticate, the following is stored:

| Credential | Auth Method | Description |
|------------|-------------|-------------|
| App ID | API Key | Your Xplan application ID |
| App Secret | API Key | Your Xplan application secret |
| Access Token | OAuth (not implemented) | Reserved; not populated yet |
| Refresh Token | OAuth (not implemented) | Reserved; not populated yet |
| Token Expiry | OAuth (not implemented) | Reserved; not populated yet |
| Username | Basic Auth (incomplete) | Login username |
| TOTP Secret | Basic Auth + 2FA (incomplete) | Two-factor authentication secret |

## Security Features

### Encryption

Credentials are protected by your OS keyring (Secret Service on Linux, Keychain on macOS, Credential Manager/DPAPI on Windows). Encryption details depend on the platform backend.

### No Plain Text

Credentials are **never** stored in:

- Configuration files
- Log files

Note that values passed on the command line (`--api-secret`, `--totp-secret`) may be recorded in your shell history.

### Session Isolation

Each user account has its own credential store.

## Managing Credentials

### Store Credentials

```bash
# API Key authentication
xplan auth login --api-key <APP_ID> --api-secret <SECRET>

# Basic auth with 2FA (stored only; login not implemented yet)
xplan auth login --username <USER> --totp-secret <TOTP_SECRET>
```

### View Status

```bash
xplan auth status
```

Output shows the App ID truncated to 8 characters:

```
Authentication Status
=====================
Method: API Key
App ID: YOUR_APP...
Status: Configured
```

### Clear Credentials

```bash
xplan auth logout
```

This removes all stored credentials from the keyring.

## Linux Requirements

### GNOME Keyring

Most common on GNOME, Ubuntu, and derivatives:

```bash
# Install (if not present)
sudo apt install gnome-keyring libsecret-1-dev

# Ensure it's running
gnome-keyring-daemon --start
```

### KDE Wallet

For KDE Plasma desktops:

```bash
# Install
sudo apt install kwalletmanager

# Ensure it's running
kwalletd5
```

### Headless/Server

For headless servers without a graphical keyring:

```bash
# Install secret-tool
sudo apt install libsecret-tools

# Create a keyring (one-time setup)
dbus-run-session -- bash
gnome-keyring-daemon --unlock
```

Or skip the keyring and use environment variables (both must be set):

```bash
export XPLAN_API_KEY="your-app-id"
export XPLAN_API_SECRET="your-secret"
xplan client list
```

## Troubleshooting

### "Keyring not available"

**Linux:**
```bash
# Check if gnome-keyring is running
systemctl --user status gnome-keyring-daemon

# Start it
gnome-keyring-daemon --start --components=secrets
```

**macOS:**
Keychain should be available automatically. Check Keychain Access app.

**Windows:**
Check Credential Manager in Control Panel.

### "Authentication required"

Credentials may have been cleared. Re-authenticate:

```bash
xplan auth login --api-key <APP_ID> --api-secret <SECRET>
```

### "Token expired"

Token refresh is not implemented. Re-enter credentials:

```bash
xplan auth logout
xplan auth login --api-key <APP_ID> --api-secret <SECRET>
```

### Viewing Stored Credentials

**Linux (secret-tool):**
```bash
secret-tool search service xplan-cli
```

**macOS (Keychain Access):**
Open Keychain Access app, search for "xplan-cli"

**Windows:**
Open Credential Manager, look under "Generic Credentials"

## Best Practices

### Development

1. Use mock mode for development:
   ```bash
   xplan --mock client list
   ```

2. Use separate credentials for UAT:
   ```bash
   # UAT environment
   xplan config set api.use_uat true
   xplan auth login --api-key <UAT_APP_ID> --api-secret <UAT_SECRET>
   ```

### CI/CD

Use environment variables rather than stored credentials:

```yaml
# GitHub Actions example
env:
  XPLAN_API_KEY: ${{ secrets.XPLAN_API_KEY }}
  XPLAN_API_SECRET: ${{ secrets.XPLAN_API_SECRET }}
```

### Shared Systems

Always logout when done:

```bash
xplan auth logout
```

### Rotation

Regularly rotate API credentials:

1. Generate new credentials in Xplan
2. Update stored credentials:
   ```bash
   xplan auth logout
   xplan auth login --api-key <NEW_KEY> --api-secret <NEW_SECRET>
   ```
3. Revoke old credentials in Xplan
