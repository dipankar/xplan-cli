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
| `--oauth` | Use OAuth flow |

**Examples:**

=== "API Key Authentication"

    ```bash
    xplan auth login --api-key YOUR_APP_ID --api-secret YOUR_SECRET
    ```

=== "Basic Auth + 2FA"

    ```bash
    xplan auth login --username john.doe --totp-secret JBSWY3DPEHPK3PXP
    ```

=== "Basic Auth (Interactive)"

    ```bash
    xplan auth login --username john.doe
    # Password will be prompted
    ```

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
---------------------
Method:  API Key
App ID:  YOUR_A****
Status:  Authenticated
Expires: 2024-03-15 14:30:00
```

## Authentication Methods

### API Key Authentication

The recommended method for production use. Requires:

- **App ID**: Your Xplan API application ID
- **App Secret**: Your Xplan API application secret

```bash
xplan auth login --api-key <APP_ID> --api-secret <APP_SECRET>
```

### Basic Authentication

Username/password authentication with optional 2FA support:

```bash
# Without 2FA
xplan auth login --username <USER>

# With 2FA (TOTP)
xplan auth login --username <USER> --totp-secret <SECRET>
```

### OAuth 2.0

OAuth flow for user authorization:

```bash
xplan auth login --oauth
```

!!! note "OAuth Implementation"
    OAuth flow opens a browser for authorization and listens for the callback.

## Credential Storage

Credentials are stored securely using OS-native keyrings:

| Platform | Backend |
|----------|---------|
| Linux | libsecret (GNOME Keyring, KDE Wallet) |
| macOS | Keychain |
| Windows | Windows Credential Manager |

Stored data includes:

- App ID and Secret (API Key auth)
- Access and refresh tokens (OAuth)
- Token expiry timestamps
- Username (Basic auth)
- TOTP secret (2FA)

## Security Best Practices

1. **Use API Keys** for automated/scripted access
2. **Use 2FA** when using basic authentication
3. **Logout** when done on shared systems: `xplan auth logout`
4. **Never commit** credentials to version control
5. **Use environment variables** for CI/CD pipelines

## Environment Variables

You can also provide credentials via environment variables:

```bash
export XPLAN_API_KEY="your-app-id"
export XPLAN_API_SECRET="your-secret"
xplan client list
```

## Troubleshooting

### "Authentication required"

Run `xplan auth login` to configure credentials.

### "Token expired"

Tokens are automatically refreshed. If issues persist, run `xplan auth logout` then `xplan auth login`.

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
