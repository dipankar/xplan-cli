# auth

Manage authentication to IRESS Xplan API.

## Overview

The `auth` command handles authentication configuration and status. Credentials are stored securely in your operating system's keyring.

## Subcommands

### login

Configure and store authentication credentials.

```bash
xplan auth login [OPTIONS]
```

**Options:**

| Option | Description |
|--------|-------------|
| `--api-key <KEY>` | API Key (App ID) |
| `--api-secret <SECRET>` | API Secret |
| `--username <USER>` | Username for basic authentication |
| `--totp-secret <SECRET>` | TOTP secret for 2FA |
| `--oauth` | OAuth flow (not implemented yet; prints a notice) |

**Examples:**

=== "API Key Authentication"

    ```bash
    xplan auth login --api-key YOUR_APP_ID --api-secret YOUR_SECRET
    ```

=== "Basic Auth + 2FA (stored only)"

    ```bash
    xplan auth login --username john.doe --totp-secret <TOTP_SECRET>
    ```

!!! warning "Basic auth is incomplete"
    `--username` and `--totp-secret` are saved to the keyring, but the CLI does not yet prompt for a password or obtain a session with them. Use API key authentication.

### logout

Clear stored credentials and logout.

```bash
xplan auth logout
```

This removes all stored credentials from the OS keyring.

### status

Display current authentication status.

```bash
xplan auth status
```

**Example Output:**

```
Authentication Status
=====================
Method: API Key
App ID: YOUR_APP...
Status: Configured
```

## Authentication Methods

### API Key Authentication

The recommended method for production use. Requires:

- **App ID**: Your Xplan API application ID
- **App Secret**: Your Xplan API application secret

```bash
xplan auth login --api-key <APP_ID> --api-secret <APP_SECRET>
```

### Basic Authentication (incomplete)

Username and TOTP secret can be stored, but logging in with them is not implemented yet:

```bash
# Without 2FA
xplan auth login --username <USER>

# With 2FA (TOTP)
xplan auth login --username <USER> --totp-secret <SECRET>
```

### OAuth 2.0

```bash
xplan auth login --oauth
```

!!! note "Not implemented"
    The OAuth flow is not implemented yet. The command prints a notice and exits; use API key authentication instead.

## Credential Storage

Credentials are stored securely using OS-native keyrings:

| Platform | Backend |
|----------|---------|
| Linux | libsecret (GNOME Keyring, KDE Wallet) |
| macOS | Keychain |
| Windows | Windows Credential Manager |

Stored data includes:

- App ID and Secret (API Key auth)
- Access and refresh tokens (reserved for OAuth, not yet used)
- Token expiry timestamps
- Username (Basic auth)
- TOTP secret (2FA)

## Security Best Practices

1. **Use API Keys** for automated/scripted access
2. **Logout** when done on shared systems: `xplan auth logout`
3. **Never commit** credentials to version control

## Environment Variables

For CI and headless servers, set both `XPLAN_API_KEY` and `XPLAN_API_SECRET`; they take precedence over the keyring:

```bash
export XPLAN_API_KEY="your-app-id"
export XPLAN_API_SECRET="your-secret"
xplan client list
```

## Troubleshooting

### "Authentication required"

Run `xplan auth login` to configure credentials.

### "Token expired"

Token refresh is not implemented. Run `xplan auth logout` then `xplan auth login`.

### "Keyring not available"

Ensure your OS keyring service is running:

=== "Linux"

    ```bash
    # GNOME Keyring
    systemctl --user status gnome-keyring-daemon
    ```

=== "macOS"

    Keychain should be available automatically.

=== "Windows"

    Check Credential Manager is accessible via Control Panel.
