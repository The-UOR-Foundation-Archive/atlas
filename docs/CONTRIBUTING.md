# Contributing

Thank you for your interest in contributing to the Atlas project!

## Prerequisites

- **Rust**: See `rust-toolchain.toml` for version (nightly)
- **Lean4** toolchain via elan: https://leanprover.github.io/lean4/doc/setup.html
- **LaTeX** distribution (TeX Live recommended)
- **Git** with hooks configured: `git config core.hooksPath .githooks`
- **just** (optional): https://github.com/casey/just

## Getting Started

1. **Fork the repository**
2. **Clone your fork:**
   ```bash
   git clone https://github.com/your-username/atlas.git
   cd atlas
   ```
3. **Set up git hooks:**
   ```bash
   git config core.hooksPath .githooks
   ```
4. **Create a feature branch:**
   ```bash
   git checkout -b feature/your-feature
   ```

## Building Components

### Rust

```bash
cargo build --workspace
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo fmt --all
```

### Lean4

```bash
cd lean
lake update
lake build
lake test
```

### LaTeX

```bash
cd latex
make all           # Build all documents
make tier1         # Build foundation docs (1-4)
make tier2         # Build foundation + semantics (1-8)
make tier3         # Build all documents (1-12)
make clean         # Remove build artifacts
```

### All Components

Using `just`:
```bash
just build-all     # Build Rust + Lean + LaTeX
just test-all      # Test Rust + Lean
just clean-all     # Clean all build artifacts
just verify        # Format, lint, test everything
```

## Code Generation

The Lean4→Rust code generator extracts verified constants and types.

### Running codegen:

```bash
cd crates/atlas-codegen
cargo run -- --lean-path ../../lean --output ../atlas-core/src/generated
```

### Important:
- Generated code is **checked into git**
- Run codegen after Lean changes
- Verify with `cargo test`
- Commit the updated generated files

## Testing Requirements

All changes must pass:

1. ✅ **Rust compilation**: `cargo build --workspace`
2. ✅ **All Rust tests**: `cargo test --workspace`
3. ✅ **Clippy (zero warnings)**: `cargo clippy --workspace --all-targets -- -D warnings`
4. ✅ **Formatting**: `cargo fmt --all --check`
5. ✅ **Lean4 verification** (if Lean modified): `cd lean && lake build`
6. ✅ **LaTeX builds** (if LaTeX modified): `cd latex && make all`

The pre-commit hook enforces Rust checks automatically.

## Documentation

### Lean4
- All public definitions must have docstrings
- Use `/-! ... -/` for module documentation
- Provide proof sketches for complex theorems

### Rust
Follow [CLAUDE.md](../CLAUDE.md) guidelines:
- All public items need doc comments (`///`)
- Include examples in doc tests
- Document panics, errors, and safety requirements
- **No TODO/FIXME in production code**

### LaTeX
- Place all spec documentation in `latex/`
- Status information goes in `docs/CHANGELOG.md`
- Follow the existing document structure
- Use shared packages in `latex/shared/`

## Incomplete Work

If work cannot be completed immediately, annotate inline:

```rust
// TODO: Implement SIMD optimization - requires AVX-512 feature detection
```

**Important:** Do NOT use TODO in production code unless absolutely necessary.

## Pull Request Checklist

- [ ] All Rust tests pass (`cargo test --workspace`)
- [ ] Clippy produces no warnings (`cargo clippy --workspace --all-targets -- -D warnings`)
- [ ] Code is formatted (`cargo fmt --all --check`)
- [ ] Lean4 builds (if modified: `cd lean && lake build`)
- [ ] LaTeX compiles (if modified: `cd latex && make all`)
- [ ] Documentation updated (code comments + `docs/CHANGELOG.md`)
- [ ] `docs/CHANGELOG.md` updated with changes
- [ ] No incomplete implementations or placeholder code
- [ ] All new public items have documentation
- [ ] Tests added for new functionality

## Code Guidelines

### Rust

Follow [CLAUDE.md](../CLAUDE.md) principles:
- **No incomplete code**: No `TODO`, `FIXME`, `unimplemented!()`, or `todo!()`
- **Tasks are complete when**: Code compiles, tests pass, clippy passes, formatted
- **Use derive macros**: For `Debug`, `Clone`, `Default`, etc.
- **Error handling**: `thiserror` for libraries, `anyhow` for applications
- **Testing**: All public functions must have tests
- **No hardcoding**: Use configuration or derive from input

### Lean4

- Follow mathlib4 conventions
- Proof-carrying types where appropriate
- Document derivation chains
- Verify all axioms are documented

### LaTeX

- Use semantic macros from `latex/shared/cosmos-math.sty`
- Cross-reference other documents with `\xrefthm`, `\xrefdef`, etc.
- Include Lean verification markers: `\leanverified{Module}{theorem}`
- Follow existing document structure (01-intro, ..., 99-appendix, 99-lean)

## Commit Messages

Use conventional commits format:

```
feat: add SIMD optimization for CRT operations
fix: correct boundary wrap-around in paging
docs: update architecture documentation
test: add tests for conservation verification
refactor: simplify mutation compiler
```

## Development Workflow

### Typical Workflow

1. **Make changes** in your feature branch
2. **Test locally**:
   ```bash
   just verify
   # Or manually:
   cargo test --workspace
   cargo clippy --workspace --all-targets -- -D warnings
   cargo fmt --all
   ```
3. **If Lean changed**: Run codegen and commit generated code
4. **Commit changes** with descriptive message
5. **Push to your fork**
6. **Create pull request** with clear description

### Code Review

Pull requests will be reviewed for:
- Correctness and completeness
- Code quality and style
- Test coverage
- Documentation completeness
- Alignment with project principles

## Questions?

- Open an issue for bugs or feature requests
- Discussions for design questions
- Check existing issues before creating new ones

## License

By contributing, you agree that your contributions will be licensed under MIT OR Apache-2.0 (dual license).
