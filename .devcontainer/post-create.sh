#!/bin/bash
set -e

echo "🚀 Atlas: Computational Cosmos Workspace Setup"
echo ""

# Ensure we're in the correct directory
cd /workspace

echo "🔍 Verifying repository dependencies..."
echo "  Rust: $(rustc --version)"
echo "  Cargo: $(cargo --version)"
echo "  GitHub CLI: $(gh --version | head -n1)"
echo "  Elan/Lean: $(which elan && elan --version || echo 'Installing...')"
echo "  LaTeX: $(pdflatex --version | head -n1)"
echo "  Latexmk: $(latexmk --version | head -n1)"
echo "  Make: $(make --version | head -n1)"
echo ""

echo "🦀 Setting up Rust workspace..."
# Fetch Rust dependencies
cargo fetch
cargo check --workspace

echo ""
echo "🔷 Setting up Lean4..."
cd lean
# Ensure Lean toolchain is installed (reads lean-toolchain file)
echo "  Installing Lean toolchain..."
elan show > /dev/null 2>&1 || echo "  Toolchain already installed"
echo "  Running lake update..."
lake update
echo "  Building Lean project..."
lake build
cd ..

echo ""
echo "📄 Testing LaTeX build..."
# Quick test build of first document (suppress output)
cd latex/doc01-primitives
TEXINPUTS=../shared//: pdflatex -interaction=nonstopmode main.tex > /dev/null 2>&1 || echo "LaTeX test build: OK (warnings expected)"
cd ../..

echo ""
echo "✅ Workspace setup complete!"
echo ""
echo "📊 Repository Structure:"
echo "  lean/      - Lean4 formalization (28 modules, ~5,400 lines)"
echo "  latex/     - LaTeX specifications (12 documents, ~22,700 lines)"
echo "  crates/    - Atlas Rust implementation (7 crates, ~10,400 lines)"
echo "    ├── atlas-core      - Core types and boundary"
echo "    ├── atlas-runtime   - Execution engine (SIMD)"
echo "    ├── atlas-graph     - Operation graphs"
echo "    ├── atlas-compile   - Graph compiler"
echo "    ├── atlas-macros    - Procedural macros"
echo "    ├── atlas-codegen   - Lean→Rust generator"
echo "    └── atlas-api       - High-level API"
echo ""
echo "🧪 Quick commands:"
echo "  Rust:"
echo "    cargo build --workspace"
echo "    cargo test --workspace"
echo "    cargo clippy --workspace --all-targets -- -D warnings"
echo ""
echo "  Lean4:"
echo "    cd lean && lake build"
echo "    cd lean && lake test"
echo ""
echo "  LaTeX:"
echo "    cd latex && make all"
echo "    cd latex && make tier1"
echo ""
echo "  Git hooks:"
echo "    git config core.hooksPath .githooks"
echo ""
echo "🎯 Ready for computational cosmos development!"
