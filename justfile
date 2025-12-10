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

# === Polyglot Build Commands ===

# Build all components (Rust + Lean + LaTeX)
build-all:
    @echo "🦀 Building Rust workspace..."
    cargo build --workspace
    @echo "🔷 Building Lean4..."
    cd lean && lake build
    @echo "📄 Building LaTeX documentation..."
    cd latex && make all

# Test all components
test-all:
    @echo "🦀 Testing Rust..."
    cargo test --workspace
    @echo "🔷 Testing Lean4..."
    cd lean && lake test

# Clean all build artifacts
clean-all:
    @echo "🦀 Cleaning Rust..."
    cargo clean
    @echo "🔷 Cleaning Lean4..."
    cd lean && lake clean
    @echo "📄 Cleaning LaTeX..."
    cd latex && make clean

# Verify everything before commit (format, lint, test)
verify: fmt lint test-all
    @echo "🔷 Verifying Lean4..."
    cd lean && lake build
    @echo "✅ All checks passed!"

# Build Lean4 only
lean-build:
    cd lean && lake update && lake build

# Build LaTeX only
latex-build:
    cd latex && make all

# Build LaTeX tier 1 (foundation docs 1-4)
latex-tier1:
    cd latex && make tier1

# Build LaTeX tier 2 (foundation + semantics docs 1-8)
latex-tier2:
    cd latex && make tier2

# Run code generation (Lean → Rust)
codegen:
    cd crates/atlas-codegen && cargo run -- --lean-path ../../lean --output ../atlas-core/src/generated
    @echo "✅ Code generation complete. Run 'cargo test' to verify."
