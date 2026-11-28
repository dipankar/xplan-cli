# Installation

This guide covers all installation methods for xplan-cli.

## From Crates.io (Recommended)

The easiest way to install xplan-cli is via Cargo:

```bash
cargo install xplan-cli
```

This will download, compile, and install the `xplan` binary to `~/.cargo/bin/`.

## From Source

For the latest development version or to contribute:

```bash
# Clone the repository
git clone https://github.com/dipankar/xplan-cli
cd xplan-cli

# Build release binary
cargo build --release

# Binary is at target/release/xplan
./target/release/xplan --version
```

### Install from Local Build

```bash
cargo install --path .
```

## Platform-Specific Notes

### Linux

xplan-cli uses `libsecret` for secure credential storage. Install the required packages:

=== "Debian/Ubuntu"

    ```bash
    sudo apt install libsecret-1-dev
    ```

=== "Fedora"

    ```bash
    sudo dnf install libsecret-devel
    ```

=== "Arch Linux"

    ```bash
    sudo pacman -S libsecret
    ```

### macOS

No additional dependencies required. xplan-cli uses the native Keychain.

### Windows

No additional dependencies required. xplan-cli uses Windows Credential Manager.

## Verifying Installation

After installation, verify xplan-cli is working:

```bash
xplan --version
```

Expected output:
```
xplan 0.1.0
```

## Shell Completions

Generate shell completions for your shell:

=== "Bash"

    ```bash
    xplan completions bash > /etc/bash_completion.d/xplan
    # Or for user-local installation:
    xplan completions bash > ~/.local/share/bash-completion/completions/xplan
    ```

=== "Zsh"

    ```bash
    xplan completions zsh > ~/.zfunc/_xplan
    # Add to ~/.zshrc: fpath=(~/.zfunc $fpath)
    ```

=== "Fish"

    ```bash
    xplan completions fish > ~/.config/fish/completions/xplan.fish
    ```

=== "PowerShell"

    ```powershell
    xplan completions powershell > $HOME\Documents\PowerShell\Modules\xplan\xplan.psm1
    ```

## Updating

To update to the latest version:

```bash
cargo install xplan-cli --force
```

## Uninstalling

```bash
cargo uninstall xplan-cli
```

To also remove configuration and credentials:

```bash
# Linux/macOS
rm -rf ~/.config/xplan-cli

# Windows
rmdir /s %APPDATA%\xplan-cli
```

!!! warning "Credentials"
    Credentials stored in the OS keyring are not automatically removed. Use `xplan auth logout` before uninstalling to clear stored credentials.
