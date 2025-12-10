//! Procedural macros for defining Cosmos operations
//!
//! The `atlas_op!` macro allows defining operations that compile to
//! zero-copy boundary mutations.
//!
//! # Example
//!
//! ```ignore
//! atlas_op! {
//!     /// Add two resonance values
//!     fn add_res(a: Res96, b: Res96) -> Res96 {
//!         resonate!(a, b, Add)
//!     }
//! }
//! ```

use proc_macro::TokenStream;
use proc_macro2::TokenStream as TokenStream2;
use quote::{format_ident, quote};
use syn::{
    parse::{Parse, ParseStream},
    parse_macro_input, Attribute, Block, FnArg, Ident, ItemFn, Pat, PatType, ReturnType, Type,
};

/// Parsed cosmos operation
struct CosmosOp {
    attrs: Vec<Attribute>,
    name: Ident,
    inputs: Vec<(Ident, Type)>,
    output: Option<Type>,
    _body: Block,
}

impl Parse for CosmosOp {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        // Parse function definition
        let item_fn: ItemFn = input.parse()?;

        // Extract inputs
        let mut inputs = Vec::new();
        for arg in item_fn.sig.inputs.iter() {
            if let FnArg::Typed(PatType { pat, ty, .. }) = arg {
                if let Pat::Ident(pat_ident) = pat.as_ref() {
                    inputs.push((pat_ident.ident.clone(), ty.as_ref().clone()));
                }
            }
        }

        // Extract output type
        let output = match item_fn.sig.output {
            ReturnType::Default => None,
            ReturnType::Type(_, ty) => Some(*ty),
        };

        Ok(CosmosOp {
            attrs: item_fn.attrs,
            name: item_fn.sig.ident,
            inputs,
            output,
            _body: *item_fn.block,
        })
    }
}

/// Determine number of cells needed for a type
fn cells_for_type(ty: &Type) -> TokenStream2 {
    let ty_str = quote!(#ty).to_string().replace(' ', "");
    match ty_str.as_str() {
        "Res96" => quote!(1),
        "bool" => quote!(1),
        "u8" => quote!(8),
        "i8" => quote!(8),
        "u16" => quote!(16),
        "i16" => quote!(16),
        "u32" => quote!(32),
        "i32" => quote!(32),
        "u64" => quote!(64),
        "i64" => quote!(64),
        _ => quote!(1), // Default to 1 cell
    }
}

/// The main atlas_op! procedural macro
///
/// Generates an operation builder that creates an OpGraph and CompiledOp.
///
/// # Generated Code
///
/// For a function like:
/// ```ignore
/// atlas_op! {
///     fn add_res(a: Res96, b: Res96) -> Res96 {
///         atlas::add(a, b)
///     }
/// }
/// ```
///
/// This generates:
/// - `AddResBuilder` struct with `build()` and `compile()` methods
/// - `add_res()` function to execute the operation
#[proc_macro]
pub fn atlas_op(input: TokenStream) -> TokenStream {
    let op = parse_macro_input!(input as CosmosOp);

    let name = &op.name;
    let name_str = name.to_string();
    let attrs = &op.attrs;

    // Generate input declarations
    let mut input_decls = Vec::new();
    let mut input_vars = Vec::new();

    for (param_name, param_ty) in op.inputs.iter() {
        let cells = cells_for_type(param_ty);
        let param_str = param_name.to_string();
        let cells_var = format_ident!("{}_cells", param_name);

        input_decls.push(quote! {
            let (#param_name, #cells_var) = builder.input(#param_str, #cells);
        });

        input_vars.push((param_name.clone(), cells_var));
    }

    // Generate output handling
    let (output_alloc, has_output) = if let Some(ref out_ty) = op.output {
        let cells = cells_for_type(out_ty);
        (
            quote! {
                let result_cells = builder.alloc(#cells);
                let zero_id = builder.zero(result_cells);
            },
            true,
        )
    } else {
        (
            quote! {
                let zero_id = builder.graph.add(
                    atlas_graph::CosmosPrimitive::Identity,
                    vec![]
                );
            },
            false,
        )
    };

    // Generate operation: for simple two-input operations, resonate source into result
    let ops_code = if input_vars.len() >= 2 && has_output {
        let first_cells = &input_vars[0].1;
        let second_cells = &input_vars[1].1;
        quote! {
            // Copy first input to result
            let copy_id = builder.copy(#first_cells, result_cells, vec![zero_id]);
            // Add second input to result
            let last_op_id = builder.resonate(
                #second_cells,
                result_cells,
                atlas_graph::ResonanceCoupling::Add,
                vec![copy_id]
            );
        }
    } else if input_vars.len() == 1 && has_output {
        let first_cells = &input_vars[0].1;
        quote! {
            let last_op_id = builder.copy(#first_cells, result_cells, vec![zero_id]);
        }
    } else {
        quote! {
            let last_op_id = zero_id;
        }
    };

    // Generate output finalization
    let output_final = if has_output {
        quote! {
            builder.output("result", result_cells, last_op_id);
        }
    } else {
        quote! {}
    };

    // Generate the builder struct and impl
    let builder_name = format_ident!("{}Builder", to_pascal_case(&name_str));

    let expanded = quote! {
        #(#attrs)*
        pub struct #builder_name;

        impl #builder_name {
            /// Build the operation graph
            pub fn build() -> Result<atlas_graph::OpGraph, atlas_graph::GraphError> {
                use atlas_graph::{GraphBuilder, ResonanceCoupling};

                let mut builder = GraphBuilder::new(#name_str);

                #(#input_decls)*
                #output_alloc
                #ops_code
                #output_final

                builder.build()
            }

            /// Build and compile the operation
            pub fn compile() -> Result<atlas_runtime::CompiledOp, atlas_compile::CompileError> {
                let graph = Self::build().map_err(atlas_compile::CompileError::ValidationFailed)?;
                atlas_compile::compile(&graph)
            }
        }

        /// Execute the #name operation
        #(#attrs)*
        pub fn #name(executor: &mut atlas_runtime::Executor, compiled: &atlas_runtime::CompiledOp)
            -> Result<(), atlas_runtime::ExecutionError>
        {
            executor.execute(compiled)
        }
    };

    TokenStream::from(expanded)
}

/// Macro for defining matrix multiplication operations
///
/// Generates a matmul operation with configurable dimensions.
///
/// # Example
/// ```ignore
/// atlas_matmul!(matmul_op);
///
/// // Usage:
/// let compiled = matmul_op::compile(4, 4, 4)?;
/// ```
#[proc_macro]
pub fn atlas_matmul(input: TokenStream) -> TokenStream {
    let name: Ident = parse_macro_input!(input as Ident);
    let name_str = name.to_string();

    let expanded = quote! {
        pub mod #name {
            use atlas_graph::{GraphBuilder, CosmosPrimitive, ResonanceCoupling};
            use atlas_core::boundary::CellRange;
            use atlas_core::generated::Res96;

            /// Build the matmul operation graph for dimensions M x K * K x N
            pub fn build(m: u32, k: u32, n: u32) -> Result<atlas_graph::OpGraph, atlas_graph::GraphError> {
                let mut builder = GraphBuilder::new(#name_str);

                // Allocate cells for A (m x k), B (k x n), C (m x n)
                // Each Res96 = 1 cell
                let (_, a_cells) = builder.input("A", m * k);
                let (_, b_cells) = builder.input("B", k * n);
                let c_cells = builder.alloc(m * n);

                // Zero the result matrix
                let zero_id = builder.zero(c_cells);

                // Build FMA operations: C[i,j] += A[i,k] * B[k,j]
                let mut last_id = zero_id;
                for i in 0..m {
                    for j in 0..n {
                        for kk in 0..k {
                            // A[i, kk] is at offset i*k + kk
                            let a_offset = i * k + kk;
                            // B[kk, j] is at offset kk*n + j
                            let b_offset = kk * n + j;
                            // C[i, j] is at offset i*n + j
                            let c_offset = i * n + j;

                            let a_cell = CellRange::new(a_cells.start + a_offset, 1);
                            let b_cell = CellRange::new(b_cells.start + b_offset, 1);
                            let c_cell = CellRange::new(c_cells.start + c_offset, 1);

                            last_id = builder.fma(a_cell, b_cell, c_cell, vec![last_id]);
                        }
                    }
                }

                // Declare output
                builder.output("C", c_cells, last_id);

                builder.build()
            }

            /// Build and compile the matmul operation
            pub fn compile(m: u32, k: u32, n: u32) -> Result<atlas_runtime::CompiledOp, atlas_compile::CompileError> {
                let graph = build(m, k, n).map_err(atlas_compile::CompileError::ValidationFailed)?;
                atlas_compile::compile(&graph)
            }

            /// Execute matmul with the given executor
            pub fn execute(
                executor: &mut atlas_runtime::Executor,
                compiled: &atlas_runtime::CompiledOp,
            ) -> Result<(), atlas_runtime::ExecutionError> {
                executor.execute(compiled)
            }
        }
    };

    TokenStream::from(expanded)
}

/// Macro for defining element-wise operations
///
/// Generates an operation that applies a binary operation element-wise.
#[proc_macro]
pub fn atlas_elementwise(input: TokenStream) -> TokenStream {
    let name: Ident = parse_macro_input!(input as Ident);
    let name_str = name.to_string();

    let expanded = quote! {
        pub mod #name {
            use atlas_graph::{GraphBuilder, ResonanceCoupling};
            use atlas_core::boundary::CellRange;

            /// Build element-wise add operation for given length
            pub fn build_add(length: u32) -> Result<atlas_graph::OpGraph, atlas_graph::GraphError> {
                let mut builder = GraphBuilder::new(concat!(#name_str, "_add"));

                let (_, a_cells) = builder.input("a", length);
                let (_, b_cells) = builder.input("b", length);
                let result_cells = builder.alloc(length);

                // Zero result
                let zero_id = builder.zero(result_cells);

                // Copy a to result
                let copy_id = builder.copy(a_cells, result_cells, vec![zero_id]);

                // Add b to result
                let add_id = builder.resonate(b_cells, result_cells, ResonanceCoupling::Add, vec![copy_id]);

                builder.output("result", result_cells, add_id);

                builder.build()
            }

            /// Build element-wise multiply operation
            pub fn build_mul(length: u32) -> Result<atlas_graph::OpGraph, atlas_graph::GraphError> {
                let mut builder = GraphBuilder::new(concat!(#name_str, "_mul"));

                let (_, a_cells) = builder.input("a", length);
                let (_, b_cells) = builder.input("b", length);
                let result_cells = builder.alloc(length);

                // Zero result
                let zero_id = builder.zero(result_cells);

                // For multiplication, we need FMA: result = 0 + a * b
                let mut last_id = zero_id;
                for i in 0..length {
                    let a_cell = CellRange::new(a_cells.start + i, 1);
                    let b_cell = CellRange::new(b_cells.start + i, 1);
                    let r_cell = CellRange::new(result_cells.start + i, 1);
                    last_id = builder.fma(a_cell, b_cell, r_cell, vec![last_id]);
                }

                builder.output("result", result_cells, last_id);

                builder.build()
            }

            /// Compile add operation
            pub fn compile_add(length: u32) -> Result<atlas_runtime::CompiledOp, atlas_compile::CompileError> {
                let graph = build_add(length).map_err(atlas_compile::CompileError::ValidationFailed)?;
                atlas_compile::compile(&graph)
            }

            /// Compile multiply operation
            pub fn compile_mul(length: u32) -> Result<atlas_runtime::CompiledOp, atlas_compile::CompileError> {
                let graph = build_mul(length).map_err(atlas_compile::CompileError::ValidationFailed)?;
                atlas_compile::compile(&graph)
            }
        }
    };

    TokenStream::from(expanded)
}

/// Convert snake_case to PascalCase
fn to_pascal_case(s: &str) -> String {
    s.split('_')
        .map(|word| {
            let mut chars = word.chars();
            match chars.next() {
                None => String::new(),
                Some(first) => first.to_uppercase().chain(chars).collect(),
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    #[test]
    fn test_to_pascal_case() {
        assert_eq!(super::to_pascal_case("hello_world"), "HelloWorld");
        assert_eq!(super::to_pascal_case("add_res"), "AddRes");
        assert_eq!(super::to_pascal_case("matmul"), "Matmul");
    }
}
