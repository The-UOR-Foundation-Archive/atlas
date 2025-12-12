# Lean Shared Library Runtime Linking

## Problem

When running tests or executables that link to the Lean4 shared library (`libleanshared.so`), the dynamic linker cannot find the library at runtime, resulting in the error:

```
error while loading shared libraries: libleanshared.so: cannot open shared object file: No such file or directory
```

This occurs because the Lean library is installed in a non-standard location (e.g., `/home/vscode/.elan/toolchains/leanprover--lean4---v4.13.0/lib/lean`) that is not in the system's default library search path.

## Solution

The fix involves configuring the runtime library search path using **RUNPATH** in the compiled binaries and setting `LD_LIBRARY_PATH` for the test environment.

### Configuration File: `.cargo/config.toml`

```toml
# Runtime library path for Lean4 shared libraries
# This rpath ensures libleanshared.so can be found at runtime

[target.'cfg(not(target_arch = "wasm32"))']
rustflags = [
    "-C", "link-arg=-Wl,-rpath,/home/vscode/.elan/toolchains/leanprover--lean4---v4.13.0/lib/lean",
]

# Alternative: Use LD_LIBRARY_PATH for tests
[env]
LD_LIBRARY_PATH = "/home/vscode/.elan/toolchains/leanprover--lean4---v4.13.0/lib/lean"
```

This configuration:

1. **RUNPATH embedding**: Adds `-Wl,-rpath,<lean-libdir>` to the linker flags for non-WASM targets, embedding the library path directly into compiled binaries
2. **LD_LIBRARY_PATH**: Sets the environment variable for cargo commands (tests, builds, etc.)

## Verification

You can verify the RUNPATH is correctly embedded using:

```bash
readelf -d target/debug/deps/atlas-* | grep -A 5 "RPATH\|RUNPATH"
```

Expected output:
```
0x000000000000001d (RUNPATH)            Library runpath: [/home/vscode/.elan/toolchains/leanprover--lean4---v4.13.0/lib/lean]
```

## Build Script Changes

The `crates/atlas-lean-ffi/build.rs` already handles:
- Finding the Lean library directory via `lean --print-libdir`
- Linking to `libleanshared` with `cargo:rustc-link-lib=dylib=leanshared`
- Adding the library search path with `cargo:rustc-link-search=native=<lean-libdir>`

The `.cargo/config.toml` complements this by ensuring the runtime linker can find the library.

## Platform Compatibility

- **Linux**: Uses RUNPATH (preferred over RPATH as it can be overridden by LD_LIBRARY_PATH)
- **macOS**: Would use `@rpath` with similar configuration
- **WASM**: Explicitly excluded via `cfg(not(target_arch = "wasm32"))` as WASM doesn't support dynamic linking

## Future Improvements

For better portability across different Lean installations, consider:

1. **Dynamic path detection**: Generate `.cargo/config.toml` from the build script
2. **Relative RPATH**: Use `$ORIGIN` on Linux to make binaries relocatable
3. **Wrapper scripts**: Provide shell scripts that set `LD_LIBRARY_PATH` for different environments

## Related Files

- [.cargo/config.toml](../.cargo/config.toml) - Cargo configuration with runtime library paths
- [crates/atlas-lean-ffi/build.rs](../crates/atlas-lean-ffi/build.rs) - Build script that links to Lean
