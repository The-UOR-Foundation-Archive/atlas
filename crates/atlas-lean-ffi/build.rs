use std::env;
use std::path::PathBuf;
use std::process::Command;
use walkdir::WalkDir;

fn main() {
    println!("cargo:rerun-if-changed=build.rs");

    // Skip Lean build for WASM and other unsupported targets
    let target = env::var("TARGET").unwrap_or_default();
    if target.contains("wasm") || target.contains("emscripten") {
        println!(
            "cargo:warning=Skipping Lean4 build for unsupported target: {}",
            target
        );
        return;
    }

    // Check if lean-ffi feature is enabled via environment variable
    // Cargo sets CARGO_FEATURE_<name> for each enabled feature (uppercase with underscores)
    let lean_ffi_enabled = env::var("CARGO_FEATURE_LEAN_FFI").is_ok();

    if lean_ffi_enabled {
        build_lean_ffi();
    } else {
        println!("cargo:warning=Building without Lean4 FFI (lean-ffi feature not enabled)");
        println!("cargo:warning=Stub implementations will be used instead");
    }
}

/// Check if pre-generated C files exist in the IR directory
fn c_files_exist(lean_ir_path: &PathBuf) -> bool {
    if !lean_ir_path.exists() {
        return false;
    }

    // Check if there's at least one .c file
    WalkDir::new(lean_ir_path)
        .into_iter()
        .filter_map(|e| e.ok())
        .any(|e| e.path().extension().is_some_and(|ext| ext == "c"))
}

/// Check if Lean source files are newer than generated C files
fn lean_sources_changed(lean_dir: &PathBuf, lean_ir_path: &PathBuf) -> bool {
    // Get the modification time of the newest C file
    let mut newest_c_time: Option<std::time::SystemTime> = None;
    for entry in WalkDir::new(lean_ir_path)
        .into_iter()
        .filter_map(|e| e.ok())
        .filter(|e| e.path().extension().is_some_and(|ext| ext == "c"))
    {
        if let Ok(metadata) = entry.metadata() {
            if let Ok(modified) = metadata.modified() {
                newest_c_time = Some(match newest_c_time {
                    Some(current) => current.max(modified),
                    None => modified,
                });
            }
        }
    }

    let Some(c_time) = newest_c_time else {
        // No C files found, need to regenerate
        return true;
    };

    // Check if any .lean file is newer than the C files
    for entry in WalkDir::new(lean_dir)
        .into_iter()
        .filter_map(|e| e.ok())
        .filter(|e| e.path().extension().is_some_and(|ext| ext == "lean"))
    {
        // Skip .lake directory
        if entry.path().to_string_lossy().contains(".lake") {
            continue;
        }

        if let Ok(metadata) = entry.metadata() {
            if let Ok(modified) = metadata.modified() {
                if modified > c_time {
                    println!(
                        "cargo:warning=Lean source file changed: {}",
                        entry.path().display()
                    );
                    return true;
                }
            }
        }
    }

    false
}

fn build_lean_ffi() {
    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let workspace_root = manifest_dir
        .parent()
        .and_then(|p| p.parent())
        .expect("Failed to find workspace root");

    let lean_dir = workspace_root.join("lean");
    let lean_ir_path = lean_dir.join(".lake/build/ir");

    // Only trigger rerun if lean sources change (not always)
    for entry in WalkDir::new(&lean_dir)
        .max_depth(5)
        .into_iter()
        .filter_map(|e| e.ok())
        .filter(|e| e.path().extension().is_some_and(|ext| ext == "lean"))
    {
        // Skip .lake directory
        if !entry.path().to_string_lossy().contains(".lake") {
            println!("cargo:rerun-if-changed={}", entry.path().display());
        }
    }

    // Check if we need to regenerate C files
    let need_rebuild =
        !c_files_exist(&lean_ir_path) || lean_sources_changed(&lean_dir, &lean_ir_path);

    if need_rebuild {
        println!("cargo:warning=Lean4 C files need regeneration, running lake build...");
        run_lake_build(&lean_dir);
    } else {
        println!("cargo:warning=Using pre-generated Lean4 C files (no changes detected)");
    }

    // Now compile the C files (this always happens)
    compile_lean_c_files(&lean_ir_path);
}

fn run_lake_build(lean_dir: &PathBuf) {
    // Check Lean4 installation
    // Run from lean_dir so elan can find lean-toolchain file
    let lean_version = Command::new("lean")
        .arg("--version")
        .current_dir(lean_dir)
        .output()
        .expect("Failed to execute 'lean --version'. Is Lean4 installed? If you have pre-generated C files, this error may indicate Lean source changes require regeneration.");

    if !lean_version.status.success() {
        panic!(
            "Lean4 is not installed or not in PATH. \
            If you have pre-generated C files and haven't changed Lean sources, \
            this is unexpected. Check if .lake/build/ir/*.c files exist."
        );
    }

    println!(
        "cargo:warning=Lean4 version: {}",
        String::from_utf8_lossy(&lean_version.stdout).trim()
    );

    if !lean_dir.exists() {
        panic!("Lean source directory not found at {}", lean_dir.display());
    }

    let lake_build = Command::new("lake")
        .arg("build")
        .current_dir(lean_dir)
        .status()
        .expect("Failed to run 'lake build'");

    if !lake_build.success() {
        panic!("lake build failed - check Lean4 source for errors");
    }
}

fn compile_lean_c_files(lean_ir_path: &PathBuf) {
    // Get Lean runtime paths
    // Set working directory to lean/ so elan can find lean-toolchain file
    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let workspace_root = manifest_dir
        .parent()
        .and_then(|p| p.parent())
        .expect("Failed to find workspace root");
    let lean_dir = workspace_root.join("lean");

    let lean_lib = Command::new("lean")
        .arg("--print-libdir")
        .current_dir(&lean_dir)
        .output()
        .expect("Failed to get Lean lib directory. Lean4 installation required for linking.");

    let lean_libdir = String::from_utf8_lossy(&lean_lib.stdout).trim().to_string();

    println!("cargo:rustc-link-search=native={}", lean_libdir);
    println!("cargo:rustc-link-lib=dylib=leanshared");

    // Get Lean include directory
    let lean_include = PathBuf::from(&lean_libdir)
        .parent()
        .and_then(|p| p.parent())
        .expect("Failed to get Lean root directory")
        .join("include");

    if !lean_include.exists() {
        panic!(
            "Lean include directory not found at {}",
            lean_include.display()
        );
    }

    if !lean_ir_path.exists() {
        panic!("Lean4 IR directory not found at {}", lean_ir_path.display());
    }

    println!("cargo:warning=Compiling Lean4 C files...");

    let mut build = cc::Build::new();
    build.include(&lean_include);

    // Find all .c files in the IR directory
    let mut c_file_count = 0;
    for entry in WalkDir::new(lean_ir_path)
        .into_iter()
        .filter_map(|e| e.ok())
        .filter(|e| e.path().extension().is_some_and(|ext| ext == "c"))
    {
        build.file(entry.path());
        c_file_count += 1;
    }

    if c_file_count == 0 {
        panic!("No C files found in Lean4 IR directory");
    }

    println!("cargo:warning=Found {} C files to compile", c_file_count);

    // Compile all C files into a static library
    build.warnings(false); // Lean generated code may have warnings
    build.compile("computationalcosmos");

    println!("cargo:warning=Successfully compiled Lean4 C files");

    // Compile Lean runtime wrappers
    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let mut wrapper_build = cc::Build::new();
    wrapper_build.include(&lean_include);
    wrapper_build.file(manifest_dir.join("csrc/lean_wrappers.c"));
    wrapper_build.warnings(false);
    wrapper_build.compile("leanwrappers");

    println!("cargo:warning=Successfully compiled Lean wrapper functions");

    // Generate FFI bindings with bindgen
    let bindings = bindgen::Builder::default()
        .header_contents(
            "lean_wrapper.h",
            r#"
            #include <lean/lean.h>

            // External declarations for exported Lean functions
            // All functions take lean_object* (Unit) parameter

            // Axioms
            extern uint64_t lean_triality(lean_object*);
            extern uint64_t lean_octonionDim(lean_object*);

            // Level 1 constants
            extern uint64_t lean_centralCharge(lean_object*);

            // Level 2 constants
            extern uint64_t lean_pages(lean_object*);
            extern uint64_t lean_bytes(lean_object*);
            extern uint64_t lean_resonance(lean_object*);

            // Level 3 constants
            extern uint64_t lean_conservationPeriod(lean_object*);
            extern uint64_t lean_boundaryAutOrder(lean_object*);
            extern uint64_t lean_boundarySize(lean_object*);

            // Level 4 constants
            extern uint64_t lean_orbitCount(lean_object*);

            // Atlas operations
            extern uint64_t lean_computeOrbit(lean_object*);

            // Boundary operations (IO-based)
            extern lean_object* lean_boundaryGet(uint64_t page, uint64_t byte, lean_object* world);
            extern lean_object* lean_boundarySet(uint64_t page, uint64_t byte, uint64_t value, lean_object* world);
            "#,
        )
        .clang_arg(format!("-I{}", lean_include.display()))
        .parse_callbacks(Box::new(bindgen::CargoCallbacks::new()))
        .allowlist_function("lean_.*")
        .allowlist_type("lean_.*")
        .generate()
        .expect("Unable to generate bindings");

    let out_path = PathBuf::from(env::var("OUT_DIR").unwrap());
    bindings
        .write_to_file(out_path.join("bindings.rs"))
        .expect("Couldn't write bindings!");

    println!(
        "cargo:warning=FFI bindings generated at {}",
        out_path.join("bindings.rs").display()
    );
}
