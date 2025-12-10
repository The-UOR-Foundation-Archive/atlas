# Contributing

Thank you for your interest in contributing!

## Getting Started

1. Fork the repository
2. Clone your fork:
   ```bash
   git clone https://github.com/your-username/your-fork.git
   cd your-fork
   ```
3. Set up git hooks:
   ```bash
   git config core.hooksPath .githooks
   ```
4. Create a branch:
   ```bash
   git checkout -b feature/your-feature
   ```

## Development

### Prerequisites

- Rust (see `rust-toolchain.toml` for version)
- Git

### Building

```bash
cargo build
```

### Testing

```bash
cargo test
```

### Linting

```bash
cargo clippy --all-targets -- -D warnings
```

### Formatting

```bash
cargo fmt
```

## Pull Request Process

1. Ensure all tests pass
2. Ensure clippy produces no warnings
3. Ensure code is formatted with `cargo fmt`
4. Update documentation if needed
5. Create a pull request with a clear description

## Code Guidelines

Please follow the guidelines in [CLAUDE.md](./CLAUDE.md):

- No TODO comments or stub implementations
- All public functions must have tests
- Use derive macros for code generation
- Use `thiserror` for library errors
- Use `anyhow` for application errors

## Commit Messages

Use clear, descriptive commit messages:

```
feat: add new feature
fix: resolve bug in parser
docs: update README
test: add tests for module
refactor: simplify error handling
```

## Questions?

Open an issue for any questions or concerns.
