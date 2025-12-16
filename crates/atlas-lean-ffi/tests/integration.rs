//! Integration tests for atlas-lean-ffi
//!
//! These tests verify:
//! - Pre-generated C files are present and complete (always runs)
//! - Build works without Lean4 installation (always runs)
//! - FFI functions work correctly (requires `lean-ffi` feature + Lean4 runtime)
//! - Thread safety is maintained (requires `lean-ffi` feature + Lean4 runtime)
//!
//! ## Running FFI Tests
//!
//! FFI tests require Lean4 runtime to be installed and LD_LIBRARY_PATH set:
//!
//! ```bash
//! # Install Lean4
//! curl https://raw.githubusercontent.com/leanprover/elan/master/elan-init.sh -sSf | sh
//!
//! # Run FFI tests
//! LD_LIBRARY_PATH=$(lean --print-libdir) cargo test -p atlas-lean-ffi --features lean-ffi
//! ```

use std::path::PathBuf;

#[test]
fn test_pregenerated_files_exist() {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let lean_generated = manifest_dir.join("lean_generated/ComputationalCosmos");

    assert!(
        lean_generated.exists(),
        "Pre-generated directory must exist: {}",
        lean_generated.display()
    );

    // Check for key directories
    let expected_dirs = [
        "Foundation",
        "DerivedConstants",
        "CategoryTheory",
        "GroupTheory",
        "SelfReference",
        "Tier1",
        "Tier2",
        "Tier3",
    ];

    for dir in &expected_dirs {
        let path = lean_generated.join(dir);
        assert!(
            path.exists(),
            "Expected directory must exist: {}",
            path.display()
        );
    }
}

#[test]
fn test_pregenerated_files_count() {
    use walkdir::WalkDir;

    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let lean_generated = manifest_dir.join("lean_generated");

    let c_files: Vec<_> = WalkDir::new(&lean_generated)
        .into_iter()
        .filter_map(|e| e.ok())
        .filter(|e| e.path().extension().is_some_and(|ext| ext == "c"))
        .collect();

    assert_eq!(
        c_files.len(),
        28,
        "Expected exactly 28 C files, found {}. Files: {:?}",
        c_files.len(),
        c_files.iter().map(|e| e.path()).collect::<Vec<_>>()
    );
}

#[test]
fn test_pregenerated_files_not_empty() {
    use walkdir::WalkDir;

    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let lean_generated = manifest_dir.join("lean_generated");

    for entry in WalkDir::new(&lean_generated)
        .into_iter()
        .filter_map(|e| e.ok())
        .filter(|e| e.path().extension().is_some_and(|ext| ext == "c"))
    {
        let metadata = std::fs::metadata(entry.path()).expect("Failed to read file metadata");

        assert!(
            metadata.len() > 0,
            "C file must not be empty: {}",
            entry.path().display()
        );

        // Check file is at least 100 bytes (reasonable minimum for generated C)
        assert!(
            metadata.len() > 100,
            "C file suspiciously small ({}): {}",
            metadata.len(),
            entry.path().display()
        );
    }
}

#[cfg(feature = "lean-ffi")]
mod ffi_tests {
    use super::*;
    use atlas_lean_ffi::{init, io, raw};
    use std::sync::{Arc, Barrier, Once};
    use std::thread;

    static INIT: Once = Once::new();

    fn ensure_initialized() {
        INIT.call_once(|| {
            init::initialize();
        });
    }

    #[test]
    fn test_initialization() {
        init::initialize();
        assert!(init::is_initialized(), "Lean runtime should be initialized");

        // Safe to call multiple times
        init::initialize();
        assert!(init::is_initialized());
    }

    #[test]
    fn test_axiom_constants() {
        ensure_initialized();

        let _lock = init::LeanLock::new();
        unsafe {
            let unit = io::lean_unit();

            // Test Foundation axioms
            let triality = raw::lean_triality(unit);
            assert_eq!(triality, 3, "Triality axiom must equal 3");

            let octonion_dim = raw::lean_octonionDim(unit);
            assert_eq!(octonion_dim, 8, "Octonion dimension must equal 8");
        }
    }

    #[test]
    fn test_derived_constants_level1() {
        ensure_initialized();

        let _lock = init::LeanLock::new();
        unsafe {
            let unit = io::lean_unit();

            let central_charge = raw::lean_centralCharge(unit);
            assert_eq!(central_charge, 24, "Central charge must equal 24");
        }
    }

    #[test]
    fn test_derived_constants_level2() {
        ensure_initialized();

        let _lock = init::LeanLock::new();
        unsafe {
            let unit = io::lean_unit();

            let pages = raw::lean_pages(unit);
            assert_eq!(pages, 48, "Pages must equal 48");

            let bytes = raw::lean_bytes(unit);
            assert_eq!(bytes, 256, "Bytes must equal 256");

            let resonance = raw::lean_resonance(unit);
            assert_eq!(resonance, 3145728, "Resonance must equal 3145728");
        }
    }

    #[test]
    fn test_derived_constants_level3() {
        ensure_initialized();

        let _lock = init::LeanLock::new();
        unsafe {
            let unit = io::lean_unit();

            let conservation_period = raw::lean_conservationPeriod(unit);
            assert_eq!(conservation_period, 96, "Conservation period must equal 96");

            let boundary_aut_order = raw::lean_boundaryAutOrder(unit);
            assert_eq!(
                boundary_aut_order, 244823040,
                "Boundary automorphism order must equal 244823040"
            );

            let boundary_size = raw::lean_boundarySize(unit);
            assert_eq!(boundary_size, 12288, "Boundary size must equal 12288");
        }
    }

    #[test]
    fn test_derived_constants_level4() {
        ensure_initialized();

        let _lock = init::LeanLock::new();
        unsafe {
            let unit = io::lean_unit();

            let orbit_count = raw::lean_orbitCount(unit);
            assert_eq!(orbit_count, 513, "Orbit count must equal 513");
        }
    }

    #[test]
    fn test_compute_orbit() {
        ensure_initialized();

        let _lock = init::LeanLock::new();
        unsafe {
            let unit = io::lean_unit();

            let orbit = raw::lean_computeOrbit(unit);
            // The orbit computation should return a value derived from axioms
            assert!(orbit > 0, "Computed orbit must be positive");
        }
    }

    #[test]
    fn test_boundary_operations_basic() {
        ensure_initialized();

        unsafe {
            // boundary_set and boundary_get handle locking internally
            // Test basic set and get
            io::boundary_set(0, 0, 42);
            let value = io::boundary_get(0, 0);
            assert_eq!(value, 42, "Boundary value should match what was set");

            // Test different location
            io::boundary_set(1, 5, 99);
            let value2 = io::boundary_get(1, 5);
            assert_eq!(value2, 99, "Different boundary location should work");

            // Verify first location unchanged
            let value1_again = io::boundary_get(0, 0);
            assert_eq!(value1_again, 42, "Previous value should be unchanged");
        }
    }

    #[test]
    fn test_boundary_operations_all_pages() {
        ensure_initialized();

        unsafe {
            // boundary_set and boundary_get handle locking internally
            // Test first and last valid pages
            io::boundary_set(0, 0, 11);
            io::boundary_set(47, 255, 22);

            assert_eq!(io::boundary_get(0, 0), 11);
            assert_eq!(io::boundary_get(47, 255), 22);
        }
    }

    #[test]
    fn test_boundary_operations_modulo_96() {
        ensure_initialized();

        unsafe {
            // boundary_set and boundary_get handle locking internally
            // Values should be taken modulo 96
            io::boundary_set(0, 0, 96);
            assert_eq!(io::boundary_get(0, 0), 0, "96 mod 96 = 0");

            io::boundary_set(0, 1, 97);
            assert_eq!(io::boundary_get(0, 1), 1, "97 mod 96 = 1");

            io::boundary_set(0, 2, 200);
            assert_eq!(io::boundary_get(0, 2), 8, "200 mod 96 = 8");
        }
    }

    #[test]
    fn test_thread_safety_concurrent_reads() {
        ensure_initialized();

        const NUM_THREADS: usize = 10;
        const READS_PER_THREAD: usize = 100;

        let _lock = init::LeanLock::new();
        unsafe {
            // Set up test values
            for page in 0..10 {
                io::boundary_set(page, 0, page);
            }

            let barrier = Arc::new(Barrier::new(NUM_THREADS));
            let handles: Vec<_> = (0..NUM_THREADS)
                .map(|thread_id| {
                    let barrier = Arc::clone(&barrier);
                    thread::spawn(move || {
                        // Wait for all threads to be ready
                        barrier.wait();

                        // Perform many concurrent reads
                        for _ in 0..READS_PER_THREAD {
                            for page in 0..10 {
                                let value = io::boundary_get(page, 0);
                                assert_eq!(
                                    value, page,
                                    "Thread {} read incorrect value from page {}",
                                    thread_id, page
                                );
                            }
                        }
                    })
                })
                .collect();

            for handle in handles {
                handle.join().expect("Thread panicked");
            }
        }
    }

    #[test]
    fn test_thread_safety_concurrent_writes() {
        ensure_initialized();

        const NUM_THREADS: usize = 10;
        const WRITES_PER_THREAD: usize = 50;

        let _lock = init::LeanLock::new();
        unsafe {
            // Each thread writes to its own page
            let barrier = Arc::new(Barrier::new(NUM_THREADS));
            let handles: Vec<_> = (0..NUM_THREADS)
                .map(|thread_id| {
                    let barrier = Arc::clone(&barrier);
                    thread::spawn(move || {
                        barrier.wait();

                        let page = thread_id as u64;
                        for i in 0..WRITES_PER_THREAD {
                            io::boundary_set(page, 0, (i % 96) as u64);
                            let value = io::boundary_get(page, 0);
                            assert_eq!(value, (i % 96) as u64);
                        }
                    })
                })
                .collect();

            for handle in handles {
                handle.join().expect("Thread panicked");
            }
        }
    }

    #[test]
    fn test_thread_safety_mixed_operations() {
        ensure_initialized();

        const NUM_THREADS: usize = 20;
        const OPS_PER_THREAD: usize = 100;

        let _lock = init::LeanLock::new();
        unsafe {
            // Initialize a test value
            io::boundary_set(10, 0, 50);

            let barrier = Arc::new(Barrier::new(NUM_THREADS));
            let handles: Vec<_> = (0..NUM_THREADS)
                .map(|thread_id| {
                    let barrier = Arc::clone(&barrier);
                    thread::spawn(move || {
                        barrier.wait();

                        for i in 0..OPS_PER_THREAD {
                            if thread_id % 2 == 0 {
                                // Even threads: read
                                let _ = io::boundary_get(10, 0);
                            } else {
                                // Odd threads: write
                                io::boundary_set(10, 0, ((i + thread_id) % 96) as u64);
                            }
                        }
                    })
                })
                .collect();

            for handle in handles {
                handle.join().expect("Thread panicked");
            }

            // Should complete without crashes or deadlocks
        }
    }

    #[test]
    fn test_lean_lock_guard_basic() {
        ensure_initialized();

        // Test that lock can be acquired
        let _lock = init::LeanLock::new();
        // Lock released automatically when _lock goes out of scope
    }

    #[test]
    fn test_lean_lock_guard_sequential() {
        ensure_initialized();

        let _lock = init::LeanLock::new();
        unsafe {
            // Test sequential lock acquisitions
            {
                let _lock1 = init::LeanLock::new();
                io::boundary_set(0, 0, 10);
            }
            {
                let _lock2 = init::LeanLock::new();
                let value = io::boundary_get(0, 0);
                assert_eq!(value, 10);
            }
        }
    }

    #[test]
    fn test_lean_lock_try_timeout() {
        ensure_initialized();

        // Should successfully acquire immediately
        let lock = init::LeanLock::try_new_timeout_ms(1000);
        assert!(lock.is_some(), "Should acquire uncontended lock");
        drop(lock);

        // Test timeout behavior by holding lock in another thread
        let (tx, rx) = std::sync::mpsc::channel();
        let handle = thread::spawn(move || {
            let _lock = init::LeanLock::new();
            tx.send(()).unwrap();
            thread::sleep(std::time::Duration::from_millis(100));
        });

        // Wait for other thread to acquire lock
        rx.recv().unwrap();

        // Try to acquire with short timeout - should fail
        let lock = init::LeanLock::try_new_timeout_ms(10);
        assert!(
            lock.is_none(),
            "Should timeout when lock is held by another thread"
        );

        handle.join().unwrap();
    }

    #[test]
    fn test_constants_are_consistent() {
        ensure_initialized();

        let _lock = init::LeanLock::new();
        unsafe {
            let unit = io::lean_unit();

            // Verify derived relationships
            let triality = raw::lean_triality(unit);
            let octonion_dim = raw::lean_octonionDim(unit);
            let central_charge = raw::lean_centralCharge(unit);

            // Central charge = 3 * octonion_dim (24 = 3 * 8)
            assert_eq!(
                central_charge,
                triality * octonion_dim,
                "Central charge should equal triality * octonion_dim"
            );

            let pages = raw::lean_pages(unit);
            let bytes = raw::lean_bytes(unit);
            let boundary_size = raw::lean_boundarySize(unit);

            // Boundary size = pages * bytes (12288 = 48 * 256)
            assert_eq!(
                boundary_size,
                pages * bytes,
                "Boundary size should equal pages * bytes"
            );
        }
    }

    #[test]
    fn test_multiple_initializations_safe() {
        // Initialize multiple times in sequence
        for _ in 0..5 {
            init::initialize();
            assert!(init::is_initialized());
        }

        // Initialize from multiple threads concurrently
        let handles: Vec<_> = (0..10)
            .map(|_| {
                thread::spawn(|| {
                    init::initialize();
                    assert!(init::is_initialized());
                })
            })
            .collect();

        for handle in handles {
            handle.join().expect("Thread panicked");
        }
    }
}

#[test]
fn test_crate_compiles_without_feature() {
    // This test verifies the crate compiles even without lean-ffi feature
    // Just by existing and running, it proves this works
}

#[test]
fn test_csrc_wrappers_exist() {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let wrappers = manifest_dir.join("csrc/lean_wrappers.c");

    assert!(
        wrappers.exists(),
        "Hand-written C wrappers must exist: {}",
        wrappers.display()
    );

    let metadata = std::fs::metadata(&wrappers).expect("Failed to read wrappers file");
    assert!(
        metadata.len() > 1000,
        "Wrappers file seems too small: {} bytes",
        metadata.len()
    );
}

#[test]
fn test_threading_doc_exists() {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let threading_md = manifest_dir.join("THREADING.md");

    assert!(
        threading_md.exists(),
        "THREADING.md documentation must exist: {}",
        threading_md.display()
    );

    let content = std::fs::read_to_string(&threading_md).expect("Failed to read THREADING.md");

    // Verify key sections exist
    assert!(content.contains("Thread Safety"));
    assert!(content.contains("mutex"));
    assert!(content.contains("LeanLock"));
}

#[test]
fn test_readme_exists() {
    let manifest_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    let readme = manifest_dir.join("README.md");

    assert!(
        readme.exists(),
        "README.md must exist: {}",
        readme.display()
    );

    let content = std::fs::read_to_string(&readme).expect("Failed to read README.md");

    // Verify key sections
    assert!(content.contains("Pre-Generated C Files"));
    assert!(content.contains("Thread Safety"));
    assert!(content.contains("make lean-rebuild"));
    assert!(content.contains("Build Modes"));
}
