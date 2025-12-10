//! Compiler from operation graphs to boundary mutations
//!
//! This crate compiles OpGraph structures into executable CompiledOp
//! sequences that can be run by the runtime executor.
//!
//! # Compilation Pipeline
//!
//! 1. **Validate**: Check graph structure and bounds
//! 2. **Lower**: Convert primitives to mutations
//! 3. **Optimize**: Fuse and simplify mutations
//! 4. **Emit**: Generate final CompiledOp

pub mod optimize;

pub use atlas_core::boundary::{CellCoord, CellRange};
pub use atlas_graph::{CosmosPrimitive, GraphError, NodeId, OpGraph, OpNode, ResonanceCoupling};
pub use optimize::{OptimizeConfig, OptimizeResult};

use atlas_core::generated::Res96;
use atlas_runtime::{BoundaryMutation, CompiledOp};

/// Compilation error types
#[derive(Clone, Debug)]
pub enum CompileError {
    /// Cell allocation failed
    AllocationFailed { reason: String },
    /// Invalid graph structure
    InvalidGraph { reason: String },
    /// Graph validation failed
    ValidationFailed(GraphError),
}

impl From<GraphError> for CompileError {
    fn from(err: GraphError) -> Self {
        CompileError::ValidationFailed(err)
    }
}

/// Cell allocation result
pub struct Allocation {
    /// Total cells used
    pub total_cells: u32,
}

/// Compile an operation graph to a sequence of boundary mutations
pub fn compile(graph: &OpGraph) -> Result<CompiledOp, CompileError> {
    compile_with_config(graph, &OptimizeConfig::none())
}

/// Compile an operation graph with optimization configuration
pub fn compile_with_config(
    graph: &OpGraph,
    config: &OptimizeConfig,
) -> Result<CompiledOp, CompileError> {
    // Validate the graph first
    graph.validate()?;

    let mut mutations = Vec::new();

    for node in graph.nodes() {
        compile_primitive(&node.primitive, &mut mutations);
    }

    // Apply optimizations if configured
    let optimized = optimize::optimize(mutations, config);
    let mutations = optimized.mutations;

    Ok(CompiledOp {
        name: graph.name.clone(),
        mutations,
        inputs: graph.inputs().to_vec(),
        outputs: graph.outputs().to_vec(),
    })
}

/// Compile with all optimizations enabled
pub fn compile_optimized(graph: &OpGraph) -> Result<CompiledOp, CompileError> {
    compile_with_config(graph, &OptimizeConfig::all())
}

/// Compile a single primitive to mutations
fn compile_primitive(primitive: &CosmosPrimitive, mutations: &mut Vec<BoundaryMutation>) {
    match primitive {
        CosmosPrimitive::Input { .. } => {
            // Input declarations don't generate mutations
        }

        CosmosPrimitive::Output { .. } => {
            // Output declarations don't generate mutations
        }

        CosmosPrimitive::Embed { data, target } => {
            for (i, &value) in data.iter().enumerate() {
                if i < target.count as usize {
                    let cell = CellCoord::from_index(target.start + i as u32);
                    mutations.push(BoundaryMutation::Set { cell, value });
                }
            }
        }

        CosmosPrimitive::Mirror { target } => {
            for i in 0..target.count {
                let cell = CellCoord::from_index(target.start + i);
                mutations.push(BoundaryMutation::Mirror { cell });
            }
        }

        CosmosPrimitive::Resonate {
            source,
            target,
            coupling,
        } => {
            let count = source.count.min(target.count);
            for i in 0..count {
                let src_cell = CellCoord::from_index(source.start + i);
                let tgt_cell = CellCoord::from_index(target.start + i);

                match coupling {
                    ResonanceCoupling::Add => {
                        mutations.push(BoundaryMutation::AddFrom {
                            source: src_cell,
                            target: tgt_cell,
                        });
                    }
                    ResonanceCoupling::Sub => {
                        // Subtract: target = target - source (mod 96)
                        mutations.push(BoundaryMutation::SubFrom {
                            source: src_cell,
                            target: tgt_cell,
                        });
                    }
                    ResonanceCoupling::Mul => {
                        mutations.push(BoundaryMutation::MulFrom {
                            source: src_cell,
                            target: tgt_cell,
                        });
                    }
                    ResonanceCoupling::Xor => {
                        // XOR-like: if crush(source) != crush(target), mirror target
                        mutations.push(BoundaryMutation::Xor {
                            source: src_cell,
                            target: tgt_cell,
                        });
                    }
                    ResonanceCoupling::Carry => {
                        // Carry propagation: target += source, propagate overflow to next cell
                        let carry_to = if i + 1 < count {
                            Some(CellCoord::from_index(target.start + i + 1))
                        } else {
                            None
                        };
                        mutations.push(BoundaryMutation::CarryFrom {
                            source: src_cell,
                            target: tgt_cell,
                            carry_to,
                        });
                    }
                }
            }
        }

        CosmosPrimitive::Fma { a, b, target } => {
            // Fused multiply-add: for each cell, target[i] += a[i] * b[i]
            let count = a.count.min(b.count).min(target.count);
            for i in 0..count {
                let a_cell = CellCoord::from_index(a.start + i);
                let b_cell = CellCoord::from_index(b.start + i);
                let tgt_cell = CellCoord::from_index(target.start + i);
                mutations.push(BoundaryMutation::Fma {
                    a: a_cell,
                    b: b_cell,
                    target: tgt_cell,
                });
            }
        }

        CosmosPrimitive::Set { target, value } => {
            mutations.push(BoundaryMutation::Set {
                cell: *target,
                value: *value,
            });
        }

        CosmosPrimitive::Zero { target } => {
            for i in 0..target.count {
                let cell = CellCoord::from_index(target.start + i);
                mutations.push(BoundaryMutation::Set {
                    cell,
                    value: Res96::ZERO,
                });
            }
        }

        CosmosPrimitive::Copy { source, target } => {
            let count = source.count.min(target.count);
            for i in 0..count {
                let src_cell = CellCoord::from_index(source.start + i);
                let tgt_cell = CellCoord::from_index(target.start + i);
                mutations.push(BoundaryMutation::Copy {
                    from: src_cell,
                    to: tgt_cell,
                });
            }
        }

        CosmosPrimitive::Crush { .. } => {
            // Crush is a read operation - no mutation needed
        }

        CosmosPrimitive::Read { .. } => {
            // Read is a read operation - no mutation needed
        }

        CosmosPrimitive::Identity => {
            // No-op
        }
    }
}

// ============================================================================
// Tests
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;
    use atlas_graph::GraphBuilder;

    #[test]
    fn test_compile_simple_graph() {
        let mut builder = GraphBuilder::new("test");

        // Create simple copy operation
        let (_, src_cells) = builder.input("src", 4);
        let tgt_cells = builder.alloc(4);
        let copy_id = builder.copy(src_cells, tgt_cells, vec![]);
        builder.output("dst", tgt_cells, copy_id);

        let graph = builder.build().unwrap();
        let compiled = compile(&graph).unwrap();

        assert_eq!(compiled.name, "test");
        assert_eq!(compiled.mutations.len(), 4); // 4 copy operations
        assert_eq!(compiled.inputs.len(), 1);
        assert_eq!(compiled.outputs.len(), 1);
    }

    #[test]
    fn test_compile_fma() {
        let mut builder = GraphBuilder::new("fma_test");

        let (_, a_cells) = builder.input("a", 2);
        let (_, b_cells) = builder.input("b", 2);
        let result_cells = builder.alloc(2);

        // Zero result first
        let zero_id = builder.zero(result_cells);

        // FMA: result += a * b
        let fma_id = builder.fma(a_cells, b_cells, result_cells, vec![zero_id]);
        builder.output("result", result_cells, fma_id);

        let graph = builder.build().unwrap();
        let compiled = compile(&graph).unwrap();

        // Should have: 2 zeros + 2 FMAs = 4 mutations
        assert_eq!(compiled.mutations.len(), 4);
    }

    #[test]
    fn test_compile_invalid_graph() {
        use atlas_graph::OpGraph;

        let mut graph = OpGraph::new("invalid");
        // Create node with invalid dependency
        graph.add(
            CosmosPrimitive::Identity,
            vec![999], // Non-existent node
        );

        let result = compile(&graph);
        assert!(matches!(result, Err(CompileError::ValidationFailed(_))));
    }

    #[test]
    fn test_compile_sub_coupling() {
        let mut builder = GraphBuilder::new("sub_test");

        let (_, a_cells) = builder.input("a", 4);
        let (_, b_cells) = builder.input("b", 4);

        // Resonate with Sub coupling: b -= a
        let sub_id = builder.resonate(a_cells, b_cells, ResonanceCoupling::Sub, vec![]);
        builder.output("result", b_cells, sub_id);

        let graph = builder.build().unwrap();
        let compiled = compile(&graph).unwrap();

        // Should have 4 SubFrom mutations
        assert_eq!(compiled.mutations.len(), 4);
        for mutation in &compiled.mutations {
            assert!(matches!(mutation, BoundaryMutation::SubFrom { .. }));
        }
    }

    #[test]
    fn test_compile_xor_coupling() {
        let mut builder = GraphBuilder::new("xor_test");

        let (_, a_cells) = builder.input("a", 4);
        let (_, b_cells) = builder.input("b", 4);

        // Resonate with Xor coupling
        let xor_id = builder.resonate(a_cells, b_cells, ResonanceCoupling::Xor, vec![]);
        builder.output("result", b_cells, xor_id);

        let graph = builder.build().unwrap();
        let compiled = compile(&graph).unwrap();

        // Should have 4 Xor mutations
        assert_eq!(compiled.mutations.len(), 4);
        for mutation in &compiled.mutations {
            assert!(matches!(mutation, BoundaryMutation::Xor { .. }));
        }
    }

    #[test]
    fn test_compile_carry_coupling() {
        let mut builder = GraphBuilder::new("carry_test");

        let (_, a_cells) = builder.input("a", 4);
        let (_, b_cells) = builder.input("b", 4);

        // Resonate with Carry coupling
        let carry_id = builder.resonate(a_cells, b_cells, ResonanceCoupling::Carry, vec![]);
        builder.output("result", b_cells, carry_id);

        let graph = builder.build().unwrap();
        let compiled = compile(&graph).unwrap();

        // Should have 4 CarryFrom mutations
        assert_eq!(compiled.mutations.len(), 4);
        for (i, mutation) in compiled.mutations.iter().enumerate() {
            match mutation {
                BoundaryMutation::CarryFrom { carry_to, .. } => {
                    // First 3 should have carry_to pointing to next cell
                    // Last one should have carry_to = None
                    if i < 3 {
                        assert!(carry_to.is_some());
                    } else {
                        assert!(carry_to.is_none());
                    }
                }
                _ => panic!("Expected CarryFrom mutation"),
            }
        }
    }
}
