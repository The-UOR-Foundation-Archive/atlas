# Rust Workspace Template

A GitHub template for Rust projects with workspace support, CI/CD, AI agent guidelines, and pre-configured development tooling.

## Features

- Cargo workspace with `crates/` directory for member crates
- GitHub Actions CI (test, lint, format, security)
- Pre-configured dependencies (tokio, clap, tracing, serde, thiserror, anyhow)
- Git hooks for code quality enforcement
- AI agent guidelines (CLAUDE.md, AGENTS.md)
- Dependabot for automated dependency updates
- cargo-deny for license and vulnerability checking
- Benchmarking with Criterion
- DevContainer support for VS Code

## Quick Start

### Using as a Template

1. Click "Use this template" on GitHub
2. Clone your new repository
3. Run the setup:
   ```bash
   # If you have just installed:
   just setup

   # Or manually:
   git config core.hooksPath .githooks
   ```
4. Update `Cargo.toml` with your project details:
   ```toml
   [workspace.package]
   authors = ["Your Name <you@example.com>"]
   repository = "https://github.com/your-username/your-repo"

   [package]
   name = "your-project-name"
   description = "Your project description"
   ```
5. Update license files with your name and year

### Development Commands

Using [just](https://github.com/casey/just) (recommended):

```bash
just              # Show available commands
just build        # Build the project
just test         # Run tests
just lint         # Run clippy
just fmt          # Format code
just check        # Run all checks (fmt, lint, test)
just doc          # Build and open documentation
just bench        # Run benchmarks
just new-crate foo  # Create a new workspace crate
```

Or using cargo directly:

```bash
cargo build
cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt
cargo bench
```

## Project Structure

```
├── Cargo.toml              # Workspace root configuration
├── src/
│   ├── main.rs             # Binary entry point
│   └── lib.rs              # Library code
├── crates/
│   └── example-crate/      # Example workspace member
├── tests/
│   └── integration.rs      # Integration tests
├── benches/
│   └── benchmark.rs        # Criterion benchmarks
├── docs/                   # Documentation
│   ├── CONTRIBUTING.md     # Contribution guide
│   ├── CHANGELOG.md        # Version history
│   └── SECURITY.md         # Security policy
├── .github/
│   ├── workflows/ci.yml    # GitHub Actions CI
│   ├── dependabot.yml      # Dependency updates
│   ├── ISSUE_TEMPLATE/     # Issue templates
│   └── pull_request_template.md
├── .githooks/
│   └── pre-commit          # Pre-commit checks
├── .devcontainer/          # VS Code DevContainer
├── deny.toml               # cargo-deny config
├── justfile                # Task runner commands
├── rust-toolchain.toml     # Rust version pinning
├── rustfmt.toml            # Formatting config
├── CLAUDE.md               # Claude Code guidelines
├── AGENTS.md               # AI agent guidelines
├── LICENSE-MIT
└── LICENSE-APACHE
```

## CI/CD

GitHub Actions runs on every PR and push to main:

- **Check**: Compile the project
- **Format**: Verify code formatting
- **Clippy**: Lint for common mistakes (zero warnings)
- **Test**: Run tests on Linux, macOS, and Windows
- **Docs**: Build documentation
- **Deny**: Check licenses and vulnerabilities

## Git Hooks

The pre-commit hook automatically:

1. Formats code with `cargo fmt`
2. Runs `cargo clippy` with zero warnings required
3. Runs all tests

To enable:

```bash
git config core.hooksPath .githooks
```

## Creating Workspace Crates

```bash
# Using just
just new-crate my-crate

# Or manually
cargo new crates/my-crate --lib
```

Then update `crates/my-crate/Cargo.toml`:

```toml
[package]
name = "my-crate"
version.workspace = true
edition.workspace = true
authors.workspace = true
license.workspace = true

[dependencies]
# Use workspace dependencies
thiserror = { workspace = true }
```

## AI Agent Guidelines

This template includes guidelines for AI coding assistants:

- **[CLAUDE.md](./CLAUDE.md)** - Detailed development guidelines
- **[AGENTS.md](./AGENTS.md)** - Quick reference for AI agents

Key principles:

- No TODO comments or stub implementations
- All tasks must be tested before completion
- Use derive macros for code generation
- Use thiserror for library errors, anyhow for applications

## Dependencies

Workspace dependencies are defined in the root `Cargo.toml`:

| Dependency | Purpose |
|------------|---------|
| tokio | Async runtime |
| clap | CLI argument parsing |
| tracing | Structured logging |
| tracing-subscriber | Log formatting |
| serde | Serialization |
| thiserror | Library error types |
| anyhow | Application error handling |
| criterion | Benchmarking |

To use in a crate:

```toml
[dependencies]
tokio = { workspace = true }
```

## License

Licensed under either of:

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE))
- MIT license ([LICENSE-MIT](LICENSE-MIT))

at your option.
