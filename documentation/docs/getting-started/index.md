# Getting Started

Welcome to xplan-cli! This section will help you install, configure, and start using the CLI.

## Prerequisites

Before you begin, ensure you have:

- **IRESS Xplan API credentials** (API Key + Secret or username/password)
- **Rust toolchain** (if building from source) - [Install Rust](https://rustup.rs/)
- **OS keyring support** for secure credential storage

## Installation Options

=== "Cargo (from GitHub)"

    ```bash
    cargo install --git https://github.com/dipankar/xplan-cli
    ```

=== "From Source"

    ```bash
    git clone https://github.com/dipankar/xplan-cli
    cd xplan-cli
    cargo build --release
    ```

## Next Steps

1. [Installation](installation.md) - Detailed installation instructions
2. [Quick Start](quick-start.md) - Get running in 5 minutes
3. [First Steps](first-steps.md) - Explore core functionality

## Platform Support

| Platform | Keyring Backend | Status |
|----------|-----------------|--------|
| Linux | libsecret (GNOME Keyring, KDE Wallet) | Supported |
| macOS | Keychain | Supported |
| Windows | Windows Credential Manager | Supported |
