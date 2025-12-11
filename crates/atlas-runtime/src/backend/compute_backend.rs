//! Core compute backend trait for platform-agnostic operations.

use crate::atlas_core::crt::ResCRT;
use crate::atlas_core::crt_packed::ResCRTPacked;

/// Platform-agnostic compute operations trait.
///
/// This trait defines the interface for all compute operations on CRT (Chinese Remainder Theorem)
/// and packed representations. Implementations must be `Send + Sync + Clone` to support
/// multi-threading and must use `#[inline(always)]` on all methods for zero-cost abstraction.
///
/// # Zero-Cost Abstraction
///
/// When used with generics (`Executor<B: ComputeBackend>`), the compiler monomorphizes
/// all trait calls, resulting in zero overhead compared to direct function calls:
///
/// ```text
/// // Generic code
/// fn compute<B: ComputeBackend>(backend: &B, target: &mut [ResCRT], a: &[ResCRT], k: ResCRT) {
///     backend.fma_scalar_crt_batch(target, a, k);  // Monomorphized at compile time
/// }
///
/// // After monomorphization for Avx2Backend:
/// fn compute_avx2(backend: &Avx2Backend, target: &mut [ResCRT], a: &[ResCRT], k: ResCRT) {
///     avx2_fma_crt_impl(target, a, k);  // Direct call, fully inlined
/// }
/// ```
///
/// # Lane Counts
///
/// Each backend defines lane counts as compile-time constants:
///
/// | Backend | CRT_LANES | PACKED_LANES | Vector Width |
/// |---------|-----------|--------------|--------------|
/// | AVX2    | 16        | 32           | 256 bits     |
/// | AVX-512 | 32        | 64           | 512 bits     |
/// | NEON    | 8         | 16           | 128 bits     |
/// | CUDA    | 32        | 64           | Warp size    |
/// | Scalar  | 1         | 1            | N/A          |
///
/// # Example Implementation
///
/// ```ignore
/// use atlas_runtime::backend::ComputeBackend;
///
/// #[derive(Clone, Copy)]
/// pub struct ScalarBackend;
///
/// impl ComputeBackend for ScalarBackend {
///     const CRT_LANES: usize = 1;
///     const PACKED_LANES: usize = 1;
///
///     fn name(&self) -> &'static str {
///         "scalar"
///     }
///
///     #[inline(always)]
///     fn fma_scalar_crt_batch(&self, target: &mut [ResCRT], a: &[ResCRT], k: ResCRT) {
///         for (t, &a_val) in target.iter_mut().zip(a.iter()) {
///             *t = t.add(a_val.mul(k));
///         }
///     }
///
///     // ... implement other methods
/// }
/// ```
#[allow(async_fn_in_trait)]
pub trait ComputeBackend: Send + Sync + Clone {
    /// Number of CRT elements processed per SIMD operation.
    ///
    /// This is a compile-time constant used for loop unrolling and optimization.
    ///
    /// # Examples
    ///
    /// - AVX2: 16 (256 bits / 16 bits per ResCRT)
    /// - NEON: 8 (128 bits / 16 bits per ResCRT)
    /// - Scalar: 1 (no SIMD)
    /// - CUDA: 32 (warp size)
    const CRT_LANES: usize;

    /// Number of packed CRT elements per SIMD operation.
    ///
    /// Packed format uses 1-byte encoding instead of 2-byte, doubling throughput.
    ///
    /// # Examples
    ///
    /// - AVX2: 32 (256 bits / 8 bits per ResCRTPacked)
    /// - NEON: 16 (128 bits / 8 bits per ResCRTPacked)
    /// - Scalar: 1 (no SIMD)
    /// - CUDA: 64 (double warp size)
    const PACKED_LANES: usize;

    /// Backend name for diagnostics and logging.
    ///
    /// # Examples
    ///
    /// - "avx2"
    /// - "neon"
    /// - "cuda"
    /// - "scalar"
    fn name(&self) -> &'static str;

    // ===========================
    // CRT Operations (2-byte)
    // ===========================

    /// Fused multiply-add for CRT representation: `target[i] += a[i] * k`.
    ///
    /// Performs element-wise multiplication of `a` by scalar `k`, then adds to `target`.
    /// This is the core operation for matrix multiplication and many other computations.
    ///
    /// # Arguments
    ///
    /// * `target` - Destination slice (modified in-place)
    /// * `a` - Source slice (unchanged)
    /// * `k` - Scalar multiplier (broadcast to all elements)
    ///
    /// # CRT Arithmetic
    ///
    /// CRT representation uses mod-32 and mod-3 components:
    /// - `r32`: residue modulo 32 (5 bits)
    /// - `r3`: residue modulo 3 (2 bits)
    ///
    /// Combined, they represent values modulo 96 via Chinese Remainder Theorem.
    ///
    /// # Performance Requirements
    ///
    /// This is a hot path operation. Implementations must:
    /// - Be marked `#[inline(always)]`
    /// - Process `CRT_LANES` elements per iteration when possible
    /// - Handle remainders efficiently (masked operations for SIMD)
    ///
    /// # Example
    ///
    /// ```ignore
    /// let mut target = vec![ResCRT::from_val(10); 1000];
    /// let a = vec![ResCRT::from_val(5); 1000];
    /// let k = ResCRT::from_val(3);
    ///
    /// backend.fma_scalar_crt_batch(&mut target, &a, k);
    /// // target[i] is now 10 + (5 * 3) = 25 (mod 96)
    /// ```
    fn fma_scalar_crt_batch(&self, target: &mut [ResCRT], a: &[ResCRT], k: ResCRT);

    /// Addition for CRT representation: `target[i] += a[i]`.
    ///
    /// Performs element-wise addition of `a` to `target`.
    ///
    /// # Arguments
    ///
    /// * `target` - Destination slice (modified in-place)
    /// * `a` - Source slice (unchanged)
    ///
    /// # Performance Requirements
    ///
    /// - Be marked `#[inline(always)]`
    /// - Process `CRT_LANES` elements per iteration
    ///
    /// # Example
    ///
    /// ```ignore
    /// let mut target = vec![ResCRT::from_val(10); 1000];
    /// let a = vec![ResCRT::from_val(5); 1000];
    ///
    /// backend.add_crt_batch(&mut target, &a);
    /// // target[i] is now 15 (mod 96)
    /// ```
    fn add_crt_batch(&self, target: &mut [ResCRT], a: &[ResCRT]);

    /// Compute total budget (sum of all CRT values) for conservation tracking.
    ///
    /// Returns the sum of all elements in `data` as an `i64`. This is used by
    /// the executor to verify conservation laws are maintained during mutations.
    ///
    /// # Arguments
    ///
    /// * `data` - Slice of CRT values to sum
    ///
    /// # Returns
    ///
    /// Sum of all elements as `i64` (may be negative for signed representations).
    ///
    /// # Performance Requirements
    ///
    /// - Be marked `#[inline(always)]`
    /// - Use horizontal reduction for SIMD backends
    ///
    /// # Example
    ///
    /// ```ignore
    /// let data = vec![ResCRT::from_val(5); 1000];
    /// let budget = backend.total_budget_crt(&data);
    /// // budget = 5 * 1000 = 5000
    /// ```
    fn total_budget_crt(&self, data: &[ResCRT]) -> i64;

    /// Tracked FMA that returns the budget delta.
    ///
    /// Performs `fma_scalar_crt_batch` but also computes the change in total budget
    /// (difference between before and after). This is used for operations that need
    /// to track conservation changes.
    ///
    /// # Arguments
    ///
    /// * `target` - Destination slice (modified in-place)
    /// * `a` - Source slice (unchanged)
    /// * `k` - Scalar multiplier
    ///
    /// # Returns
    ///
    /// Budget delta (budget_after - budget_before).
    ///
    /// # Default Implementation
    ///
    /// Most backends can use the default implementation which calls:
    /// 1. `total_budget_crt(target)` - compute budget before
    /// 2. `fma_scalar_crt_batch(target, a, k)` - perform operation
    /// 3. `total_budget_crt(target)` - compute budget after
    /// 4. Return difference
    ///
    /// Optimized backends may provide a single-pass implementation.
    ///
    /// # Example
    ///
    /// ```ignore
    /// let mut target = vec![ResCRT::from_val(10); 1000];
    /// let a = vec![ResCRT::from_val(5); 1000];
    /// let k = ResCRT::from_val(3);
    ///
    /// let delta = backend.fma_scalar_crt_batch_tracked(&mut target, &a, k);
    /// // delta = (5 * 3) * 1000 = 15000
    /// ```
    fn fma_scalar_crt_batch_tracked(&self, target: &mut [ResCRT], a: &[ResCRT], k: ResCRT) -> i64 {
        let budget_before = self.total_budget_crt(target);
        self.fma_scalar_crt_batch(target, a, k);
        let budget_after = self.total_budget_crt(target);
        budget_after - budget_before
    }

    // ===========================
    // Packed Operations (1-byte)
    // ===========================

    /// Fused multiply-add for packed representation: `target[i] += a[i] * k`.
    ///
    /// Similar to `fma_scalar_crt_batch` but operates on packed format (1-byte encoding).
    /// Packed format trades some precision for 2× throughput.
    ///
    /// # Arguments
    ///
    /// * `target` - Destination slice (modified in-place)
    /// * `a` - Source slice (unchanged)
    /// * `k` - Scalar multiplier (broadcast to all elements)
    ///
    /// # Performance Requirements
    ///
    /// - Be marked `#[inline(always)]`
    /// - Process `PACKED_LANES` elements per iteration
    ///
    /// # Example
    ///
    /// ```ignore
    /// let mut target = vec![ResCRTPacked::from_val(10); 1000];
    /// let a = vec![ResCRTPacked::from_val(5); 1000];
    /// let k = ResCRTPacked::from_val(3);
    ///
    /// backend.fma_scalar_packed(&mut target, &a, k);
    /// // target[i] is now 10 + (5 * 3) = 25
    /// ```
    fn fma_scalar_packed(&self, target: &mut [ResCRTPacked], a: &[ResCRTPacked], k: ResCRTPacked);

    /// Addition for packed representation: `target[i] += a[i]`.
    ///
    /// Performs element-wise addition in packed format.
    ///
    /// # Arguments
    ///
    /// * `target` - Destination slice (modified in-place)
    /// * `a` - Source slice (unchanged)
    ///
    /// # Performance Requirements
    ///
    /// - Be marked `#[inline(always)]`
    /// - Process `PACKED_LANES` elements per iteration
    ///
    /// # Example
    ///
    /// ```ignore
    /// let mut target = vec![ResCRTPacked::from_val(10); 1000];
    /// let a = vec![ResCRTPacked::from_val(5); 1000];
    ///
    /// backend.add_packed_batch(&mut target, &a);
    /// // target[i] is now 15
    /// ```
    fn add_packed_batch(&self, target: &mut [ResCRTPacked], a: &[ResCRTPacked]);

    // ===========================
    // Async GPU Operations (Optional)
    // ===========================

    /// Async FMA for GPU backends (default: calls sync version).
    ///
    /// GPU backends should override this to provide asynchronous operations
    /// that overlap data transfers with computation.
    ///
    /// # Default Implementation
    ///
    /// CPU backends use the default which just calls the sync version.
    ///
    /// # GPU Backend Example
    ///
    /// ```ignore
    /// async fn fma_scalar_crt_batch_async(
    ///     &self,
    ///     target: &mut [ResCRT],
    ///     a: &[ResCRT],
    ///     k: ResCRT,
    /// ) {
    ///     // 1. Async copy to GPU
    ///     let d_target = self.device.alloc_and_copy_async(target).await;
    ///     let d_a = self.device.alloc_and_copy_async(a).await;
    ///
    ///     // 2. Launch kernel (non-blocking)
    ///     self.launch_fma_kernel(d_target, d_a, k);
    ///
    ///     // 3. Async copy back
    ///     d_target.copy_to_host_async(target).await;
    /// }
    /// ```
    #[inline(always)]
    #[allow(unused_variables)]
    async fn fma_scalar_crt_batch_async(&self, target: &mut [ResCRT], a: &[ResCRT], k: ResCRT) {
        self.fma_scalar_crt_batch(target, a, k)
    }

    /// Async packed FMA for GPU backends (default: calls sync version).
    ///
    /// See `fma_scalar_crt_batch_async` for details.
    #[inline(always)]
    #[allow(unused_variables)]
    async fn fma_scalar_packed_async(
        &self,
        target: &mut [ResCRTPacked],
        a: &[ResCRTPacked],
        k: ResCRTPacked,
    ) {
        self.fma_scalar_packed(target, a, k)
    }
}
