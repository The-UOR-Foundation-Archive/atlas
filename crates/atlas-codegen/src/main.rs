//! cosmos-codegen: Lean4 to Rust code generator for the Computational Cosmos
//!
//! This tool extracts definitions from Lean4 proofs and generates Rust code
//! that forms the immutable foundation of the Computational Cosmos runtime.
//!
//! # Architecture
//!
//! ```text
//! Lean4 Sources (.lean files)
//!         │
//!         ▼
//!    lean_parser.rs  (Extract definitions)
//!         │
//!         ▼
//!       ir.rs        (Intermediate representation)
//!         │
//!         ▼
//!    emit_rust.rs    (Generate Rust code)
//!         │
//!         ▼
//! cosmos-core/src/generated/
//! ```

mod emit_rust;
mod extract;
mod ir;
mod lean_parser;

use anyhow::{Context, Result};
use clap::Parser;
use std::path::PathBuf;

/// Lean4 to Rust code generator for the Computational Cosmos
#[derive(Parser, Debug)]
#[command(name = "cosmos-codegen")]
#[command(about = "Generate Rust code from Lean4 proofs", long_about = None)]
struct Args {
    /// Path to the Lean4 ComputationalCosmos directory
    #[arg(short, long, default_value = "../lean4/ComputationalCosmos")]
    input: PathBuf,

    /// Output directory for generated Rust code
    #[arg(short, long, default_value = "../cosmos-core/src/generated")]
    output: PathBuf,

    /// Verbose output
    #[arg(short, long)]
    verbose: bool,
}

fn main() -> Result<()> {
    let args = Args::parse();

    if args.verbose {
        println!("cosmos-codegen: Lean4 → Rust generator");
        println!("  Input:  {}", args.input.display());
        println!("  Output: {}", args.output.display());
    }

    // Phase 1: Extract definitions from Lean4
    if args.verbose {
        println!("\n[1/3] Extracting definitions from Lean4...");
    }
    let spec =
        extract::extract_lean4(&args.input).context("Failed to extract Lean4 definitions")?;

    if args.verbose {
        println!("  Found {} axioms", spec.axioms.len());
        println!("  Found {} constants", spec.constants.len());
        println!("  Found {} types", spec.types.len());
        println!("  Found {} operations", spec.operations.len());
    }

    // Phase 2: Validate the specification
    if args.verbose {
        println!("\n[2/3] Validating specification...");
    }
    spec.validate().context("Specification validation failed")?;

    // Phase 3: Generate Rust code
    if args.verbose {
        println!("\n[3/3] Generating Rust code...");
    }
    emit_rust::emit(&spec, &args.output).context("Failed to generate Rust code")?;

    if args.verbose {
        println!("\nDone! Generated files:");
        println!("  {}/mod.rs", args.output.display());
        println!("  {}/axioms.rs", args.output.display());
        println!("  {}/constants.rs", args.output.display());
        println!("  {}/types.rs", args.output.display());
        println!("  {}/operations.rs", args.output.display());
    }

    Ok(())
}
