# Authentication

Detailed reference for xplan-cli authentication methods.

## Overview

xplan-cli supports three authentication methods:

1. **API Key** - Application credentials (recommended)
2. **Basic Auth** - Username/password with optional 2FA
3. **OAuth 2.0** - User authorization flow

## API Key Authentication

The recommended method for production and automated use.

### Setup

```bash
xplan auth login --api-key <APP_ID> --api-secret <SECRET>
```

### How It Works

1. App credentials are stored securely in OS keyring
2. On each request, credentials are used to obtain an access token
3. Access tokens are cached until expiry
4. Tokens are automatically refreshed when needed

### Token Lifecycle

```
┌─────────────┐     ┌─────────────┐     ┌─────────────┐
│ Store Creds │────▶│ Get Token   │────▶│ Make Request│
└─────────────┘     └─────────────┘     └─────────────┘
                           │                    │
                           │                    ▼
                    ┌──────┴──────┐     ┌─────────────┐
                    │Token Expired│◀────│ 401 Response│
                    └──────┬──────┘     └─────────────┘
                           │
                           ▼
                    ┌─────────────┐
                    │Refresh Token│
                    └─────────────┘
```

### Request Header

```
Authorization: Bearer <access_token>
X-App-Id: <app_id>
```

## Basic Authentication

Username/password authentication for interactive use.

### Without 2FA

```bash
xplan auth login --username <USER>
# Password prompted securely
```

### With 2FA (TOTP)

```bash
xplan auth login --username <USER> --totp-secret <TOTP_SECRET>
```

### How TOTP Works

1. TOTP secret is stored in keyring
2. On each authentication, a 6-digit code is generated
3. Code changes every 30 seconds
4. Code is included with the authentication request

### Finding Your TOTP Secret

The TOTP secret is the base32-encoded key from your authenticator app setup:

- Look for "Manual entry" or "Can't scan QR code?" option
- It's typically 16-32 characters like `JBSWY3DPEHPK3PXP`

### Request Flow

```
┌────────────┐     ┌────────────┐     ┌────────────┐
│  Username  │────▶│  Password  │────▶│ TOTP Code  │
└────────────┘     └────────────┘     └────────────┘
                                            │
                                            ▼
                                     ┌────────────┐
                                     │  Session   │
                                     └────────────┘
```

## OAuth 2.0

User-authorized access using the OAuth 2.0 flow.

### Setup

```bash
xplan auth login --oauth
```

### Flow

1. CLI opens browser for authorization
2. User logs in and authorizes the application
3. Authorization server redirects with code
4. CLI exchanges code for access/refresh tokens
5. Tokens stored in keyring

### OAuth Configuration

OAuth requires configuration in Xplan:

- **Redirect URI**: `http://localhost:8080/callback`
- **Scopes**: Read, Write access as needed

### Token Storage

```json
{
  "access_token": "eyJ...",
  "refresh_token": "dGhp...",
  "expires_at": "2024-03-15T14:30:00Z",
  "token_type": "Bearer"
}
```

## Token Management

### Viewing Status

```bash
xplan auth status
```

**Output:**

```
Authentication Status
---------------------
Method:  API Key
App ID:  YOUR_A****
Status:  Authenticated
Expires: 2024-03-15 14:30:00 (in 2 hours)
```

### Token Refresh

Tokens are automatically refreshed when:

- Token is expired or about to expire (< 5 minutes)
- A 401 response is received

### Manual Refresh

Force re-authentication:

```bash
xplan auth logout
xplan auth login --api-key <APP_ID> --api-secret <SECRET>
```

## Credential Storage

### Storage Location

| Platform | Backend |
|----------|---------|
| Linux | libsecret (GNOME Keyring, KDE Wallet) |
| macOS | Keychain |
| Windows | Windows Credential Manager |

### Stored Fields

```json
{
  "method": "api_key",
  "app_id": "...",
  "app_secret": "...",
  "access_token": "...",
  "refresh_token": "...",
  "expires_at": "...",
  "username": "...",
  "totp_secret": "..."
}
```

### Security

- Credentials encrypted at rest by OS keyring
- Never logged or written to files
- Cleared completely on logout

## Environment Variable Auth

For CI/CD and automation:

```bash
export XPLAN_API_KEY="your-app-id"
export XPLAN_API_SECRET="your-secret"
xplan client list
```

!!! warning
    Environment variables are less secure than keyring storage. Use for CI/CD only.

## Priority Order

Authentication methods are checked in order:

1. Environment variables (`XPLAN_API_KEY`, `XPLAN_API_SECRET`)
2. Stored credentials in keyring

## Troubleshooting

### "Authentication required"

No credentials stored. Run:

```bash
xplan auth login --api-key <APP_ID> --api-secret <SECRET>
```

### "Invalid credentials"

Credentials may be incorrect or expired. Re-authenticate:

```bash
xplan auth logout
xplan auth login --api-key <APP_ID> --api-secret <SECRET>
```

### "Token expired"

Tokens should auto-refresh. If issues persist:

```bash
xplan auth logout
xplan auth login --api-key <APP_ID> --api-secret <SECRET>
```

### "2FA code invalid"

TOTP codes are time-sensitive. Ensure:

1. System clock is accurate
2. TOTP secret is correct
3. Try again (codes change every 30 seconds)
