# AI Agent Guidelines

This document provides guidelines for AI agents (Claude, GPT, Copilot, etc.) working on this codebase.

## Quick Reference

| Principle | Rule |
|-----------|------|
| Completeness | No TODOs, stubs, or placeholders |
| Testing | Every public function needs tests |
| Macros | Prefer derive macros for code generation |
| Errors | Use `thiserror` for libs, `anyhow` for apps |
| Documentation | All public items need doc comments |
| Doc Files | Place documentation in `docs/` directory |

## Mandatory Rules

### 0. Tasks Are Not Complete Until Tested

**A task is NOT complete until:**

1. The code compiles without errors (`cargo build`)
2. All tests pass (`cargo test`)
3. Clippy produces no warnings (`cargo clippy`)
4. Code is formatted (`cargo fmt --check`)

**Never mark a task as "done" without running these checks.**

### 1. Complete Implementations Only

**DO NOT leave any of the following:**

```rust
// FORBIDDEN
todo!()
unimplemented!()
// TODO: implement this
// FIXME: handle edge case
panic!("not implemented")
```

**If implementation is unclear, ask the user rather than leaving stubs.**

### 2. Use Macros for Code Generation

**Prefer derive macros:**

```rust
// Error types
#[derive(thiserror::Error, Debug)]
pub enum Error {
    #[error("failed: {0}")]
    Failed(String),
}

// Data structures
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Config { /* ... */ }

// Serialization
#[derive(serde::Serialize, serde::Deserialize)]
pub struct Data { /* ... */ }

// CLI
#[derive(clap::Parser)]
struct Args { /* ... */ }
```

**Create macros for repetitive patterns:**

```rust
macro_rules! impl_trait_for_types {
    ($trait:ident for $($type:ty),+ $(,)?) => {
        $(
            impl $trait for $type {
                // implementation
            }
        )+
    };
}
```

### 3. Testing Requirements

```rust
#[cfg(test)]
mod tests {
    use super::*;

    // Test normal operation
    #[test]
    fn test_feature_works() { /* ... */ }

    // Test edge cases
    #[test]
    fn test_feature_edge_cases() { /* ... */ }

    // Test error conditions
    #[test]
    fn test_feature_errors() { /* ... */ }
}
```

### 4. Error Handling Pattern

```rust
// In library crates
use thiserror::Error;

#[derive(Error, Debug)]
pub enum Error {
    #[error("invalid input: {0}")]
    InvalidInput(String),

    #[error(transparent)]
    Io(#[from] std::io::Error),
}

pub type Result<T> = std::result::Result<T, Error>;

// In application code
use anyhow::{Context, Result};

fn main() -> Result<()> {
    do_thing().context("failed to do thing")?;
    Ok(())
}
```

### 5. Code Quality Checklist

Before completing any task, verify:

- [ ] No `TODO`, `FIXME`, `unimplemented!()`, or `todo!()`
- [ ] All public functions have doc comments
- [ ] All public functions have tests
- [ ] Error handling uses `thiserror`/`anyhow`
- [ ] Derive macros used where applicable
- [ ] `cargo fmt` produces no changes
- [ ] `cargo clippy` produces no warnings
- [ ] `cargo test` passes

## Project-Specific Conventions

### Workspace Structure

```
├── Cargo.toml          # Workspace root with [workspace.dependencies]
├── src/                # Main crate
│   ├── main.rs
│   └── lib.rs
├── crates/             # Workspace members
│   └── */
│       ├── Cargo.toml  # Uses workspace = true inheritance
│       └── src/
│           └── lib.rs
├── docs/               # Documentation files
│   ├── CONTRIBUTING.md
│   ├── CHANGELOG.md
│   └── SECURITY.md
└── hologram-backend/   # IGNORE: Devcontainer-only (git submodule)
```

**⚠️ IMPORTANT:** The `hologram-backend/` directory is a git submodule used exclusively in the devcontainer for development. **DO NOT** include it in:
- CI/CD workflows
- Build scripts
- Test suites
- Production deployments
- Any commits or changes

Always work only with the atlas workspace (root `Cargo.toml` and `crates/` directory).

### Documentation Location

**All documentation files go in `docs/`:**
- `docs/CONTRIBUTING.md` - Contribution guidelines
- `docs/CHANGELOG.md` - Version history
- `docs/SECURITY.md` - Security policy

**Exceptions (root directory):**
- `README.md`, `CLAUDE.md`, `AGENTS.md`, `LICENSE-*`

### Adding Dependencies

1. Add to `[workspace.dependencies]` in root `Cargo.toml`
2. Reference with `{ workspace = true }` in crate's `Cargo.toml`

### Creating New Crates

```bash
cargo new crates/my-crate --lib
```

Then update `crates/my-crate/Cargo.toml`:

```toml
[package]
name = "my-crate"
version.workspace = true
edition.workspace = true

[dependencies]
# Use workspace dependencies
```

## Common Patterns

### Builder Pattern

```rust
#[derive(Debug, Clone, Default)]
pub struct Config {
    verbose: bool,
    timeout: Duration,
}

impl Config {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    #[must_use]
    pub fn with_verbose(mut self, verbose: bool) -> Self {
        self.verbose = verbose;
        self
    }

    #[must_use]
    pub fn with_timeout(mut self, timeout: Duration) -> Self {
        self.timeout = timeout;
        self
    }
}
```

### Result Type Alias

```rust
pub type Result<T> = std::result::Result<T, Error>;
```

### Module Organization

```rust
// lib.rs
mod config;
mod error;
mod processor;

pub use config::Config;
pub use error::{Error, Result};
pub use processor::Processor;
```

## What NOT To Do

```rust
// DON'T use unwrap in production
let value = map.get("key").unwrap(); // BAD

// DO use expect with context or handle the error
let value = map.get("key").expect("key should exist after validation");
let value = map.get("key").ok_or_else(|| Error::MissingKey("key"))?;

// DON'T leave dead code
#[allow(dead_code)] // BAD - remove unused code instead

// DON'T use println for logging
println!("Debug: {}", value); // BAD

// DO use tracing
tracing::debug!("value: {}", value);
```

## References

- [CLAUDE.md](./CLAUDE.md) - Detailed development guidelines
- [Rust API Guidelines](https://rust-lang.github.io/api-guidelines/)
- [Effective Rust](https://www.lurklurk.org/effective-rust/)
