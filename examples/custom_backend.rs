//! Custom Backend Example
//!
//! This example demonstrates how to implement a custom `ComputeBackend` for atlas-runtime.
//! We'll create a "DebugBackend" that logs all operations for educational purposes.

use atlas_runtime::atlas_core::crt::ResCRT;
use atlas_runtime::atlas_core::crt_packed::ResCRTPacked;
use atlas_runtime::backend::ComputeBackend;
use atlas_runtime::Executor;

/// A debug backend that logs all operations.
///
/// This backend delegates to ScalarBackend but logs every operation,
/// making it useful for understanding the execution flow.
#[derive(Clone, Copy, Debug)]
pub struct DebugBackend {
    /// Enable verbose logging
    verbose: bool,
}

impl DebugBackend {
    pub fn new(verbose: bool) -> Self {
        Self { verbose }
    }
}

impl ComputeBackend for DebugBackend {
    const CRT_LANES: usize = 1;
    const PACKED_LANES: usize = 1;

    fn name(&self) -> &'static str {
        "debug"
    }

    #[inline]
    fn fma_scalar_crt_batch(&self, target: &mut [ResCRT], a: &[ResCRT], k: ResCRT) {
        let len = target.len();
        let verbose_detail = self.verbose && len <= 5;

        if self.verbose {
            println!(
                "[DebugBackend] fma_scalar_crt_batch: {} elements, k={}",
                len,
                k.to_val()
            );
        }

        // Delegate to scalar implementation
        for (t, &a_val) in target.iter_mut().zip(a.iter()) {
            let old_val = t.to_val();
            *t = t.add(a_val.mul(k));

            if verbose_detail {
                println!(
                    "  [{old_val}] += [{a_val}] * [{k}] = [{new_val}]",
                    old_val = old_val,
                    a_val = a_val.to_val(),
                    k = k.to_val(),
                    new_val = t.to_val()
                );
            }
        }
    }

    #[inline]
    fn add_crt_batch(&self, target: &mut [ResCRT], a: &[ResCRT]) {
        if self.verbose {
            println!("[DebugBackend] add_crt_batch: {} elements", target.len());
        }

        for (t, &a_val) in target.iter_mut().zip(a.iter()) {
            *t = t.add(a_val);
        }
    }

    #[inline]
    fn total_budget_crt(&self, data: &[ResCRT]) -> i64 {
        let budget: i64 = data.iter().map(|&x| x.to_val() as i64).sum();

        if self.verbose {
            println!(
                "[DebugBackend] total_budget_crt: {} elements, budget={}",
                data.len(),
                budget
            );
        }

        budget
    }

    #[inline]
    fn fma_scalar_packed(
        &self,
        target: &mut [ResCRTPacked],
        a: &[ResCRTPacked],
        k: ResCRTPacked,
    ) {
        if self.verbose {
            println!(
                "[DebugBackend] fma_scalar_packed: {} elements, k={}",
                target.len(),
                k.to_val()
            );
        }

        for (t, &a_val) in target.iter_mut().zip(a.iter()) {
            let t_crt = t.to_crt();
            let a_crt = a_val.to_crt();
            let k_crt = k.to_crt();
            let result = t_crt.add(a_crt.mul(k_crt));
            *t = ResCRTPacked::from_crt(result);
        }
    }

    #[inline]
    fn add_packed_batch(&self, target: &mut [ResCRTPacked], a: &[ResCRTPacked]) {
        if self.verbose {
            println!(
                "[DebugBackend] add_packed_batch: {} elements",
                target.len()
            );
        }

        for (t, &a_val) in target.iter_mut().zip(a.iter()) {
            let t_crt = t.to_crt();
            let a_crt = a_val.to_crt();
            let result = t_crt.add(a_crt);
            *t = ResCRTPacked::from_crt(result);
        }
    }
}

fn main() {
    println!("=== Custom Backend Example ===\n");

    // Example 1: Basic usage with DebugBackend
    println!("Example 1: Basic Debug Backend");
    println!("-------------------------------");

    let backend = DebugBackend::new(true); // verbose = true
    println!("Backend name: {}", backend.name());
    println!("CRT lanes: {}", DebugBackend::CRT_LANES);
    println!("Packed lanes: {}\n", DebugBackend::PACKED_LANES);

    // Create small test data
    let mut target = vec![ResCRT::from_val(10), ResCRT::from_val(20)];
    let a = vec![ResCRT::from_val(5), ResCRT::from_val(6)];
    let k = ResCRT::from_val(3);

    println!("Before FMA:");
    println!("  target: {:?}", target.iter().map(|x| x.to_val()).collect::<Vec<_>>());
    println!("  a:      {:?}", a.iter().map(|x| x.to_val()).collect::<Vec<_>>());
    println!("  k:      {}\n", k.to_val());

    backend.fma_scalar_crt_batch(&mut target, &a, k);

    println!("\nAfter FMA:");
    println!("  target: {:?}", target.iter().map(|x| x.to_val()).collect::<Vec<_>>());
    println!("  Expected: [10 + 5*3 = 25, 20 + 6*3 = 38]\n");

    // Example 2: Using DebugBackend with Executor
    println!("\nExample 2: DebugBackend with Executor");
    println!("-------------------------------------");

    let executor = Executor::with_backend(DebugBackend::new(false)); // verbose = false
    println!("Created executor with DebugBackend");
    println!("Backend: {}", executor.backend.name());

    // Example 3: Conservation law verification
    println!("\nExample 3: Conservation Law with DebugBackend");
    println!("---------------------------------------------");

    let backend = DebugBackend::new(true);
    let mut data = vec![ResCRT::from_val(10); 5];

    let budget_before = backend.total_budget_crt(&data);
    println!("\nBudget before: {}", budget_before);

    let a = vec![ResCRT::from_val(5); 5];
    let k = ResCRT::from_val(2);
    backend.fma_scalar_crt_batch(&mut data, &a, k);

    let budget_after = backend.total_budget_crt(&data);
    println!("\nBudget after: {}", budget_after);
    println!(
        "Delta: {} (expected: {} * {} * {} = {})",
        budget_after - budget_before,
        a[0].to_val(),
        k.to_val(),
        data.len(),
        a[0].to_val() as i64 * k.to_val() as i64 * data.len() as i64
    );

    // Example 4: Tracked FMA
    println!("\nExample 4: Tracked FMA");
    println!("---------------------");

    let backend = DebugBackend::new(false);
    let mut target = vec![ResCRT::from_val(1); 100];
    let a = vec![ResCRT::from_val(2); 100];
    let k = ResCRT::from_val(3);

    let delta = backend.fma_scalar_crt_batch_tracked(&mut target, &a, k);
    println!("Tracked FMA delta: {}", delta);
    println!(
        "Expected: {} * {} * {} = {}",
        2,
        3,
        100,
        2 * 3 * 100
    );

    // Example 5: Packed operations
    println!("\nExample 5: Packed Operations");
    println!("----------------------------");

    let backend = DebugBackend::new(true);
    let mut target_packed = vec![
        ResCRTPacked::from_val(10),
        ResCRTPacked::from_val(20),
    ];
    let a_packed = vec![
        ResCRTPacked::from_val(5),
        ResCRTPacked::from_val(6),
    ];
    let k_packed = ResCRTPacked::from_val(3);

    println!("Before packed FMA:");
    println!(
        "  target: {:?}",
        target_packed.iter().map(|x| x.to_val()).collect::<Vec<_>>()
    );

    backend.fma_scalar_packed(&mut target_packed, &a_packed, k_packed);

    println!("\nAfter packed FMA:");
    println!(
        "  target: {:?}",
        target_packed.iter().map(|x| x.to_val()).collect::<Vec<_>>()
    );

    println!("\n=== Example Complete ===");
}
