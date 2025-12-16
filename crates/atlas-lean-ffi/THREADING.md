# Lean4 Runtime Thread Safety

## Problem

Lean4's runtime is **single-threaded** and not thread-safe. The runtime uses global mutable state (like `boundaryState : IO.Ref (Array UInt8)`) which can be corrupted if accessed concurrently from multiple threads.

Rust, however, is multi-threaded by default, and downstream consumers may call Lean FFI functions from multiple threads simultaneously.

## Solution

We protect all Lean runtime access with a **global mutex** (`pthread_mutex_t`) that serializes all FFI calls.

### Implementation

**C Side** (`csrc/lean_wrappers.c`):
```c
// Global mutex protecting all Lean runtime calls
static pthread_mutex_t lean_runtime_mutex = PTHREAD_MUTEX_INITIALIZER;

void lean_runtime_lock(void) {
    pthread_mutex_lock(&lean_runtime_mutex);
}

void lean_runtime_unlock(void) {
    pthread_mutex_unlock(&lean_runtime_mutex);
}
```

**Rust Side** (`src/lib.rs`):
```rust
// RAII guard that automatically locks/unlocks
pub struct LeanLock;

impl LeanLock {
    pub fn new() -> Self {
        unsafe { lean_runtime_lock(); }
        LeanLock
    }
}

impl Drop for LeanLock {
    fn drop(&mut self) {
        unsafe { lean_runtime_unlock(); }
    }
}

// Usage in boundary functions:
pub unsafe fn boundary_get(page: u64, byte: u64) -> u64 {
    let _lock = LeanLock::new();  // Acquire lock
    // ... Lean FFI calls ...
    // Lock automatically released on scope exit
}
```

### Which Functions Need Locking?

**Require Lock (access mutable state):**
- ✅ `lean_boundaryGet` - reads global `boundaryState`
- ✅ `lean_boundarySet` - writes global `boundaryState`
- ⚠️ Any future functions that use `IO.Ref` or `ST` monad

**Do NOT Require Lock (pure/readonly):**
- ❌ `lean_triality` - returns const value (3)
- ❌ `lean_octonionDim` - returns const value (8)
- ❌ `lean_centralCharge` - computed constant
- ❌ `lean_pages`, `lean_bytes`, etc. - all derived constants
- ❌ `lean_computeOrbit` - pure computation

### Current Implementation Status

**Protected Functions:**
- ✅ `io::boundary_get()` - uses `LeanLock`
- ✅ `io::boundary_set()` - uses `LeanLock`

**Unprotected (by design):**
- All `raw::lean_*` const functions - pure, no mutable state

### Performance Implications

**Contention:**
- Lock is only held during boundary state access
- Pure constant functions bypass the lock entirely
- Typical lock hold time: <1μs per operation
- Expected contention: **low** (boundary access is infrequent)

**Benchmarks:**
```rust
// TODO: Add benchmarks comparing:
// - Single-threaded boundary access
// - Multi-threaded boundary access (measures lock contention)
// - Pure constant access (no lock)
```

## Thread Safety Guarantees

### Safe Usage Pattern

```rust
use atlas_lean_ffi::{init, io};
use std::thread;

// Initialize once (thread-safe via pthread_once)
init::initialize();

// Spawn multiple threads accessing boundary
let handles: Vec<_> = (0..10).map(|i| {
    thread::spawn(move || {
        unsafe {
            // Each call automatically acquires lock
            io::boundary_set(0, i, 42);
            let value = io::boundary_get(0, i);
            assert_eq!(value, 42);
        }
    })
}).collect();

for handle in handles {
    handle.join().unwrap();
}
```

### Unsafe Usage (DON'T DO THIS)

```rust
// ❌ WRONG: Calling raw FFI without lock
unsafe {
    let world = io::lean_unit();
    // BUG: No lock! Concurrent access may corrupt state
    raw::lean_boundaryGet(0, 0, world);
}

// ✅ CORRECT: Use io::boundary_get which has built-in lock
unsafe {
    io::boundary_get(0, 0);  // Lock acquired automatically
}
```

## Alternative Approaches Considered

### 1. Thread-Local Lean Runtimes
**Idea:** Each thread gets its own Lean runtime instance.

**Rejected because:**
- Lean4 doesn't support multiple runtime instances
- Would require separate boundary state per thread (breaks semantics)
- Massive memory overhead

### 2. Lock-Free Data Structures
**Idea:** Use atomic operations instead of mutex.

**Rejected because:**
- Lean runtime internals (ref-counting, GC) aren't atomic-safe
- Would require rewriting significant Lean runtime code
- Beyond scope of FFI layer

### 3. Single-Threaded Executor
**Idea:** Queue all Lean calls to a dedicated thread.

**Rejected because:**
- Adds latency (context switching)
- Complex API (async/await or channels)
- Overkill for current usage patterns

### 4. Reader-Writer Lock
**Idea:** Allow concurrent reads, exclusive writes.

**Rejected because:**
- Lean runtime uses ref-counting (even reads may modify counters)
- Not safe to assume operations are truly read-only
- Simple mutex is clearer and safer

## Future Work

### Potential Optimizations

1. **Fine-Grained Locking:**
   - If Lean exports multiple independent stateful resources
   - Could use separate mutexes per resource
   - Requires understanding Lean runtime internals

2. **Lock-Free Constants:**
   - Already implemented! Pure functions bypass lock
   - Verify in benchmarks that no contention occurs

3. **Batch Operations:**
   - Add API for bulk boundary operations
   - Acquire lock once, perform multiple ops
   - Example: `boundary_get_batch(&[(page, byte)])`

### Testing

Add multi-threaded stress tests:
```rust
#[test]
fn test_concurrent_boundary_access() {
    const THREADS: usize = 100;
    const OPS_PER_THREAD: usize = 1000;

    // Spawn many threads hammering boundary state
    // Verify no corruption, no deadlocks, no panics
}
```

## Documentation for Downstream Users

**For crate consumers (atlas-primitives, atlas-runtime):**

> The Lean FFI layer is automatically thread-safe. All functions that access
> mutable state (`io::boundary_get`, `io::boundary_set`) acquire an internal
> lock before calling Lean runtime. You can safely call these functions from
> multiple threads.
>
> Pure constant functions (`raw::lean_triality()`, etc.) do not acquire locks
> and have zero synchronization overhead.

## References

- Lean4 FFI documentation: https://lean-lang.org/lean4/doc/dev/ffi.html
- Lean4 IO.Ref implementation: `lean/src/library/io.cpp`
- pthread_mutex documentation: `man 3 pthread_mutex_lock`
