# Contributing

Thank you for your interest in contributing to xplan-cli! This guide will help you get started.

## Code of Conduct

Please be respectful and constructive in all interactions. We're building something together.

## Getting Started

### Prerequisites

- A recent stable Rust toolchain
- Git
- An IDE with Rust support (VS Code with rust-analyzer recommended)

### Development Setup

1. **Fork the repository**

   Click the "Fork" button on GitHub.

2. **Clone your fork**

   ```bash
   git clone https://github.com/YOUR_USERNAME/xplan-cli
   cd xplan-cli
   ```

3. **Add upstream remote**

   ```bash
   git remote add upstream https://github.com/dipankar/xplan-cli
   ```

4. **Build the project**

   ```bash
   cargo build
   ```

5. **Run tests**

   ```bash
   cargo test
   ```

## Making Changes

### Branch Naming

Use descriptive branch names:

- `feature/add-new-command` - New features
- `fix/auth-token-refresh` - Bug fixes
- `docs/update-readme` - Documentation
- `refactor/simplify-api-client` - Code improvements

### Development Workflow

1. **Create a branch**

   ```bash
   git checkout -b feature/your-feature
   ```

2. **Make your changes**

   - Write code
   - Add tests
   - Update documentation if needed

3. **Run checks**

   ```bash
   # Format code
   cargo fmt

   # Run linter
   cargo clippy

   # Run tests
   cargo test

   # Build in release mode
   cargo build --release
   ```

4. **Commit your changes**

   ```bash
   git add .
   git commit -m "Add feature: description of changes"
   ```

5. **Push to your fork**

   ```bash
   git push origin feature/your-feature
   ```

6. **Open a Pull Request**

   Go to GitHub and create a PR from your branch.

## Code Style

### Formatting

Use `cargo fmt` to format code:

```bash
cargo fmt
```

### Linting

Use `cargo clippy` for linting:

```bash
cargo clippy -- -D warnings
```

### Documentation

- Add doc comments to public items
- Use `///` for item documentation
- Use `//!` for module documentation

```rust
/// Searches for clients matching the given query.
///
/// # Arguments
///
/// * `query` - The search query string
/// * `limit` - Maximum number of results
///
/// # Returns
///
/// A vector of matching clients
pub fn search_clients(query: &str, limit: usize) -> Vec<Client> {
    // ...
}
```

## Testing

### Running Tests

```bash
# All tests
cargo test

# Specific test
cargo test test_name

# With output
cargo test -- --nocapture
```

### Writing Tests

Place tests in the same file using `#[cfg(test)]`:

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_feature() {
        // Arrange
        let input = "test";

        // Act
        let result = some_function(input);

        // Assert
        assert_eq!(result, "expected");
    }
}
```

### Integration Tests

Place integration tests in `tests/` directory:

```rust
// tests/integration_test.rs
use assert_cmd::Command;

#[test]
fn test_cli_help() {
    let mut cmd = Command::cargo_bin("xplan").unwrap();
    cmd.arg("--help")
        .assert()
        .success()
        .stdout(predicates::str::contains("xplan-cli"));
}
```

## Pull Request Guidelines

### Before Submitting

- [ ] Code compiles without warnings
- [ ] All tests pass
- [ ] Code is formatted with `cargo fmt`
- [ ] No clippy warnings
- [ ] Documentation updated if needed
- [ ] Commit messages are clear

### PR Description

Include:

- What changes were made
- Why the changes were needed
- How to test the changes
- Any breaking changes

### Example PR Template

```markdown
## Description

Brief description of changes.

## Type of Change

- [ ] Bug fix
- [ ] New feature
- [ ] Breaking change
- [ ] Documentation

## Testing

How to test these changes:

1. Step 1
2. Step 2

## Checklist

- [ ] Tests pass
- [ ] Code formatted
- [ ] Documentation updated
```

## Architecture Overview

### Directory Structure

```
src/
├── main.rs           # Entry point, CLI setup
├── lib.rs            # Library exports
├── api/              # Xplan API client
│   ├── client.rs     # HTTP client
│   ├── auth.rs       # Authentication
│   ├── endpoints/    # API endpoints
│   └── models/       # Data models
├── cli/              # CLI commands
│   ├── commands/     # Command implementations
│   └── output.rs     # Output formatting
├── config/           # Configuration
├── mcp/              # MCP server
└── reports/          # Report generation
```

### Key Components

- **API Client** (`src/api/`): Handles all Xplan API communication
- **CLI** (`src/cli/`): Command definitions and argument parsing
- **MCP Server** (`src/mcp/`): Model Context Protocol implementation
- **Config** (`src/config/`): Settings and credential management

## Adding a New Command

1. **Create command file** in `src/cli/commands/`

   ```rust
   // src/cli/commands/new_command.rs
   use clap::{Args, Subcommand};

   #[derive(Debug, Args)]
   pub struct NewCommand {
       #[command(subcommand)]
       pub command: NewCommands,
   }

   #[derive(Debug, Subcommand)]
   pub enum NewCommands {
       List(ListArgs),
       Get(GetArgs),
   }
   ```

2. **Add to mod.rs**

   ```rust
   // src/cli/commands/mod.rs
   pub mod new_command;
   ```

3. **Register in main.rs**

   ```rust
   // src/main.rs
   #[derive(Debug, Subcommand)]
   enum Commands {
       // ...existing commands...
       NewCommand(NewCommand),
   }
   ```

4. **Implement handler**

5. **Add tests**

6. **Update documentation**

## Questions?

- Open an issue for bugs or feature requests
- Start a discussion for questions
- Check existing issues before creating new ones

## License

By contributing, you agree that your contributions will be licensed under the MIT License.
