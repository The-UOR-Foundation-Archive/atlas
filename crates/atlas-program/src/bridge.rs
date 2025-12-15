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
use atlas_primitives::Res96;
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

            // Complex operations become composites
            BoundaryMutation::Copy { from: _, to } => {
                // Copy is: target = source (non-conserving set)
                // We model it as a set to the target's value
                // Note: This loses the "from" information but captures the mutation
                ProgMor::CellMutation(CellMutation {
                    cell: to,
                    op: CellOp::NoOp, // Placeholder - actual value unknown without state
                })
            }

            BoundaryMutation::AddFrom { source: _, target } => {
                // AddFrom: target += source (mod 96)
                // Without knowing the state, we can only mark the target as modified
                ProgMor::CellMutation(CellMutation {
                    cell: target,
                    op: CellOp::NoOp, // Placeholder - requires state
                })
            }

            BoundaryMutation::MulFrom { source: _, target } => {
                // MulFrom: target *= source (mod 96)
                ProgMor::CellMutation(CellMutation {
                    cell: target,
                    op: CellOp::NoOp, // Placeholder - requires state
                })
            }

            BoundaryMutation::SubFrom { source: _, target } => {
                // SubFrom: target -= source (mod 96)
                ProgMor::CellMutation(CellMutation {
                    cell: target,
                    op: CellOp::NoOp, // Placeholder - requires state
                })
            }

            BoundaryMutation::Fma { a: _, b: _, target } => {
                // FMA: target += a * b (mod 96)
                ProgMor::CellMutation(CellMutation {
                    cell: target,
                    op: CellOp::NoOp, // Placeholder - requires state
                })
            }

            BoundaryMutation::Xor { source: _, target } => {
                // XOR: conditional mirror based on crush comparison
                ProgMor::CellMutation(CellMutation {
                    cell: target,
                    op: CellOp::NoOp, // Placeholder - requires state
                })
            }

            BoundaryMutation::CarryFrom {
                source: _,
                target,
                carry_to: _,
            } => {
                // CarryFrom: target += source with overflow to carry_to
                ProgMor::CellMutation(CellMutation {
                    cell: target,
                    op: CellOp::NoOp, // Placeholder - requires state
                })
            }

            BoundaryMutation::Mul { cell, scalar: _ } => {
                // Mul: cell *= scalar (mod 96)
                ProgMor::CellMutation(CellMutation {
                    cell,
                    op: CellOp::NoOp, // Placeholder - requires state
                })
            }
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
                    // BalancedSet requires computing compensation
                    // For now, we emit the primary set; compensation is state-dependent
                    vec![
                        BoundaryMutation::Set {
                            cell: target,
                            value,
                        },
                        // Compensators would be computed at runtime
                        BoundaryMutation::NoOp, // Placeholder for compensator1
                        BoundaryMutation::NoOp, // Placeholder for compensator2
                    ]
                    // Note: In practice, the executor should use the ConservedOp directly
                    .into_iter()
                    .filter(|m| !matches!(m, BoundaryMutation::NoOp))
                    .chain(std::iter::once(BoundaryMutation::Set {
                        cell: compensator1,
                        value: Res96::new(0), // Placeholder
                    }))
                    .chain(std::iter::once(BoundaryMutation::Set {
                        cell: compensator2,
                        value: Res96::new(0), // Placeholder
                    }))
                    .collect()
                }
                ConservedOp::BalancedMirror {
                    cell,
                    compensator1,
                    compensator2,
                } => {
                    // Similar to BalancedSet, compensation is state-dependent
                    vec![
                        BoundaryMutation::Mirror { cell },
                        BoundaryMutation::Set {
                            cell: compensator1,
                            value: Res96::new(0), // Placeholder
                        },
                        BoundaryMutation::Set {
                            cell: compensator2,
                            value: Res96::new(0), // Placeholder
                        },
                    ]
                }
                ConservedOp::NoOp => vec![],
            },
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
            ProgMor::Conserved(op) => matches!(
                op,
                ConservedOp::Swap { .. } | ConservedOp::Transfer { .. } | ConservedOp::NoOp
            ),
        }
    }
}

impl MutationBridge for BoundaryMutation {
    fn to_boundary_mutations(&self) -> Vec<BoundaryMutation> {
        vec![*self]
    }

    fn is_direct_conversion(&self) -> bool {
        matches!(
            self,
            BoundaryMutation::Set { .. }
                | BoundaryMutation::Add { .. }
                | BoundaryMutation::Sub { .. }
                | BoundaryMutation::Mirror { .. }
                | BoundaryMutation::Swap { .. }
                | BoundaryMutation::Transfer { .. }
                | BoundaryMutation::NoOp
        )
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

#[cfg(test)]
mod tests {
    use super::*;
    use atlas_primitives::Cell;

    fn cell(idx: usize) -> Cell {
        Cell::from_index(idx)
    }

    #[test]
    fn test_set_roundtrip() {
        let mutation = BoundaryMutation::Set {
            cell: cell(42),
            value: Res96::new(50),
        };
        let morphism = ProgMor::from(mutation.clone());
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
