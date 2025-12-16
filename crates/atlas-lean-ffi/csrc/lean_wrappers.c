#include <lean/lean.h>
#include <stdint.h>
#include <stdbool.h>
#include <pthread.h>
#include <time.h>

// Forward declarations for Lean runtime initialization
// These are exported from libleanshared.so
extern void lean_initialize_runtime_module(void);
extern void lean_initialize(void);
extern void lean_io_mark_end_initialization(void);

// Wrapper for lean_io_result_is_ok (static inline in lean.h)
uint8_t lean_io_result_is_ok_wrapper(lean_object* r) {
    return lean_io_result_is_ok(r) ? 1 : 0;
}

// Wrapper for lean_io_result_get_value (static inline in lean.h)
lean_object* lean_io_result_get_value_wrapper(lean_object* r) {
    return lean_io_result_get_value(r);
}

// Wrapper for lean_unbox_uint64 (static inline in lean.h)
uint64_t lean_unbox_uint64_wrapper(lean_object* o) {
    return lean_unbox_uint64(o);
}

// Wrapper for lean_dec (static inline in lean.h)
void lean_dec_wrapper(lean_object* o) {
    lean_dec(o);
}

// Wrapper for lean_box (static inline in lean.h)
// Used to create Unit values for Lean functions
lean_object* lean_box_wrapper(size_t n) {
    return (lean_object*)(((size_t)(n) << 1) | 1);
}

// Lean4 runtime initialization

// Thread-safe initialization using pthread_once
static pthread_once_t lean_init_once = PTHREAD_ONCE_INIT;
static bool lean_runtime_initialized = false;

// Global mutex to protect all Lean4 runtime calls
// Lean4 runtime is single-threaded, so we must serialize all FFI calls
static pthread_mutex_t lean_runtime_mutex = PTHREAD_MUTEX_INITIALIZER;

// Internal initialization function called exactly once
static void lean_do_initialize(void) {
    // Step 1: Initialize Lean runtime memory management
    lean_initialize_runtime_module();

    // Step 2: Initialize core Lean runtime
    lean_initialize();

    // Step 3: Mark end of initialization
    lean_io_mark_end_initialization();

    lean_runtime_initialized = true;
}

// Initialize Lean runtime (thread-safe)
// Following the Lean4 FFI initialization sequence:
// 1. lean_initialize_runtime_module() - Initialize runtime memory management
// 2. lean_initialize() - Initialize core Lean runtime
// 3. lean_io_mark_end_initialization() - Mark initialization complete
void lean_initialize_runtime_safe(void) {
    pthread_once(&lean_init_once, lean_do_initialize);
}

// Check if we've initialized the runtime
bool lean_is_runtime_initialized(void) {
    return lean_runtime_initialized;
}

// Lock the Lean runtime mutex before calling any Lean functions
// Call this before ANY lean_* function that accesses mutable state
void lean_runtime_lock(void) {
    pthread_mutex_lock(&lean_runtime_mutex);
}

// Unlock the Lean runtime mutex after calling Lean functions
// Call this after ALL lean_* functions complete
void lean_runtime_unlock(void) {
    pthread_mutex_unlock(&lean_runtime_mutex);
}

// Try to lock with timeout (for debugging deadlocks)
// Returns 1 if locked, 0 if timeout
int lean_runtime_try_lock_timeout_ms(int timeout_ms) {
    struct timespec ts;
    clock_gettime(CLOCK_REALTIME, &ts);
    ts.tv_sec += timeout_ms / 1000;
    ts.tv_nsec += (timeout_ms % 1000) * 1000000;
    if (ts.tv_nsec >= 1000000000) {
        ts.tv_sec++;
        ts.tv_nsec -= 1000000000;
    }

    int result = pthread_mutex_timedlock(&lean_runtime_mutex, &ts);
    return (result == 0) ? 1 : 0;
}
