# Makefile for Atlas main workspace
.PHONY: help build test fmt clippy clean lean no-lean lean-rebuild lean-check lean-clean codegen codegen-check

# Default target shows help
.DEFAULT_GOAL := help

help:
	@echo "════════════════════════════════════════════════════════════"
	@echo "  Atlas Main Workspace - Build System"
	@echo "════════════════════════════════════════════════════════════"
	@echo ""
	@echo "Building:"
	@echo "  make build        - Build all workspace crates (uses pre-generated C files)"
	@echo "  make lean         - Build WITH Lean4 (requires Lean4 installed)"
	@echo "  make no-lean      - Build WITHOUT Lean4 (GPU/WASM compatible)"
	@echo ""
	@echo "Testing:"
	@echo "  make test         - Run tests WITHOUT Lean4"
	@echo "  make test-lean    - Run tests WITH Lean4"
	@echo ""
	@echo "Lean4 FFI Development:"
	@echo "  make lean-rebuild - Rebuild C files from Lean sources (after editing .lean files)"
	@echo "  make lean-check   - Verify pre-generated C files are current (CI use)"
	@echo "  make lean-clean   - Clean Lean build artifacts"
	@echo ""
	@echo "Codegen (Rust Constants from Lean4):"
	@echo "  make codegen      - Regenerate Rust constants from Lean4 (requires Lean4)"
	@echo "  make codegen-check - Verify Rust constants match Lean4 (CI use)"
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

# Rebuild Lean FFI (main developer workflow)
lean-rebuild:
	@echo "=== Rebuilding Lean4 FFI ==="
	@command -v lean >/dev/null 2>&1 || { \
		echo "Error: Lean4 not found. Install with:"; \
		echo "  curl https://raw.githubusercontent.com/leanprover/elan/master/elan-init.sh -sSf | sh"; \
		exit 1; \
	}
	@echo "Building Lean4 sources..."
	cd lean && lake build
	@echo "Copying generated C files..."
	ATLAS_REBUILD_LEAN=1 cargo build -p atlas-lean-ffi
	@echo ""
	@echo "=== Changes to commit ==="
	@git status crates/atlas-lean-ffi/lean_generated/
	@FILE_COUNT=$$(find crates/atlas-lean-ffi/lean_generated -name "*.c" 2>/dev/null | wc -l); \
	echo ""; \
	echo "Total C files: $$FILE_COUNT (expected: 28)"; \
	if [ "$$FILE_COUNT" -ne 28 ]; then \
		echo "WARNING: File count mismatch!"; \
		exit 1; \
	fi
	@echo ""
	@echo "Next steps:"
	@echo "  1. Review: git diff crates/atlas-lean-ffi/lean_generated/"
	@echo "  2. Commit: git add lean/ crates/atlas-lean-ffi/lean_generated/"
	@echo "  3. Commit: git commit -m 'chore: update Lean formalization'"

# Check if pre-generated files match Lean sources (CI use)
lean-check:
	@echo "Verifying pre-generated C files are current..."
	@command -v lean >/dev/null 2>&1 || { \
		echo "Error: Lean4 not found (required for verification)"; \
		exit 1; \
	}
	cd lean && lake build
	ATLAS_REBUILD_LEAN=1 cargo build -p atlas-lean-ffi
	@if ! git diff --quiet crates/atlas-lean-ffi/lean_generated/; then \
		echo "Error: Pre-generated C files are out of date!"; \
		echo "Run: make lean-rebuild"; \
		git diff --stat crates/atlas-lean-ffi/lean_generated/; \
		exit 1; \
	fi
	@echo "✓ Pre-generated C files are current"

# Clean Lean build artifacts
lean-clean:
	@echo "Cleaning Lean build artifacts..."
	cd lean && lake clean
	rm -rf lean/.lake/build

# Regenerate Rust constants from Lean4 (developer workflow)
codegen:
	@echo "=== Regenerating Rust Constants from Lean4 ==="
	@command -v lean >/dev/null 2>&1 || { \
		echo "Error: Lean4 not found. Install with:"; \
		echo "  curl https://raw.githubusercontent.com/leanprover/elan/master/elan-init.sh -sSf | sh"; \
		exit 1; \
	}
	@echo "Ensuring Lean4 sources are built..."
	cd lean && lake build
	@echo "Building FFI with Lean4..."
	cargo build -p atlas-lean-ffi --features lean-ffi
	@echo "Extracting constants from Lean4..."
	cargo run -p atlas-lean-ffi --bin extract-lean-constants --features codegen,lean-ffi
	@echo ""
	@echo "=== Generated Files ==="
	@ls -lh crates/atlas-primitives/src/axioms_generated.rs
	@ls -lh crates/atlas-primitives/src/constants_generated.rs
	@echo ""
	@echo "=== Changes to commit ==="
	@git status crates/atlas-primitives/src/axioms_generated.rs crates/atlas-primitives/src/constants_generated.rs
	@echo ""
	@echo "Next steps:"
	@echo "  1. Review: git diff crates/atlas-primitives/src/*_generated.rs"
	@echo "  2. Test: cargo test --workspace"
	@echo "  3. Commit: git add crates/atlas-primitives/src/*_generated.rs"
	@echo "  4. Commit: git commit -m 'chore: regenerate Rust constants from Lean4'"

# Verify Rust constants match Lean4 (CI use)
codegen-check:
	@echo "Verifying Rust constants match Lean4..."
	@command -v lean >/dev/null 2>&1 || { \
		echo "Error: Lean4 not found (required for verification)"; \
		exit 1; \
	}
	cd lean && lake build
	cargo build -p atlas-lean-ffi --features lean-ffi
	@echo "Extracting constants to temporary files..."
	@mkdir -p /tmp/atlas-codegen-check
	@cp crates/atlas-primitives/src/axioms_generated.rs /tmp/atlas-codegen-check/axioms_generated.rs.old
	@cp crates/atlas-primitives/src/constants_generated.rs /tmp/atlas-codegen-check/constants_generated.rs.old
	cargo run -p atlas-lean-ffi --bin extract-lean-constants --features codegen,lean-ffi
	@if ! diff -q /tmp/atlas-codegen-check/axioms_generated.rs.old crates/atlas-primitives/src/axioms_generated.rs >/dev/null 2>&1; then \
		echo "Error: axioms_generated.rs is out of date!"; \
		echo "Run: make codegen"; \
		diff -u /tmp/atlas-codegen-check/axioms_generated.rs.old crates/atlas-primitives/src/axioms_generated.rs || true; \
		exit 1; \
	fi
	@if ! diff -q /tmp/atlas-codegen-check/constants_generated.rs.old crates/atlas-primitives/src/constants_generated.rs >/dev/null 2>&1; then \
		echo "Error: constants_generated.rs is out of date!"; \
		echo "Run: make codegen"; \
		diff -u /tmp/atlas-codegen-check/constants_generated.rs.old crates/atlas-primitives/src/constants_generated.rs || true; \
		exit 1; \
	fi
	@rm -rf /tmp/atlas-codegen-check
	@echo "✓ Rust constants match Lean4"
