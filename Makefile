# Makefile for Atlas main workspace
.PHONY: help build test fmt clippy clean lean no-lean

# Default target shows help
.DEFAULT_GOAL := help

help:
	@echo "════════════════════════════════════════════════════════════"
	@echo "  Atlas Main Workspace - Build System"
	@echo "════════════════════════════════════════════════════════════"
	@echo ""
	@echo "Building:"
	@echo "  make lean         - Build WITH Lean4 (requires Lean4 installed)"
	@echo "  make no-lean      - Build WITHOUT Lean4 (GPU/WASM compatible)"
	@echo "  make build        - Build with default features"
	@echo ""
	@echo "Testing:"
	@echo "  make test         - Run tests WITHOUT Lean4"
	@echo "  make test-lean    - Run tests WITH Lean4"
	@echo ""
	@echo "Development:"
	@echo "  make fmt          - Format all code"
	@echo "  make clippy       - Run clippy"
	@echo "  make clean        - Clean build artifacts"
	@echo ""
	@echo "Backends (hologram-backend/):"
	@echo "  cd hologram-backend && make help"
	@echo ""
	@echo "════════════════════════════════════════════════════════════"

# Build with Lean4
lean:
	cargo build --features lean-ffi --release

# Build without Lean4
no-lean:
	cargo build --no-default-features --features parallel,mmap --release

# Default build
build:
	cargo build --release

# Test without Lean4
test:
	cargo test --no-default-features --features parallel,mmap --lib

# Test with Lean4
test-lean:
	cargo test --features lean-ffi --lib

# Format code
fmt:
	cargo fmt --all

# Run clippy
clippy:
	cargo clippy --all-targets --no-default-features --features parallel,mmap

# Clean
clean:
	cargo clean
