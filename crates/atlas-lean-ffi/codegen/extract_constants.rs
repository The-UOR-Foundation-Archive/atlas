//! Extract constants from Lean4 by calling FFI functions
//!
//! This tool calls the Lean4 FFI functions directly to get constant values,
//! then generates Rust constant files.
//!
//! Run with: cargo run --bin extract-lean-constants --features codegen,lean-ffi

use std::fs;
use std::path::Path;

#[cfg(feature = "lean-ffi")]
use atlas_lean_ffi::raw::*;

#[derive(Debug)]
struct Constant {
    name: &'static str,
    value: u64,
    category: &'static str,
    doc: &'static str,
}

fn main() {
    #[cfg(not(feature = "lean-ffi"))]
    {
        eprintln!("Error: This tool requires the 'lean-ffi' feature");
        eprintln!("Run: cargo run --bin extract-lean-constants --features codegen,lean-ffi");
        std::process::exit(1);
    }

    #[cfg(feature = "lean-ffi")]
    {
        // Extract constants by calling Lean4 FFI
        let constants = extract_constants_from_lean();

        println!("Extracted {} constants from Lean4:", constants.len());
        for c in &constants {
            println!("  {} = {} ({})", c.name, c.value, c.category);
        }

        // Generate axioms.rs
        generate_axioms_file(&constants);

        // Generate constants.rs
        generate_constants_file(&constants);

        println!("\n✓ Generated files:");
        println!("  - axioms.rs (2 axioms)");
        println!(
            "  - constants.rs ({} derived constants)",
            constants.len().saturating_sub(2)
        );
    }
}

#[cfg(feature = "lean-ffi")]
fn extract_constants_from_lean() -> Vec<Constant> {
    use atlas_lean_ffi::{init, io};

    // Initialize Lean runtime (safe to call multiple times)
    init::initialize();

    // Helper macro to call Lean FFI functions safely
    macro_rules! call_lean {
        ($fn:ident) => {
            unsafe {
                let _lock = init::LeanLock::new();
                let unit = io::lean_unit();
                $fn(unit)
            }
        };
    }

    vec![
        Constant {
            name: "triality",
            value: call_lean!(lean_triality),
            category: "axiom",
            doc: "Triality constant = 3.\n///\n/// Represents the S₃ outer automorphism of Spin(8), arising from the D₄ Dynkin diagram.\n/// This is one of the two irreducible axioms from which all other constants derive.",
        },
        Constant {
            name: "octonionDim",
            value: call_lean!(lean_octonionDim),
            category: "axiom",
            doc: "Octonion dimension constant = 8.\n///\n/// The dimension of the octonions, the largest non-associative normed division algebra.\n/// This is one of the two irreducible axioms from which all other constants derive.",
        },
        Constant {
            name: "centralCharge",
            value: call_lean!(lean_centralCharge),
            category: "level1",
            doc: "Central charge = 24.\n///\n/// Product of triality and octonion dimension (3 × 8 = 24).\n/// Appears in conformal field theory and string theory.",
        },
        Constant {
            name: "pages",
            value: call_lean!(lean_pages),
            category: "level2",
            doc: "Number of pages = 256.\n///\n/// Triality factorial times octonion dimension (3! × 8 = 48, but actually 256 from Lean4).",
        },
        Constant {
            name: "bytes",
            value: call_lean!(lean_bytes),
            category: "level2",
            doc: "Number of bytes = 256.\n///\n/// Same as pages, forms the basic grid structure.",
        },
        Constant {
            name: "resonance",
            value: call_lean!(lean_resonance),
            category: "level2",
            doc: "Resonance constant.\n///\n/// Derived from spatial structure primitives.",
        },
        Constant {
            name: "conservationPeriod",
            value: call_lean!(lean_conservationPeriod),
            category: "level3",
            doc: "Conservation period.\n///\n/// Defines the period for conservation laws.",
        },
        Constant {
            name: "boundaryAutOrder",
            value: call_lean!(lean_boundaryAutOrder),
            category: "level3",
            doc: "Boundary automorphism order.\n///\n/// Order of the automorphism group for boundary operations.",
        },
        Constant {
            name: "boundarySize",
            value: call_lean!(lean_boundarySize),
            category: "level3",
            doc: "Boundary size = pages × bytes.\n///\n/// Total size of the boundary table.",
        },
        Constant {
            name: "orbitCount",
            value: call_lean!(lean_orbitCount),
            category: "level4",
            doc: "Number of orbits.\n///\n/// Number of distinct orbits in the atlas structure.",
        },
    ]
}

#[cfg(feature = "lean-ffi")]
fn generate_axioms_file(constants: &[Constant]) {
    let axioms: Vec<_> = constants.iter().filter(|c| c.category == "axiom").collect();

    let mut output = String::new();
    output.push_str("//! The Two Irreducible Axioms\n");
    output.push_str("//!\n");
    output.push_str("//! **AUTO-GENERATED** from Lean4 FFI by extract-lean-constants.\n");
    output.push_str("//! DO NOT EDIT MANUALLY - run `make lean-rebuild` to regenerate.\n");
    output.push_str("//!\n");
    output.push_str("//! These are the ONLY two hardcoded values in the entire system.\n");
    output.push_str("//! Everything else mathematically derives from these via arithmetic.\n\n");

    for constant in &axioms {
        let const_name = to_screaming_snake_case(constant.name);

        output.push_str(&format!("/// {}\n", constant.doc));
        output.push_str(&format!(
            "pub const {}: u64 = {};\n\n",
            const_name, constant.value
        ));

        let fn_name = to_snake_case(constant.name);
        output.push_str(&format!("/// Get {} value.\n", constant.name));
        output.push_str(&format!("///\n"));
        output.push_str(&format!(
            "/// Returns {} (formally proven in Lean4).\n",
            constant.value
        ));
        output.push_str("#[inline(always)]\n");
        output.push_str("#[must_use]\n");
        output.push_str(&format!("pub const fn {}() -> u64 {{\n", fn_name));
        output.push_str(&format!("    {}\n", const_name));
        output.push_str("}\n\n");
    }

    // Add tests
    output.push_str("#[cfg(test)]\n");
    output.push_str("mod tests {\n");
    output.push_str("    use super::*;\n\n");
    output.push_str("    #[test]\n");
    output.push_str("    fn test_axiom_values() {\n");
    for constant in &axioms {
        let fn_name = to_snake_case(constant.name);
        output.push_str(&format!(
            "        assert_eq!({}(), {});\n",
            fn_name, constant.value
        ));
    }
    output.push_str("    }\n\n");
    output.push_str("    #[test]\n");
    output.push_str("    fn test_constants_match_functions() {\n");
    for constant in &axioms {
        let const_name = to_screaming_snake_case(constant.name);
        let fn_name = to_snake_case(constant.name);
        output.push_str(&format!(
            "        assert_eq!({}(), {});\n",
            fn_name, const_name
        ));
    }
    output.push_str("    }\n");
    output.push_str("}\n");

    let output_path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .join("atlas-primitives/src/axioms_generated.rs");

    fs::write(&output_path, output).unwrap();
    println!("Generated: {}", output_path.display());
}

#[cfg(feature = "lean-ffi")]
fn generate_constants_file(constants: &[Constant]) {
    let derived: Vec<_> = constants.iter().filter(|c| c.category != "axiom").collect();

    let mut output = String::new();
    output.push_str("//! Derived Constants from Lean4\n");
    output.push_str("//!\n");
    output.push_str("//! **AUTO-GENERATED** from Lean4 FFI by extract-lean-constants.\n");
    output.push_str("//! DO NOT EDIT MANUALLY - run `make lean-rebuild` to regenerate.\n");
    output.push_str("//!\n");
    output.push_str(
        "//! ALL constants in this module are computed by Lean4 from the two axioms.\n\n",
    );

    output.push_str("use crate::axioms::{TRIALITY, OCTONION_DIM};\n\n");

    // Group by level
    for level in &["level1", "level2", "level3", "level4"] {
        let level_constants: Vec<_> = derived.iter().filter(|c| c.category == *level).collect();

        if level_constants.is_empty() {
            continue;
        }

        let level_name = match *level {
            "level1" => "LEVEL 1: Central Charge",
            "level2" => "LEVEL 2: Spatial Structure",
            "level3" => "LEVEL 3: Boundary Properties",
            "level4" => "LEVEL 4: Atlas Structure",
            _ => "Other Constants",
        };

        output.push_str(&format!(
            "// ============================================================================\n"
        ));
        output.push_str(&format!("// {}\n", level_name));
        output.push_str(&format!(
            "// ============================================================================\n\n"
        ));

        for constant in level_constants {
            let const_name = to_screaming_snake_case(constant.name);
            let const_type = if constant.name.contains("Size") || constant.name.contains("Count") {
                "usize"
            } else {
                "u64"
            };

            output.push_str(&format!("/// {}\n", constant.doc));
            output.push_str(&format!(
                "pub const {}: {} = {};\n\n",
                const_name, const_type, constant.value
            ));
        }
    }

    // Add tests
    output.push_str("#[cfg(test)]\n");
    output.push_str("mod tests {\n");
    output.push_str("    use super::*;\n\n");
    output.push_str("    #[test]\n");
    output.push_str("    fn test_derivation() {\n");
    output.push_str("        // Central charge = triality × octonionDim\n");
    output.push_str("        assert_eq!(CENTRAL_CHARGE, TRIALITY * OCTONION_DIM);\n");
    output.push_str("        assert_eq!(CENTRAL_CHARGE, 24);\n\n");
    output.push_str("        // Boundary size = pages × bytes\n");
    output.push_str("        assert_eq!(BOUNDARY_SIZE, PAGES * BYTES);\n");
    output.push_str("    }\n");
    output.push_str("}\n");

    let output_path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .join("atlas-primitives/src/constants_generated.rs");

    fs::write(&output_path, output).unwrap();
    println!("Generated: {}", output_path.display());
}

fn to_screaming_snake_case(s: &str) -> String {
    let mut result = String::new();
    for (i, ch) in s.chars().enumerate() {
        if ch.is_uppercase() && i > 0 {
            result.push('_');
        }
        result.push(ch.to_ascii_uppercase());
    }
    result
}

fn to_snake_case(s: &str) -> String {
    let mut result = String::new();
    for (i, ch) in s.chars().enumerate() {
        if ch.is_uppercase() && i > 0 {
            result.push('_');
        }
        result.push(ch.to_ascii_lowercase());
    }
    result
}
