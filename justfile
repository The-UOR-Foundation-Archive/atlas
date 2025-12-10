# Justfile for common development tasks
# Install just: cargo install just
# Usage: just <recipe>

# Default recipe: show available commands
default:
    @just --list

# Build the project
build:
    cargo build

# Build in release mode
release:
    cargo build --release

# Run all tests
test:
    cargo test --workspace

# Run tests with output
test-verbose:
    cargo test --workspace -- --nocapture

# Run clippy lints
lint:
    cargo clippy --workspace --all-targets -- -D warnings

# Format code
fmt:
    cargo fmt --all

# Check formatting
fmt-check:
    cargo fmt --all -- --check

# Run all checks (format, lint, test)
check: fmt-check lint test

# Build documentation
doc:
    cargo doc --workspace --no-deps --open

# Clean build artifacts
clean:
    cargo clean

# Run the application
run *ARGS:
    cargo run -- {{ARGS}}

# Create a new crate in the workspace
new-crate NAME:
    cargo new crates/{{NAME}} --lib
    @echo "Don't forget to update crates/{{NAME}}/Cargo.toml with workspace inheritance!"

# Update dependencies
update:
    cargo update

# Check for security vulnerabilities
audit:
    cargo deny check

# Run benchmarks
bench:
    cargo bench

# Install development tools
setup:
    rustup component add rustfmt clippy
    cargo install cargo-deny just
    git config core.hooksPath .githooks
    @echo "Development environment ready!"
