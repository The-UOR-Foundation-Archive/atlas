# WASM Build Fix for hologram-backend-wasm

## Problem Summary

The `hologram-backend-wasm` crate cannot build because `atlas-lean-ffi` requires Lean4 at build time, which is not available for WASM targets.

## Changes Made

### 1. Made `atlas-lean-ffi` Optional

**File:** `/workspace/crates/atlas-primitives/Cargo.toml`

```toml
[dependencies]
atlas-lean-ffi = { workspace = true, optional = true }

[features]
default = ["lean-ffi"]
lean-ffi = ["atlas-lean-ffi"]
```

### 2. Implemented Compile-Time Constants

All primitive functions now have two implementations:

- **With `lean-ffi`**: Calls into Lean4 FFI for verification
- **Without `lean-ffi`**: Returns compile-time constants

**Files Modified:**
- `/workspace/crates/atlas-primitives/src/axioms.rs`
- `/workspace/crates/atlas-primitives/src/constants.rs`  
- `/workspace/crates/atlas-primitives/src/atlas.rs`
- `/workspace/crates/atlas-primitives/src/boundary.rs`

### 3. Feature Propagation

```toml
# atlas-api/Cargo.toml
[features]
default = ["parallel", "mmap", "lean-ffi"]
lean-ffi = ["atlas-primitives/lean-ffi"]

# hologram-backend/Cargo.toml  
[features]
default = ["lean-ffi", "parallel", "mmap"]
lean-ffi = ["atlas-api/lean-ffi"]
```

## Remaining Issue: Workspace Dependencies

All crates are in the same workspace (`/workspace/Cargo.toml`). Cargo doesn't allow workspace members to override `default-features` unless specified at workspace level.

### Quick Fix: Use Lean in Dev Container

The dev container already has Lean configured (see [.devcontainer/Dockerfile](/.devcontainer/Dockerfile:52-56)):

```dockerfile
curl https://raw.githubusercontent.com/leanprover/elan/master/elan-init.sh -sSf \
    | sh -s -- -y --default-toolchain none \
    && echo 'export PATH="$HOME/.elan/bin:$PATH"' >> /home/vscode/.zshrc \
    && echo 'export PATH="$HOME/.elan/bin:$PATH"' >> /home/vscode/.bashrc
```

Just initialize the shell:

```bash
source ~/.bashrc
elan toolchain install stable
```

Then the WASM build will work (Lean will be available for the build script).

### Long-Term Fix: Separate Workspace

Split hologram-backend into its own workspace to avoid dependency conflicts.

## Testing

```bash
cd /workspace/hologram-backend/crates/hologram-backend-wasm
RUSTFLAGS="-C target-feature=+simd128" wasm-pack build --target web
```

## Update: WASM Build Progress

### Successfully Fixed

1. ✅ **Lean4 Build Skip**: Modified [`atlas-lean-ffi/build.rs`](/workspace/crates/atlas-lean-ffi/build.rs:10-15) to skip Lean4 build for WASM targets:
   ```rust
   let target = env::var("TARGET").unwrap_or_default();
   if target.contains("wasm") || target.contains("emscripten") {
       println!("cargo:warning=Skipping Lean4 build for unsupported target: {}", target);
       return;
   }
   ```

2. ✅ **Optional Lean FFI**: Made `atlas-primitives` work without Lean4 by using compile-time constants

3. ✅ **Feature Propagation**: Set up feature flags throughout the dependency chain

### Remaining Issues

**atlas-runtime** still references deleted SIMD modules from incomplete backend migration:

```
error[E0583]: file not found for module `crt_simd`
error[E0583]: file not found for module `packed_simd`  
error[E0583]: file not found for module `simd`
error[E0432]: unresolved import `crate::backend`
```

**Files needing updates:**
- [`atlas-runtime/src/compute/mod.rs`](/workspace/crates/atlas-runtime/src/compute/mod.rs:35-50) - References deleted SIMD modules
- [`atlas-runtime/src/paging_executor.rs`](/workspace/crates/atlas-runtime/src/paging_executor.rs:16) - Uses old backend
- [`atlas-runtime/src/matmul_crt.rs`](/workspace/crates/atlas-runtime/src/matmul_crt.rs:30) - Uses old backend
- [`atlas-runtime/src/crt_soa.rs`](/workspace/crates/atlas-runtime/src/crt_soa.rs:474) - Uses old backend

### Next Steps

Complete the backend migration (see [`docs/COMPUTE_BACKEND_MIGRATION.md`](/workspace/docs/COMPUTE_BACKEND_MIGRATION.md)) to remove all references to the deleted SIMD modules in atlas-runtime.

The WASM-specific fixes are complete. The remaining errors are due to the incomplete hologram-backend migration, not WASM-specific issues.
