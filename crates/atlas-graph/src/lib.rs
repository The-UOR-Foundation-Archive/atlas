//! Operation graph construction for the Computational Cosmos
//!
//! This crate provides the data structures for building operation graphs
//! that can be compiled to boundary mutations.
//!
//! # Architecture
//!
//! Operations are built as directed acyclic graphs (DAGs) of primitives.
//! Each primitive maps directly to one or more boundary mutations.
//!
//! ```text
//! OpGraph
//!   ├── inputs:  [("a", CellRange), ("b", CellRange)]
//!   ├── outputs: [("result", CellRange)]
//!   └── nodes:   [OpNode { primitive, inputs }]
//! ```
//!
//! # Virtual Operations
//!
//! For operations on data larger than the physical boundary, use tiled
//! virtual operations from the `tiled` module. These are executed via
//! paging through `cosmos-runtime`'s `PagingExecutor`.

pub mod tiled;

// Re-export key tiled types
pub use tiled::{
    BoundaryMutation as TiledBoundaryMutation, CompiledFrame, FrameMetadata, TileConfig,
    TiledElementwise, TiledMatmul, VirtualFrame, VirtualFrameSequence, VirtualOp,
};

pub use atlas_core::boundary::{CellCoord, CellRange};
pub use atlas_core::generated::{Res96, TrialityIndex, BOUNDARY_SIZE};

/// Node identifier in an operation graph
pub type NodeId = u32;

/// Subgraph identifier
pub type SubGraphId = u32;

/// Resonance coupling modes
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ResonanceCoupling {
    /// Add resonances: (a + b) mod 96
    Add,
    /// Subtract: (a - b) mod 96
    Sub,
    /// Multiply: (a * b) mod 96
    Mul,
    /// XOR-like: conditional based on crush
    Xor,
    /// Carry propagation for arithmetic
    Carry,
}

/// The primitive operations of the Computational Cosmos
#[derive(Clone, Debug)]
pub enum CosmosPrimitive {
    /// Input port: declare an input cell range
    Input { name: String, cells: CellRange },

    /// Output port: declare an output cell range
    Output { name: String, cells: CellRange },

    /// Embed external data into boundary cells
    Embed { data: Vec<Res96>, target: CellRange },

    /// Apply mirror involution to cells
    Mirror { target: CellRange },

    /// Resonate: couple resonance between cell ranges
    Resonate {
        source: CellRange,
        target: CellRange,
        coupling: ResonanceCoupling,
    },

    /// Fused multiply-add: target += a * b (mod 96)
    /// This is the fundamental operation for matmul
    Fma {
        a: CellRange,
        b: CellRange,
        target: CellRange,
    },

    /// Crush: collapse resonance to boolean
    Crush { source: CellCoord },

    /// Read resonance value from cell
    Read { source: CellCoord },

    /// Set cell to specific value
    Set { target: CellCoord, value: Res96 },

    /// Zero out a cell range
    Zero { target: CellRange },

    /// Copy cells from source to target
    Copy {
        source: CellRange,
        target: CellRange,
    },

    /// No-op (for graph structure)
    Identity,
}

/// A node in the operation graph
#[derive(Clone, Debug)]
pub struct OpNode {
    /// Unique node identifier
    pub id: NodeId,
    /// The primitive operation
    pub primitive: CosmosPrimitive,
    /// Input node dependencies
    pub inputs: Vec<NodeId>,
}

/// An operation graph (DAG of primitives)
#[derive(Clone, Debug, Default)]
pub struct OpGraph {
    /// Name of the operation
    pub name: String,
    /// Nodes in topological order
    nodes: Vec<OpNode>,
    /// Next node ID
    next_id: NodeId,
    /// Input ports
    inputs: Vec<(String, CellRange)>,
    /// Output ports
    outputs: Vec<(String, CellRange)>,
}

impl OpGraph {
    /// Create a new empty operation graph
    pub fn new(name: &str) -> Self {
        Self {
            name: name.to_string(),
            nodes: Vec::new(),
            next_id: 0,
            inputs: Vec::new(),
            outputs: Vec::new(),
        }
    }

    /// Declare an input port
    pub fn input(&mut self, name: &str, cells: CellRange) -> NodeId {
        self.inputs.push((name.to_string(), cells));
        self.add(
            CosmosPrimitive::Input {
                name: name.to_string(),
                cells,
            },
            vec![],
        )
    }

    /// Declare an output port
    pub fn output(&mut self, name: &str, cells: CellRange, source: NodeId) -> NodeId {
        self.outputs.push((name.to_string(), cells));
        self.add(
            CosmosPrimitive::Output {
                name: name.to_string(),
                cells,
            },
            vec![source],
        )
    }

    /// Add a primitive operation to the graph
    pub fn add(&mut self, primitive: CosmosPrimitive, inputs: Vec<NodeId>) -> NodeId {
        let id = self.next_id;
        self.next_id += 1;
        self.nodes.push(OpNode {
            id,
            primitive,
            inputs,
        });
        id
    }

    /// Get all nodes
    pub fn nodes(&self) -> &[OpNode] {
        &self.nodes
    }

    /// Get a node by ID
    pub fn get(&self, id: NodeId) -> Option<&OpNode> {
        self.nodes.iter().find(|n| n.id == id)
    }

    /// Get input ports
    pub fn inputs(&self) -> &[(String, CellRange)] {
        &self.inputs
    }

    /// Get output ports
    pub fn outputs(&self) -> &[(String, CellRange)] {
        &self.outputs
    }

    /// Validate the graph structure
    pub fn validate(&self) -> Result<(), GraphError> {
        // Check all node IDs are unique
        let mut seen_ids = std::collections::HashSet::new();
        for node in &self.nodes {
            if !seen_ids.insert(node.id) {
                return Err(GraphError::DuplicateNodeId(node.id));
            }
        }

        // Check all dependencies exist
        for node in &self.nodes {
            for &dep in &node.inputs {
                if !seen_ids.contains(&dep) {
                    return Err(GraphError::MissingDependency {
                        node: node.id,
                        dependency: dep,
                    });
                }
            }
        }

        // Check cell ranges are within bounds
        for node in &self.nodes {
            if let Some(range) = node.primitive.cell_range() {
                if range.start + range.count > BOUNDARY_SIZE {
                    return Err(GraphError::CellRangeOutOfBounds { range });
                }
            }
        }

        Ok(())
    }
}

impl CosmosPrimitive {
    /// Get the primary cell range for this primitive (if any)
    pub fn cell_range(&self) -> Option<CellRange> {
        match self {
            CosmosPrimitive::Input { cells, .. } => Some(*cells),
            CosmosPrimitive::Output { cells, .. } => Some(*cells),
            CosmosPrimitive::Embed { target, .. } => Some(*target),
            CosmosPrimitive::Mirror { target } => Some(*target),
            CosmosPrimitive::Resonate { target, .. } => Some(*target),
            CosmosPrimitive::Fma { target, .. } => Some(*target),
            CosmosPrimitive::Zero { target } => Some(*target),
            CosmosPrimitive::Copy { target, .. } => Some(*target),
            CosmosPrimitive::Set { target, .. } => Some(CellRange::new(target.index(), 1)),
            CosmosPrimitive::Crush { source } => Some(CellRange::new(source.index(), 1)),
            CosmosPrimitive::Read { source } => Some(CellRange::new(source.index(), 1)),
            CosmosPrimitive::Identity => None,
        }
    }
}

/// Graph validation errors
#[derive(Clone, Debug)]
pub enum GraphError {
    /// Duplicate node ID found
    DuplicateNodeId(NodeId),
    /// Dependency references non-existent node
    MissingDependency { node: NodeId, dependency: NodeId },
    /// Cell range exceeds boundary size
    CellRangeOutOfBounds { range: CellRange },
}

// ============================================================================
// Graph Builder Helpers
// ============================================================================

/// Builder for creating simple operation graphs
pub struct GraphBuilder {
    graph: OpGraph,
    current_cell: u32,
}

impl GraphBuilder {
    /// Create a new graph builder
    pub fn new(name: &str) -> Self {
        Self {
            graph: OpGraph::new(name),
            current_cell: 0,
        }
    }

    /// Allocate a cell range
    pub fn alloc(&mut self, count: u32) -> CellRange {
        let range = CellRange::new(self.current_cell, count);
        self.current_cell += count;
        range
    }

    /// Add an input
    pub fn input(&mut self, name: &str, count: u32) -> (NodeId, CellRange) {
        let cells = self.alloc(count);
        let id = self.graph.input(name, cells);
        (id, cells)
    }

    /// Add an output
    pub fn output(&mut self, name: &str, cells: CellRange, source: NodeId) -> NodeId {
        self.graph.output(name, cells, source)
    }

    /// Add a zero operation
    pub fn zero(&mut self, target: CellRange) -> NodeId {
        self.graph.add(CosmosPrimitive::Zero { target }, vec![])
    }

    /// Add a fused multiply-add operation
    pub fn fma(
        &mut self,
        a: CellRange,
        b: CellRange,
        target: CellRange,
        deps: Vec<NodeId>,
    ) -> NodeId {
        self.graph.add(CosmosPrimitive::Fma { a, b, target }, deps)
    }

    /// Add a copy operation
    pub fn copy(&mut self, source: CellRange, target: CellRange, deps: Vec<NodeId>) -> NodeId {
        self.graph
            .add(CosmosPrimitive::Copy { source, target }, deps)
    }

    /// Add a resonate operation
    pub fn resonate(
        &mut self,
        source: CellRange,
        target: CellRange,
        coupling: ResonanceCoupling,
        deps: Vec<NodeId>,
    ) -> NodeId {
        self.graph.add(
            CosmosPrimitive::Resonate {
                source,
                target,
                coupling,
            },
            deps,
        )
    }

    /// Build and validate the graph
    pub fn build(self) -> Result<OpGraph, GraphError> {
        self.graph.validate()?;
        Ok(self.graph)
    }

    /// Get the current cell allocation position
    pub fn current_cell(&self) -> u32 {
        self.current_cell
    }
}

// ============================================================================
// Tests
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_graph_builder() {
        let mut builder = GraphBuilder::new("test_op");

        // Allocate inputs
        let (a_input, a_cells) = builder.input("a", 32);
        let (b_input, b_cells) = builder.input("b", 32);
        let result_cells = builder.alloc(32);

        // Zero the result
        let zero_id = builder.zero(result_cells);

        // Add FMA operation
        let fma_id = builder.fma(
            a_cells,
            b_cells,
            result_cells,
            vec![a_input, b_input, zero_id],
        );

        // Declare output
        builder.output("result", result_cells, fma_id);

        let graph = builder.build().unwrap();

        assert_eq!(graph.name, "test_op");
        assert_eq!(graph.inputs().len(), 2);
        assert_eq!(graph.outputs().len(), 1);
        assert_eq!(graph.nodes().len(), 5); // 2 inputs + zero + fma + output
    }

    #[test]
    fn test_graph_validation() {
        let mut graph = OpGraph::new("invalid");

        // Add node with invalid dependency
        graph.nodes.push(OpNode {
            id: 0,
            primitive: CosmosPrimitive::Identity,
            inputs: vec![999], // Non-existent
        });

        let result = graph.validate();
        assert!(matches!(result, Err(GraphError::MissingDependency { .. })));
    }

    #[test]
    fn test_duplicate_node_ids() {
        let mut graph = OpGraph::new("duplicate_ids");

        // Manually create duplicate IDs (shouldn't happen with normal API)
        graph.nodes.push(OpNode {
            id: 0,
            primitive: CosmosPrimitive::Identity,
            inputs: vec![],
        });
        graph.nodes.push(OpNode {
            id: 0, // Duplicate!
            primitive: CosmosPrimitive::Identity,
            inputs: vec![],
        });

        let result = graph.validate();
        assert!(matches!(result, Err(GraphError::DuplicateNodeId(0))));
    }
}
