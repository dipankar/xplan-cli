# Authentication

Reference for how xplan-cli authenticates to the Xplan API, as currently implemented.

## Overview

| Method | Status |
|--------|--------|
| **API Key** (App ID + App Secret) | Implemented |
| **Basic Auth** (username, optional TOTP 2FA secret) | Incomplete: values are stored, but no login/session is performed yet |
| **OAuth 2.0** | Not implemented (`--oauth` prints a notice) |

!!! note
    The request headers below reflect what the code sends today. They have not been checked against IRESS documentation here; consult your Xplan API documentation for the authentication scheme your instance expects.

## API Key Authentication

### Setup

```bash
xplan auth login --api-key <APP_ID> --api-secret <SECRET>
```

### How It Works

1. The App ID and App Secret are stored in the OS keyring.
2. Every API request sends them as headers. No token exchange or caching takes place.

### Request Headers

```
X-App-ID: <app_id>
X-App-Secret: <app_secret>
```

## Basic Authentication (incomplete)

```bash
xplan auth login --username <USER> --totp-secret <TOTP_SECRET>
```

The username and optional TOTP secret are saved to the keyring. The CLI does not yet prompt for a password or obtain an access token, so requests made with basic auth configured fail with "Authentication required". A TOTP code generator (SHA-1, 6 digits, 30-second step) exists in the code but is not yet wired into a login flow.

## OAuth 2.0 (not implemented)

```bash
xplan auth login --oauth
```

Prints a notice and exits. The credential store has fields for access token, refresh token and expiry, and the request layer can send a Bearer token if one is present, but nothing obtains or refreshes tokens yet.

## Status

```bash
xplan auth status
```

Example output for API key auth:

```
Authentication Status
=====================
Method: API Key
App ID: YOUR_APP...
Status: Configured
```

The App ID is truncated to its first 8 characters. In mock mode (`--mock`) the status reports "Mock (no authentication required)".

## Credential Storage

| Platform | Backend |
|----------|---------|
| Linux | Secret Service via libsecret (GNOME Keyring, KDE Wallet) |
| macOS | Keychain |
| Windows | Windows Credential Manager |

Credentials are stored as a single JSON entry (service `xplan-cli`, account `credentials`) with these fields:

```json
{
  "app_id": "...",
  "app_secret": "...",
  "access_token": null,
  "refresh_token": null,
  "expires_at": null,
  "username": null,
  "totp_secret": null,
  "auth_method": "apikey"
}
```

`xplan auth logout` deletes the entry.

If both `XPLAN_API_KEY` and `XPLAN_API_SECRET` are set, they are used instead of the keyring (useful for CI). Otherwise credentials come from the keyring.

`Credentials` debug output redacts secrets and tokens.

## Troubleshooting

### "Authentication required"

No usable credentials are stored. Run:

```bash
xplan auth login --api-key <APP_ID> --api-secret <SECRET>
```

### "Invalid credentials" or "Token expired"

Re-enter the credentials:

```bash
xplan auth logout
xplan auth login --api-key <APP_ID> --api-secret <SECRET>
```
