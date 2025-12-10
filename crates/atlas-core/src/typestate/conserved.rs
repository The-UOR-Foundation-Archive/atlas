//! Conserved<Op> - Operations that preserve total budget
//!
//! A Conserved<Op> wraps an operation that is guaranteed to preserve
//! the total budget of the boundary. This provides compile-time
//! verification that operations maintain the conservation law.

use std::marker::PhantomData;

/// Marker trait for conservation verification status
pub trait ConservationStatus: private::Sealed {}

mod private {
    pub trait Sealed {}
    impl Sealed for super::ConservationChecked {}
    impl Sealed for super::ConservationUnchecked {}
}

/// Operation has been verified to preserve conservation
pub enum ConservationChecked {}
impl ConservationStatus for ConservationChecked {}

/// Operation has not been verified
pub enum ConservationUnchecked {}
impl ConservationStatus for ConservationUnchecked {}

/// Trait for operations that inherently preserve conservation
///
/// Operations implementing this trait guarantee that applying them
/// to a boundary will not change the total budget.
pub trait ConservationPreserving {
    /// The type of boundary this operation applies to
    type Boundary;

    /// Apply the operation to a boundary
    fn apply(&self, boundary: &mut Self::Boundary);

    /// Verify that this operation would preserve conservation
    ///
    /// Returns true if applying this operation maintains total budget.
    /// Some operations (like Mirror, Swap) are inherently conserving
    /// and can return true without inspecting the boundary.
    fn is_conserving(&self) -> bool {
        true
    }
}

/// Wrapper that guarantees an operation preserves conservation
///
/// The typestate parameter `S` tracks whether the operation has been
/// verified. Only `Conserved<Op, ConservationChecked>` operations
/// can be applied where conservation must be maintained.
#[derive(Clone, Debug)]
pub struct Conserved<Op, S: ConservationStatus = ConservationChecked> {
    operation: Op,
    _status: PhantomData<S>,
}

/// Error type for conservation verification
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ConservationError {
    /// Operation would violate conservation
    WouldViolate,
    /// Budget mismatch detected
    BudgetMismatch { expected: i64, actual: i64 },
}

impl std::fmt::Display for ConservationError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ConservationError::WouldViolate => {
                write!(f, "operation would violate conservation law")
            }
            ConservationError::BudgetMismatch { expected, actual } => {
                write!(f, "budget mismatch: expected {}, got {}", expected, actual)
            }
        }
    }
}

impl std::error::Error for ConservationError {}

impl<Op> Conserved<Op, ConservationUnchecked> {
    /// Wrap an operation without checking conservation
    pub fn new_unchecked(operation: Op) -> Self {
        Conserved {
            operation,
            _status: PhantomData,
        }
    }
}

impl<Op: ConservationPreserving> Conserved<Op, ConservationUnchecked> {
    /// Verify and promote to checked state
    pub fn verify(self) -> Result<Conserved<Op, ConservationChecked>, ConservationError> {
        if self.operation.is_conserving() {
            Ok(Conserved {
                operation: self.operation,
                _status: PhantomData,
            })
        } else {
            Err(ConservationError::WouldViolate)
        }
    }
}

impl<Op: ConservationPreserving> Conserved<Op, ConservationChecked> {
    /// Create a pre-verified conserved operation
    ///
    /// This is for operations that are inherently conserving
    /// and don't need runtime verification.
    pub fn new_inherent(operation: Op) -> Self {
        Conserved {
            operation,
            _status: PhantomData,
        }
    }

    /// Apply the operation (only available when verified)
    pub fn apply(self, boundary: &mut Op::Boundary) {
        self.operation.apply(boundary);
    }

    /// Apply by reference (doesn't consume self)
    pub fn apply_ref(&self, boundary: &mut Op::Boundary) {
        self.operation.apply(boundary);
    }

    /// Get reference to the inner operation
    pub fn inner(&self) -> &Op {
        &self.operation
    }

    /// Consume and return the inner operation
    pub fn into_inner(self) -> Op {
        self.operation
    }
}

/// A sequence of conservation-preserving operations
///
/// If each operation in the sequence preserves conservation,
/// then the entire sequence preserves conservation.
#[derive(Clone, Debug)]
pub struct ConservedSequence<Op: ConservationPreserving> {
    operations: Vec<Op>,
}

impl<Op: ConservationPreserving> ConservedSequence<Op> {
    /// Create a new empty sequence
    pub fn new() -> Self {
        ConservedSequence {
            operations: Vec::new(),
        }
    }

    /// Add an operation to the sequence
    pub fn push(&mut self, op: Op) {
        self.operations.push(op);
    }

    /// Apply all operations in sequence
    pub fn apply_all(&self, boundary: &mut Op::Boundary) {
        for op in &self.operations {
            op.apply(boundary);
        }
    }

    /// Number of operations in the sequence
    pub fn len(&self) -> usize {
        self.operations.len()
    }

    /// Check if sequence is empty
    pub fn is_empty(&self) -> bool {
        self.operations.is_empty()
    }
}

impl<Op: ConservationPreserving> Default for ConservedSequence<Op> {
    fn default() -> Self {
        Self::new()
    }
}

impl<Op: ConservationPreserving> ConservationPreserving for ConservedSequence<Op> {
    type Boundary = Op::Boundary;

    fn apply(&self, boundary: &mut Self::Boundary) {
        self.apply_all(boundary);
    }

    fn is_conserving(&self) -> bool {
        // A sequence is conserving if all its operations are conserving
        self.operations.iter().all(|op| op.is_conserving())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Mock operation for testing
    struct MockOp {
        conserving: bool,
        applied: std::cell::Cell<bool>,
    }

    impl ConservationPreserving for MockOp {
        type Boundary = ();

        fn apply(&self, _boundary: &mut ()) {
            self.applied.set(true);
        }

        fn is_conserving(&self) -> bool {
            self.conserving
        }
    }

    #[test]
    fn test_conserved_verify_success() {
        let op = MockOp {
            conserving: true,
            applied: std::cell::Cell::new(false),
        };
        let wrapped = Conserved::new_unchecked(op);
        let verified = wrapped.verify();
        assert!(verified.is_ok());
    }

    #[test]
    fn test_conserved_verify_failure() {
        let op = MockOp {
            conserving: false,
            applied: std::cell::Cell::new(false),
        };
        let wrapped = Conserved::new_unchecked(op);
        let verified = wrapped.verify();
        assert!(verified.is_err());
    }

    #[test]
    fn test_conserved_apply() {
        let op = MockOp {
            conserving: true,
            applied: std::cell::Cell::new(false),
        };
        let wrapped = Conserved::new_inherent(op);
        let mut boundary = ();
        wrapped.apply(&mut boundary);
        // Can't check applied since we consumed the wrapper
    }

    #[test]
    fn test_conserved_sequence() {
        let mut seq = ConservedSequence::<MockOp>::new();
        seq.push(MockOp {
            conserving: true,
            applied: std::cell::Cell::new(false),
        });
        seq.push(MockOp {
            conserving: true,
            applied: std::cell::Cell::new(false),
        });

        assert_eq!(seq.len(), 2);
        assert!(seq.is_conserving());
    }
}
