#include <lean/lean.h>
#include <stdint.h>
#include <stdbool.h>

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

// Global flag to track if we've done initialization
static bool lean_runtime_initialized = false;

// Initialize Lean runtime
// Currently a no-op since module initialization has complex dependencies
// TODO: Implement proper boundary state initialization once linking issues are resolved
void lean_initialize_runtime_safe(void) {
    if (!lean_runtime_initialized) {
        // For now, do nothing
        // The Lean exported functions like lean_triality(), lean_pages() etc work without initialization
        // Boundary IO operations (lean_boundaryGet/Set) require boundaryState initialization
        // which has complex dependencies on Init library
        lean_runtime_initialized = true;
    }
}

// Check if we've initialized the runtime
bool lean_is_runtime_initialized(void) {
    return lean_runtime_initialized;
}
