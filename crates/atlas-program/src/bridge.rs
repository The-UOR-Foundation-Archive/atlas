//! Bridge Module: BoundaryMutation ↔ ProgMor Conversions
//!
//! This module provides bidirectional conversions between the low-level
//! `BoundaryMutation` type (from atlas-runtime) and the categorical
//! `ProgMor` type (from atlas-program).
//!
//! ## Design
//!
//! - `BoundaryMutation` is the runtime execution primitive
//! - `ProgMor` is the categorical program morphism
//!
//! These types represent the same operations at different abstraction levels.
//! The bridge enables seamless interoperability between the runtime executor
//! and the categorical program builder.
//!
//! ## Conversion Rules
//!
//! | BoundaryMutation | ProgMor |
//! |-----------------|---------|
//! | Set | CellMutation::set |
//! | Add | CellMutation::add_budget |
//! | Sub | CellMutation::add_budget (negated) |
//! | Mirror | CellMutation::mirror |
//! | Swap | Conserved::Swap |
//! | Transfer | Conserved::Transfer |
//! | NoOp | Id |
//! | Complex ops | Composite |

use crate::morphism::{CellMutation, CellOp, ConservedOp, ProgMor};
use atlas_runtime::BoundaryMutation;

/// Convert a `BoundaryMutation` to a `ProgMor`.
///
/// This maps runtime mutations to categorical morphisms.
impl From<BoundaryMutation> for ProgMor {
    fn from(mutation: BoundaryMutation) -> Self {
        match mutation {
            BoundaryMutation::Set { cell, value } => ProgMor::CellMutation(CellMutation {
                cell,
                op: CellOp::Set(value),
            }),

            BoundaryMutation::Add { cell, delta } => ProgMor::CellMutation(CellMutation {
                cell,
                op: CellOp::AddBudget(delta),
            }),

            BoundaryMutation::Sub { cell, delta } => ProgMor::CellMutation(CellMutation {
                cell,
                op: CellOp::AddBudget(-delta),
            }),

            BoundaryMutation::Mirror { cell } => ProgMor::CellMutation(CellMutation {
                cell,
                op: CellOp::Mirror,
            }),

            BoundaryMutation::Swap { cell_a, cell_b } => {
                ProgMor::Conserved(ConservedOp::Swap { cell_a, cell_b })
            }

            BoundaryMutation::Transfer {
                source,
                target,
                amount,
            } => ProgMor::Conserved(ConservedOp::Transfer {
                source,
                target,
                amount,
            }),

            BoundaryMutation::NoOp => ProgMor::Id,

            // Cell-reference operations
            BoundaryMutation::Copy { from, to } => ProgMor::CellMutation(CellMutation {
                cell: to,
                op: CellOp::CopyFrom(from),
            }),

            BoundaryMutation::AddFrom { source, target } => ProgMor::CellMutation(CellMutation {
                cell: target,
                op: CellOp::AddFrom(source),
            }),

            BoundaryMutation::MulFrom { source, target } => ProgMor::CellMutation(CellMutation {
                cell: target,
                op: CellOp::MulFrom(source),
            }),

            BoundaryMutation::SubFrom { source, target } => ProgMor::CellMutation(CellMutation {
                cell: target,
                op: CellOp::SubFrom(source),
            }),

            BoundaryMutation::Fma { a, b, target } => ProgMor::CellMutation(CellMutation {
                cell: target,
                op: CellOp::Fma { a, b },
            }),

            BoundaryMutation::Xor { source, target } => ProgMor::CellMutation(CellMutation {
                cell: target,
                op: CellOp::Xor(source),
            }),

            BoundaryMutation::CarryFrom {
                source,
                target,
                carry_to,
            } => ProgMor::CellMutation(CellMutation {
                cell: target,
                op: CellOp::CarryFrom { source, carry_to },
            }),

            BoundaryMutation::Mul { cell, scalar } => ProgMor::CellMutation(CellMutation {
                cell,
                op: CellOp::MulScalar(scalar),
            }),
        }
    }
}

/// Convert a `ProgMor` to a sequence of `BoundaryMutation`s.
///
/// This maps categorical morphisms back to runtime mutations.
impl From<ProgMor> for Vec<BoundaryMutation> {
    fn from(morphism: ProgMor) -> Self {
        match morphism {
            ProgMor::Id => vec![],

            ProgMor::CellMutation(cm) => match cm.op {
                // Value operations
                CellOp::Set(value) => vec![BoundaryMutation::Set {
                    cell: cm.cell,
                    value,
                }],
                CellOp::AddBudget(delta) => {
                    if delta >= 0 {
                        vec![BoundaryMutation::Add {
                            cell: cm.cell,
                            delta,
                        }]
                    } else {
                        vec![BoundaryMutation::Sub {
                            cell: cm.cell,
                            delta: -delta,
                        }]
                    }
                }
                CellOp::Mirror => vec![BoundaryMutation::Mirror { cell: cm.cell }],
                CellOp::NoOp => vec![BoundaryMutation::NoOp],

                // Cell-reference operations
                CellOp::CopyFrom(from) => vec![BoundaryMutation::Copy { from, to: cm.cell }],
                CellOp::AddFrom(source) => {
                    vec![BoundaryMutation::AddFrom {
                        source,
                        target: cm.cell,
                    }]
                }
                CellOp::SubFrom(source) => {
                    vec![BoundaryMutation::SubFrom {
                        source,
                        target: cm.cell,
                    }]
                }
                CellOp::MulFrom(source) => {
                    vec![BoundaryMutation::MulFrom {
                        source,
                        target: cm.cell,
                    }]
                }
                CellOp::Fma { a, b } => {
                    vec![BoundaryMutation::Fma {
                        a,
                        b,
                        target: cm.cell,
                    }]
                }
                CellOp::Xor(source) => {
                    vec![BoundaryMutation::Xor {
                        source,
                        target: cm.cell,
                    }]
                }
                CellOp::CarryFrom { source, carry_to } => {
                    vec![BoundaryMutation::CarryFrom {
                        source,
                        target: cm.cell,
                        carry_to,
                    }]
                }
                CellOp::MulScalar(scalar) => {
                    vec![BoundaryMutation::Mul {
                        cell: cm.cell,
                        scalar,
                    }]
                }
            },

            ProgMor::Composite(mutations) => mutations
                .into_iter()
                .flat_map(|cm| {
                    let pm = ProgMor::CellMutation(cm);
                    Vec::<BoundaryMutation>::from(pm)
                })
                .collect(),

            ProgMor::Conserved(op) => match op {
                ConservedOp::Swap { cell_a, cell_b } => {
                    vec![BoundaryMutation::Swap { cell_a, cell_b }]
                }
                ConservedOp::Transfer {
                    source,
                    target,
                    amount,
                } => vec![BoundaryMutation::Transfer {
                    source,
                    target,
                    amount,
                }],
                ConservedOp::BalancedSet {
                    target,
                    value,
                    compensator1,
                    compensator2,
                } => {
                    // BalancedSet: set + two compensation mutations
                    // Compensation deltas are zero here; use conserved_op_to_mutations() for state-dependent expansion
                    vec![
                        BoundaryMutation::Set {
                            cell: target,
                            value,
                        },
                        BoundaryMutation::Sub {
                            cell: compensator1,
                            delta: 0,
                        },
                        BoundaryMutation::Sub {
                            cell: compensator2,
                            delta: 0,
                        },
                    ]
                }
                ConservedOp::BalancedMirror {
                    cell,
                    compensator1,
                    compensator2,
                } => {
                    // BalancedMirror: mirror + two compensation mutations
                    // Compensation deltas are zero here; use conserved_op_to_mutations() for state-dependent expansion
                    vec![
                        BoundaryMutation::Mirror { cell },
                        BoundaryMutation::Sub {
                            cell: compensator1,
                            delta: 0,
                        },
                        BoundaryMutation::Sub {
                            cell: compensator2,
                            delta: 0,
                        },
                    ]
                }
                ConservedOp::NoOp => vec![],
            },

            ProgMor::Sequence(first, second) => {
                let mut result = Vec::<BoundaryMutation>::from(*first);
                result.extend(Vec::<BoundaryMutation>::from(*second));
                result
            }
        }
    }
}

/// Extension trait for converting between mutation types.
pub trait MutationBridge {
    /// Convert to a sequence of BoundaryMutations.
    fn to_boundary_mutations(&self) -> Vec<BoundaryMutation>;

    /// Check if this mutation is directly convertible (no state required).
    fn is_direct_conversion(&self) -> bool;
}

impl MutationBridge for ProgMor {
    fn to_boundary_mutations(&self) -> Vec<BoundaryMutation> {
        self.clone().into()
    }

    fn is_direct_conversion(&self) -> bool {
        match self {
            ProgMor::Id => true,
            ProgMor::CellMutation(cm) => !matches!(cm.op, CellOp::NoOp),
            ProgMor::Composite(cms) => cms.iter().all(|cm| !matches!(cm.op, CellOp::NoOp)),
            ProgMor::Conserved(_) => true, // All conserved ops now convert directly
            ProgMor::Sequence(first, second) => {
                first.is_direct_conversion() && second.is_direct_conversion()
            }
        }
    }
}

impl MutationBridge for BoundaryMutation {
    fn to_boundary_mutations(&self) -> Vec<BoundaryMutation> {
        vec![*self]
    }

    fn is_direct_conversion(&self) -> bool {
        // All BoundaryMutation variants now have direct CellOp equivalents
        true
    }
}

/// Convert a sequence of BoundaryMutations to a single ProgMor.
///
/// This is useful for building categorical programs from runtime mutation sequences.
#[must_use]
pub fn mutations_to_morphism(mutations: &[BoundaryMutation]) -> ProgMor {
    if mutations.is_empty() {
        return ProgMor::Id;
    }

    if mutations.len() == 1 {
        return ProgMor::from(mutations[0]);
    }

    // Convert each mutation and compose
    let cell_mutations: Vec<CellMutation> = mutations
        .iter()
        .filter_map(|m| match ProgMor::from(*m) {
            ProgMor::CellMutation(cm) => Some(cm),
            ProgMor::Id => None,
            ProgMor::Conserved(_) => None, // Conserved ops handled separately
            ProgMor::Composite(cms) => cms.into_iter().next(),
            ProgMor::Sequence(_, _) => None, // Sequences are composition results, not direct conversions
        })
        .collect();

    if cell_mutations.is_empty() {
        ProgMor::Id
    } else if cell_mutations.len() == 1 {
        ProgMor::CellMutation(cell_mutations[0])
    } else {
        ProgMor::Composite(cell_mutations)
    }
}

/// Convert a ConservedOp to BoundaryMutations with proper compensation.
///
/// This function requires state access to compute the exact compensation
/// deltas needed to preserve the total budget.
///
/// # Arguments
///
/// * `op` - The conserved operation to convert
/// * `boundary` - Current boundary state for computing deltas
///
/// # Returns
///
/// A vector of BoundaryMutations that implement the conserved operation
/// with proper budget compensation.
#[must_use]
pub fn conserved_op_to_mutations(
    op: &ConservedOp,
    boundary: &atlas_runtime::ToroidalBoundary,
) -> Vec<BoundaryMutation> {
    match *op {
        ConservedOp::Swap { cell_a, cell_b } => {
            vec![BoundaryMutation::Swap { cell_a, cell_b }]
        }
        ConservedOp::Transfer {
            source,
            target,
            amount,
        } => {
            vec![BoundaryMutation::Transfer {
                source,
                target,
                amount,
            }]
        }
        ConservedOp::BalancedSet {
            target,
            value,
            compensator1,
            compensator2,
        } => {
            let old_value = boundary.get(target);
            let delta = value.signed_budget() as i32 - old_value.signed_budget() as i32;

            // Split compensation across two cells for stability
            let comp1_delta = delta / 2;
            let comp2_delta = delta - comp1_delta;

            vec![
                BoundaryMutation::Set {
                    cell: target,
                    value,
                },
                BoundaryMutation::Sub {
                    cell: compensator1,
                    delta: comp1_delta as i8,
                },
                BoundaryMutation::Sub {
                    cell: compensator2,
                    delta: comp2_delta as i8,
                },
            ]
        }
        ConservedOp::BalancedMirror {
            cell,
            compensator1,
            compensator2,
        } => {
            let old_value = boundary.get(cell);
            let new_value = old_value.mirror();
            let delta = new_value.signed_budget() as i32 - old_value.signed_budget() as i32;

            let comp1_delta = delta / 2;
            let comp2_delta = delta - comp1_delta;

            vec![
                BoundaryMutation::Mirror { cell },
                BoundaryMutation::Sub {
                    cell: compensator1,
                    delta: comp1_delta as i8,
                },
                BoundaryMutation::Sub {
                    cell: compensator2,
                    delta: comp2_delta as i8,
                },
            ]
        }
        ConservedOp::NoOp => vec![],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use atlas_primitives::{Cell, Res96};

    fn cell(idx: usize) -> Cell {
        Cell::from_index(idx)
    }

    #[test]
    fn test_set_roundtrip() {
        let mutation = BoundaryMutation::Set {
            cell: cell(42),
            value: Res96::new(50),
        };
        let morphism = ProgMor::from(mutation);
        let back: Vec<BoundaryMutation> = morphism.into();
        assert_eq!(back.len(), 1);
        assert!(matches!(
            back[0],
            BoundaryMutation::Set { cell: c, value: v }
            if c.index() == 42 && v.value() == 50
        ));
    }

    #[test]
    fn test_add_roundtrip() {
        let mutation = BoundaryMutation::Add {
            cell: cell(10),
            delta: 5,
        };
        let morphism = ProgMor::from(mutation);
        let back: Vec<BoundaryMutation> = morphism.into();
        assert_eq!(back.len(), 1);
        assert!(matches!(
            back[0],
            BoundaryMutation::Add { cell: c, delta: 5 }
            if c.index() == 10
        ));
    }

    #[test]
    fn test_sub_conversion() {
        let mutation = BoundaryMutation::Sub {
            cell: cell(20),
            delta: 3,
        };
        let morphism = ProgMor::from(mutation);

        // Sub with delta 3 becomes AddBudget(-3)
        if let ProgMor::CellMutation(cm) = morphism {
            assert!(matches!(cm.op, CellOp::AddBudget(-3)));
        } else {
            panic!("Expected CellMutation");
        }
    }

    #[test]
    fn test_mirror_roundtrip() {
        let mutation = BoundaryMutation::Mirror { cell: cell(100) };
        let morphism = ProgMor::from(mutation);
        let back: Vec<BoundaryMutation> = morphism.into();
        assert_eq!(back.len(), 1);
        assert!(matches!(
            back[0],
            BoundaryMutation::Mirror { cell: c }
            if c.index() == 100
        ));
    }

    #[test]
    fn test_swap_roundtrip() {
        let mutation = BoundaryMutation::Swap {
            cell_a: cell(5),
            cell_b: cell(10),
        };
        let morphism = ProgMor::from(mutation);

        assert!(matches!(
            morphism,
            ProgMor::Conserved(ConservedOp::Swap { .. })
        ));

        let back: Vec<BoundaryMutation> = morphism.into();
        assert_eq!(back.len(), 1);
        assert!(matches!(back[0], BoundaryMutation::Swap { .. }));
    }

    #[test]
    fn test_transfer_roundtrip() {
        let mutation = BoundaryMutation::Transfer {
            source: cell(0),
            target: cell(100),
            amount: 10,
        };
        let morphism = ProgMor::from(mutation);

        assert!(matches!(
            morphism,
            ProgMor::Conserved(ConservedOp::Transfer { .. })
        ));

        let back: Vec<BoundaryMutation> = morphism.into();
        assert_eq!(back.len(), 1);
        assert!(matches!(back[0], BoundaryMutation::Transfer { .. }));
    }

    #[test]
    fn test_noop_roundtrip() {
        let mutation = BoundaryMutation::NoOp;
        let morphism = ProgMor::from(mutation);
        assert!(matches!(morphism, ProgMor::Id));

        let back: Vec<BoundaryMutation> = morphism.into();
        assert!(back.is_empty());
    }

    #[test]
    fn test_mutations_to_morphism_empty() {
        let morphism = mutations_to_morphism(&[]);
        assert!(matches!(morphism, ProgMor::Id));
    }

    #[test]
    fn test_mutations_to_morphism_single() {
        let mutations = vec![BoundaryMutation::Set {
            cell: cell(0),
            value: Res96::new(42),
        }];
        let morphism = mutations_to_morphism(&mutations);
        assert!(matches!(morphism, ProgMor::CellMutation(_)));
    }

    #[test]
    fn test_mutations_to_morphism_multiple() {
        let mutations = vec![
            BoundaryMutation::Set {
                cell: cell(0),
                value: Res96::new(10),
            },
            BoundaryMutation::Add {
                cell: cell(1),
                delta: 5,
            },
        ];
        let morphism = mutations_to_morphism(&mutations);
        assert!(matches!(morphism, ProgMor::Composite(_)));
    }

    #[test]
    fn test_is_direct_conversion() {
        assert!(ProgMor::Id.is_direct_conversion());
        assert!(ProgMor::set(cell(0), Res96::new(42)).is_direct_conversion());
        assert!(ProgMor::swap(cell(0), cell(1)).is_direct_conversion());
        assert!(ProgMor::transfer(cell(0), cell(1), 5).is_direct_conversion());
    }
}
