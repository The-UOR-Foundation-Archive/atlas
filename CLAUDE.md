# Claude Code Development Guidelines

## Core Principles

### 0. Tasks Are Not Complete Until Tested

**A task is NOT complete until:**

1. The code compiles without errors: `cargo build`
2. All tests pass: `cargo test`
3. Clippy produces no warnings: `cargo clippy`
4. Code is formatted: `cargo fmt --check`

**Never consider work "done" without verifying these pass.**

### 1. No Incomplete Code

**Never leave incomplete implementations:**

- No `TODO` comments
- No `FIXME` markers
- No `unimplemented!()` or `todo!()` macros in production code
- No placeholder functions or stub implementations
- No commented-out code blocks

**If you cannot implement something properly, ask the user first.**

### 2. No Half-Implementations or Shortcuts

**Every implementation must be complete and correct:**

- Handle ALL valid inputs, not just the common case
- Support all applicable data types
- Implement the full algorithm, not a simplified version
- Include comprehensive error handling
- Test edge cases, not just the happy path

**Complexity is not an excuse for shortcuts.**

### 3. No Hardcoding

**Never hardcode values that should be computed or configured:**

- Use configuration structs for adjustable values
- Derive behavior from input data
- Parameterize logic that might vary

### 4. Best-Practice Rust

Follow idiomatic Rust patterns:

```rust
// Use #[must_use] for functions returning values that shouldn't be ignored
#[must_use]
pub fn compute_value() -> i32 { ... }

// Prefer const fn where possible
pub const fn add(a: u64, b: u64) -> u64 { a + b }

// Use saturating/checked arithmetic to prevent overflow
let result = value.saturating_add(other);

// Implement standard traits
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Config { ... }

// Use builder patterns for complex configuration
let config = Config::new()
    .with_verbose(true)
    .with_timeout(Duration::from_secs(30));

// Prefer &str over String in parameters when ownership isn't needed
pub fn process(input: &str) -> Result<()> { ... }
```

### 5. Prefer Macros for Code Generation

**Use derive macros to reduce boilerplate:**

```rust
// Derive common traits
#[derive(Debug, Clone, Default, PartialEq, Eq, Hash)]
pub struct Config { ... }

// Use thiserror for error types
use thiserror::Error;

#[derive(Error, Debug)]
pub enum Error {
    #[error("invalid input: {0}")]
    InvalidInput(String),

    #[error("operation failed: {0}")]
    OperationFailed(String),

    #[error(transparent)]
    Io(#[from] std::io::Error),
}

// Use serde for serialization
use serde::{Serialize, Deserialize};

#[derive(Serialize, Deserialize)]
pub struct Data { ... }

// Use clap derive for CLI
use clap::Parser;

#[derive(Parser)]
struct Cli { ... }
```

**Create declarative macros for repetitive patterns:**

```rust
/// Macro to implement From for multiple error types
macro_rules! impl_from_error {
    ($($error:ty => $variant:ident),* $(,)?) => {
        $(
            impl From<$error> for Error {
                fn from(err: $error) -> Self {
                    Error::$variant(err)
                }
            }
        )*
    };
}

/// Macro to generate test cases
macro_rules! test_cases {
    ($name:ident: $($input:expr => $expected:expr),* $(,)?) => {
        #[test]
        fn $name() {
            $(
                assert_eq!(process($input), $expected);
            )*
        }
    };
}
```

### 6. Error Handling

- Use `thiserror` for library error types
- Use `anyhow` for application error handling
- Provide meaningful error messages with context
- Use `?` operator for error propagation
- Never use `.unwrap()` in production code

```rust
// Library code - use thiserror
#[derive(Error, Debug)]
pub enum Error {
    #[error("failed to parse config at line {line}: {message}")]
    ConfigParse { line: usize, message: String },

    #[error(transparent)]
    Io(#[from] std::io::Error),
}

// Application code - use anyhow with context
use anyhow::{Context, Result};

fn main() -> Result<()> {
    let config = load_config()
        .context("failed to load configuration")?;

    process(&config)
        .with_context(|| format!("failed to process with config: {:?}", config))?;

    Ok(())
}
```

### 7. Testing Requirements

**Every public function must have tests:**

```rust
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_function_normal_case() {
        assert_eq!(add(2, 3), 5);
    }

    #[test]
    fn test_function_edge_cases() {
        assert_eq!(add(0, 0), 0);
        assert_eq!(add(u64::MAX, 0), u64::MAX);
    }

    #[test]
    fn test_function_error_cases() {
        let result = parse_config("invalid");
        assert!(result.is_err());
    }
}
```

**Include doc tests for public APIs:**

```rust
/// Adds two numbers together.
///
/// # Examples
///
/// ```
/// use my_crate::add;
/// assert_eq!(add(2, 3), 5);
/// ```
///
/// # Panics
///
/// This function does not panic (uses saturating arithmetic).
#[must_use]
pub const fn add(a: u64, b: u64) -> u64 {
    a.saturating_add(b)
}
```

### 8. Documentation

- All public items must have doc comments (`///`)
- Use `//!` for module-level documentation
- Include examples in doc comments
- Document panics, errors, and safety requirements
- **Place all documentation files in the `docs/` directory**

```rust
//! # My Crate
//!
//! This crate provides utilities for processing data.
//!
//! ## Example
//!
//! ```
//! use my_crate::Config;
//!
//! let config = Config::new().with_verbose(true);
//! ```

/// Configuration for the processor.
///
/// # Examples
///
/// ```
/// use my_crate::Config;
///
/// let config = Config::default();
/// assert!(!config.verbose);
/// ```
#[derive(Debug, Clone, Default)]
pub struct Config {
    /// Enable verbose output.
    pub verbose: bool,
}
```

## Project Structure

```
├── Cargo.toml           # Workspace root
├── src/
│   ├── main.rs          # Binary entry point
│   └── lib.rs           # Library root
├── crates/
│   ├── crate-a/         # Workspace member
│   │   ├── Cargo.toml
│   │   └── src/
│   │       └── lib.rs
│   └── crate-b/         # Workspace member
│       ├── Cargo.toml
│       └── src/
│           └── lib.rs
├── docs/                # Documentation files
│   ├── CONTRIBUTING.md
│   ├── CHANGELOG.md
│   └── SECURITY.md
├── hologram-backend/    # IGNORE: Devcontainer-only (git submodule)
└── tests/
    └── integration.rs   # Integration tests
```

**IMPORTANT:** The `hologram-backend/` directory is a git submodule used only in the devcontainer environment for development purposes. It should NOT be included in CI/CD workflows, builds, tests, or any production artifacts. Always ignore this directory when working on the main atlas workspace.

## Documentation Location

**Manual documentation files must be placed in the `docs/` directory:**

- `docs/CONTRIBUTING.md` - Contribution guidelines
- `docs/CHANGELOG.md` - Version history
- `docs/SECURITY.md` - Security policy
- Additional manual documentation as needed

**Auto-generated documentation must be placed in the `tasks/` directory:**

- `tasks/generated-docs/` - All auto-generated documentation
- `tasks/openapi.json` - Auto-generated OpenAPI specs
- `tasks/analysis/` - Code analysis reports
- `tasks/plans/` - Implementation plans
- Any other programmatically generated content

**Exceptions (kept in root):**
- `README.md` - Project overview (GitHub convention)
- `CLAUDE.md` - AI agent guidelines
- `AGENTS.md` - AI agent quick reference
- `LICENSE-*` - License files

## Workspace Configuration

**Define shared dependencies in workspace root:**

```toml
[workspace]
resolver = "2"
members = ["crates/*"]

[workspace.package]
version = "0.1.0"
edition = "2021"

[workspace.dependencies]
tokio = { version = "1.39", features = ["full"] }
serde = { version = "1.0", features = ["derive"] }
thiserror = "2.0"
anyhow = "1.0"
```

**In member crates, use workspace inheritance:**

```toml
[package]
name = "my-crate"
version.workspace = true
edition.workspace = true

[dependencies]
tokio = { workspace = true }
serde = { workspace = true }
```

## Creating New Workspace Crates

1. Create the crate: `cargo new crates/crate-name --lib`
2. Update `crates/crate-name/Cargo.toml`:
   ```toml
   [package]
   name = "crate-name"
   version.workspace = true
   edition.workspace = true

   [dependencies]
   # Use workspace dependencies
   ```
3. Export public API through `lib.rs`
4. Add comprehensive tests

## Code Quality Commands

Run before committing:

```bash
cargo fmt --all              # Format all code
cargo clippy --all-targets   # Lint for common mistakes
cargo test --all             # Run all tests
cargo doc --no-deps          # Build documentation
```

## Performance Considerations

- Profile before optimizing
- Prefer algorithms with better complexity over micro-optimizations
- Use appropriate data structures (Vec vs HashMap vs BTreeMap)
- Consider memory allocation patterns
- Use `#[inline]` sparingly and measure impact

## Security

- Validate all external inputs
- Use constant-time comparisons for sensitive data
- Avoid unsafe code unless absolutely necessary
- If using unsafe, document safety invariants thoroughly
