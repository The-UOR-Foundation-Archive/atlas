# atlas-lean-ffi

**This crate is for CI verification only.** Runtime code uses pure Rust constants from `atlas-primitives`.

## Purpose

This crate compiles Lean4 C code to verify that Rust constants match the formally proven Lean4 values. FFI is not used at runtime.

## Usage

**Runtime**: Not used (zero FFI overhead, all platforms supported)

**CI Verification**:
```bash
cargo test -p atlas-lean-ffi --features lean-ffi
cargo test -p atlas-primitives --features ffi
```

**Local Verification** (optional for developers):
```bash
make lean-rebuild
cargo test -p atlas-primitives --features ffi
```

## Pre-Generated C Files

This crate includes **pre-generated C files** in `lean_generated/` (28 files, ~964KB). The C files are used for verification when the `lean-ffi` feature is enabled.

## Thread Safety

When FFI is enabled for verification, all Lean FFI calls are thread-safe. The Lean4 runtime is single-threaded, so we protect all mutable state access with a global mutex.

See [THREADING.md](THREADING.md) for detailed information about thread safety in verification tests.

## For Developers: Regenerating C Files

Only needed if you modify `.lean` sources:

```bash
# Rebuild C files
make lean-rebuild

# Update Rust constants if values changed
vim crates/atlas-primitives/src/axioms.rs

# Review changes
git diff lean/ crates/atlas-primitives/ crates/atlas-lean-ffi/lean_generated/

# Commit both Lean sources, Rust constants, and generated C files
git add lean/ crates/atlas-primitives/ crates/atlas-lean-ffi/lean_generated/
git commit -m "feat: update Lean formalization"
```

## Build Modes

| Mode | Command | Requires Lean4? | Behavior |
|------|---------|-----------------|----------|
| **Default** | `cargo build --workspace` | No | Pure Rust only (no FFI) |
| **Verification** | `cargo build -p atlas-lean-ffi --features lean-ffi` | Yes | Compile FFI for testing |
| **Rebuild** | `make lean-rebuild` | Yes | Regenerate C files from Lean sources |
| **CI Check** | `make lean-check` | Yes | Verify files are current |

## File Structure

```
crates/atlas-lean-ffi/
├── src/
│   └── lib.rs                    # Rust FFI bindings
├── csrc/
│   └── lean_wrappers.c            # Hand-written C wrappers (thread safety, helpers)
├── lean_generated/                # ⚠️ GENERATED - Do NOT manually edit!
│   └── ComputationalCosmos/       # 28 auto-generated C files from Lean4
│       ├── Foundation/            # Axioms, basic types (3 files)
│       ├── DerivedConstants/      # Level 0-4 constants (5 files)
│       ├── CategoryTheory/        # Category structures (2 files)
│       ├── GroupTheory/           # Burnside's lemma (2 files)
│       ├── Tier1/                 # Primitives, boundary (6 files)
│       ├── Tier2/                 # Morphisms, operators (4 files)
│       └── Tier3/                 # Holographic (3 files)
├── build.rs                       # Build script
└── README.md                      # This file
```

### Important: Never Edit Generated Files

**DO NOT manually edit files in `lean_generated/`**. They are automatically generated from Lean4 sources. Any manual changes will be lost on the next rebuild.

To modify the behavior:
1. Edit Lean4 sources in `/lean/ComputationalCosmos/`
2. Run `make lean-rebuild`
3. Commit both Lean sources and generated files

## Requirements for Verification

When running verification tests (with `lean-ffi` feature), requires:

```bash
# Install Lean4 via elan (Lean version manager)
curl https://raw.githubusercontent.com/leanprover/elan/master/elan-init.sh -sSf | sh

# Set library path for tests
export LD_LIBRARY_PATH=$(lean --print-libdir)

# Run verification
cargo test -p atlas-primitives --features ffi
```

**Note**: Not required for regular builds or runtime execution.

## API Overview (For Verification Only)

When the `lean-ffi` feature is enabled:

### Modules

- **`raw`** - Raw `extern "C"` function declarations
- **`init`** - Runtime initialization and thread safety (mutex locking)
- **`io`** - Safe wrappers for boundary operations

### Example Usage in Tests

```rust
#[cfg(feature = "lean-ffi")]
use atlas_lean_ffi::{init, io, raw};

#[test]
#[cfg(feature = "lean-ffi")]
fn verify_constants() {
    init::initialize();

    // Verify Rust constants match Lean4
    unsafe {
        let unit = io::lean_unit();
        assert_eq!(raw::lean_triality(unit), crate::TRIALITY);
        assert_eq!(raw::lean_octonionDim(unit), crate::OCTONION_DIM);
    }
}
```

## Exported Functions

### Axioms (Foundation)
- `lean_triality()` → 3
- `lean_octonionDim()` → 8

### Derived Constants (Levels 1-4)
- `lean_centralCharge()` → 24
- `lean_pages()` → 48
- `lean_bytes()` → 256
- `lean_resonance()` → 3145728
- `lean_conservationPeriod()` → 96
- `lean_boundaryAutOrder()` → 244823040
- `lean_boundarySize()` → 12288
- `lean_orbitCount()` → 513

### Operations
- `lean_computeOrbit()` - Compute orbit from axioms
- `lean_boundaryGet(page, byte)` - Read global boundary state (thread-safe)
- `lean_boundarySet(page, byte, value)` - Write global boundary state (thread-safe)

## Troubleshooting

### Error: "No C files found in Lean4 IR directory"

**Cause**: You deleted `lean_generated/` and don't have Lean4 installed.

**Solution**:
- Restore files from git: `git checkout crates/atlas-lean-ffi/lean_generated/`
- Or install Lean4 and rebuild: `make lean-rebuild`

### Error: "Failed to execute 'lean --version'"

**Cause**: Lean4 not in PATH, but build script needs it.

**Solution**:
- For normal builds: You shouldn't see this! Report as a bug.
- For rebuilds: Install Lean4 via elan (see Runtime Requirements above)

### Error: "Generated C files updated, please commit"

**Cause**: You ran `ATLAS_REBUILD_LEAN=1` and files changed.

**Solution**: This is expected! Follow the instructions:
```bash
git add crates/atlas-lean-ffi/lean_generated/
git commit -m "chore: update Lean-generated C files"
```

### Warning: "Using pre-generated Lean C files (no rebuild)"

**Not an error!** This is normal operation. The crate is using committed C files and doesn't need Lean4.

## CI/CD Integration

### Fast CI (No Lean4 rebuild)

```yaml
- name: Build
  run: cargo build --workspace
  # Uses pre-generated C files, no Lean4 needed!
```

### Verification CI (Check files are current)

```yaml
- name: Verify Lean files
  run: make lean-check
  # Fails if committed C files don't match Lean sources
```

## Performance

- **Pure functions** (constants): Zero synchronization overhead, no locking
- **Boundary operations**: <1μs lock acquisition overhead per call
- **Lock contention**: Low (boundary access is infrequent in typical workloads)

## Security Considerations

### Memory Safety

All Lean FFI functions are marked `unsafe` because:
- They dereference raw pointers from Lean runtime
- They rely on correct memory management (ref-counting)
- They assume runtime is properly initialized

### Thread Safety

The global mutex ensures:
- ✅ No data races on Lean runtime state
- ✅ Safe concurrent access from multiple Rust threads
- ✅ Deadlock-free (no nested lock acquisition)

### Supply Chain

The pre-generated C files are:
- ✅ Generated from auditable Lean4 sources in `/lean`
- ✅ Tracked in git (visible in diffs and PRs)
- ✅ Verified in CI (match Lean sources)

## Related Documentation

- [THREADING.md](THREADING.md) - Detailed thread safety documentation
- [/lean/README.md](/lean/README.md) - Lean4 formalization documentation
- [Lean4 FFI Guide](https://lean-lang.org/lean4/doc/dev/ffi.html) - Official Lean4 FFI documentation

## License

Same as parent project (MIT OR Apache-2.0).
