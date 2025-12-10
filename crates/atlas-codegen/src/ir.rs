//! Intermediate Representation for Computational Cosmos definitions
//!
//! This module defines the data structures that represent extracted Lean4
//! definitions before they are converted to Rust code.

use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Source location in a Lean4 file
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SourceLoc {
    pub file: String,
    pub line: u32,
    pub column: u32,
}

impl SourceLoc {
    pub fn new(file: impl Into<String>, line: u32, column: u32) -> Self {
        Self {
            file: file.into(),
            line,
            column,
        }
    }
}

/// An axiom definition (irreducible constant)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Axiom {
    /// Name of the axiom (e.g., "triality", "octonionDim")
    pub name: String,
    /// Value of the axiom
    pub value: u64,
    /// Documentation comment
    pub doc: Option<String>,
    /// Source location
    pub source: SourceLoc,
}

/// Derivation level for constants
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DerivationLevel {
    /// Level 0: Axiomatic (triality=3, octonionDim=8)
    Axiomatic,
    /// Level 1: First-order derived (centralCharge=24)
    Level1,
    /// Level 2: Second-order derived (48, 96, 256)
    Level2,
    /// Level 3: Composite (768, 2048, 12288)
    Level3,
    /// Level 4: Emergent via Burnside (513)
    Level4,
}

/// Expression type for derivations
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum Expr {
    /// Literal value
    Literal(u64),
    /// Reference to another constant
    Ref(String),
    /// Binary operation
    BinOp {
        op: BinOpKind,
        left: Box<Expr>,
        right: Box<Expr>,
    },
    /// Power operation
    Pow { base: Box<Expr>, exp: u32 },
    /// LCM operation
    Lcm(Box<Expr>, Box<Expr>),
    /// GCD operation
    Gcd(Box<Expr>, Box<Expr>),
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub enum BinOpKind {
    Add,
    Sub,
    Mul,
    Div,
    Mod,
}

/// A derived constant
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DerivedConstant {
    /// Name of the constant
    pub name: String,
    /// Derivation level
    pub level: DerivationLevel,
    /// How this constant is derived
    pub derivation: Expr,
    /// Computed value
    pub value: u64,
    /// Documentation comment
    pub doc: Option<String>,
    /// Source location
    pub source: SourceLoc,
}

/// A type definition
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TypeDef {
    /// Name of the type
    pub name: String,
    /// Kind of type
    pub kind: TypeKind,
    /// Documentation comment
    pub doc: Option<String>,
    /// Source location
    pub source: SourceLoc,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum TypeKind {
    /// Modular integer type (ZMod<N>)
    ZMod { modulus: String },
    /// Enumeration type
    Enum { variants: Vec<String> },
    /// Structure type
    Struct { fields: Vec<(String, String)> },
    /// Type alias
    Alias { target: String },
}

/// An operation definition
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OpDef {
    /// Name of the operation
    pub name: String,
    /// Type this operation is defined on
    pub self_type: String,
    /// Return type
    pub return_type: String,
    /// Parameters (name, type)
    pub params: Vec<(String, String)>,
    /// Implementation body (simplified)
    pub body: OpBody,
    /// Documentation comment
    pub doc: Option<String>,
    /// Reference to proof theorem
    pub proof_ref: Option<String>,
    /// Source location
    pub source: SourceLoc,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum OpBody {
    /// Simple expression
    Expr(String),
    /// Conditional
    Conditional {
        condition: String,
        if_true: String,
        if_false: String,
    },
    /// Match expression
    Match {
        scrutinee: String,
        arms: Vec<(String, String)>,
    },
}

/// A theorem (for reference and validation)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Theorem {
    /// Name of the theorem
    pub name: String,
    /// Statement of the theorem
    pub statement: String,
    /// Is this theorem used for code generation?
    pub generates_code: bool,
    /// Source location
    pub source: SourceLoc,
}

/// Complete specification extracted from Lean4
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CosmosSpec {
    /// Axioms (triality, octonionDim)
    pub axioms: Vec<Axiom>,
    /// Derived constants (all levels)
    pub constants: Vec<DerivedConstant>,
    /// Type definitions
    pub types: Vec<TypeDef>,
    /// Operation definitions
    pub operations: Vec<OpDef>,
    /// Theorems for reference
    pub theorems: Vec<Theorem>,
    /// Mapping from Lean4 names to Rust names
    pub name_map: HashMap<String, String>,
}

impl CosmosSpec {
    /// Create an empty specification
    pub fn new() -> Self {
        Self {
            axioms: Vec::new(),
            constants: Vec::new(),
            types: Vec::new(),
            operations: Vec::new(),
            theorems: Vec::new(),
            name_map: HashMap::new(),
        }
    }

    /// Validate the specification for consistency
    pub fn validate(&self) -> Result<(), ValidationError> {
        // Check that we have the two required axioms
        let has_triality = self.axioms.iter().any(|a| a.name == "triality");
        let has_octonion = self.axioms.iter().any(|a| a.name == "octonionDim");

        if !has_triality {
            return Err(ValidationError::MissingAxiom("triality".into()));
        }
        if !has_octonion {
            return Err(ValidationError::MissingAxiom("octonionDim".into()));
        }

        // Verify axiom values
        for axiom in &self.axioms {
            match axiom.name.as_str() {
                "triality" if axiom.value != 3 => {
                    return Err(ValidationError::InvalidAxiomValue {
                        name: axiom.name.clone(),
                        expected: 3,
                        found: axiom.value,
                    });
                }
                "octonionDim" if axiom.value != 8 => {
                    return Err(ValidationError::InvalidAxiomValue {
                        name: axiom.name.clone(),
                        expected: 8,
                        found: axiom.value,
                    });
                }
                _ => {}
            }
        }

        // Verify derived constant values
        for constant in &self.constants {
            let expected = self.evaluate_expr(&constant.derivation)?;
            if constant.value != expected {
                return Err(ValidationError::InconsistentDerivation {
                    name: constant.name.clone(),
                    expected,
                    found: constant.value,
                });
            }
        }

        Ok(())
    }

    /// Evaluate an expression to get its value
    pub fn evaluate_expr(&self, expr: &Expr) -> Result<u64, ValidationError> {
        match expr {
            Expr::Literal(v) => Ok(*v),
            Expr::Ref(name) => {
                // Look up in axioms first
                if let Some(axiom) = self.axioms.iter().find(|a| &a.name == name) {
                    return Ok(axiom.value);
                }
                // Then in constants
                if let Some(constant) = self.constants.iter().find(|c| &c.name == name) {
                    return Ok(constant.value);
                }
                Err(ValidationError::UnknownReference(name.clone()))
            }
            Expr::BinOp { op, left, right } => {
                let l = self.evaluate_expr(left)?;
                let r = self.evaluate_expr(right)?;
                Ok(match op {
                    BinOpKind::Add => l + r,
                    BinOpKind::Sub => l - r,
                    BinOpKind::Mul => l * r,
                    BinOpKind::Div => l / r,
                    BinOpKind::Mod => l % r,
                })
            }
            Expr::Pow { base, exp } => {
                let b = self.evaluate_expr(base)?;
                Ok(b.pow(*exp))
            }
            Expr::Lcm(a, b) => {
                let av = self.evaluate_expr(a)?;
                let bv = self.evaluate_expr(b)?;
                Ok(lcm(av, bv))
            }
            Expr::Gcd(a, b) => {
                let av = self.evaluate_expr(a)?;
                let bv = self.evaluate_expr(b)?;
                Ok(gcd(av, bv))
            }
        }
    }
}

impl Default for CosmosSpec {
    fn default() -> Self {
        Self::new()
    }
}

/// Validation errors
#[derive(Debug, thiserror::Error)]
pub enum ValidationError {
    #[error("Missing required axiom: {0}")]
    MissingAxiom(String),

    #[error("Invalid axiom value for {name}: expected {expected}, found {found}")]
    InvalidAxiomValue {
        name: String,
        expected: u64,
        found: u64,
    },

    #[error("Inconsistent derivation for {name}: expected {expected}, found {found}")]
    InconsistentDerivation {
        name: String,
        expected: u64,
        found: u64,
    },

    #[error("Unknown reference: {0}")]
    UnknownReference(String),
}

/// Greatest common divisor
fn gcd(a: u64, b: u64) -> u64 {
    if b == 0 {
        a
    } else {
        gcd(b, a % b)
    }
}

/// Least common multiple
fn lcm(a: u64, b: u64) -> u64 {
    a / gcd(a, b) * b
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_evaluate_expr() {
        let mut spec = CosmosSpec::new();
        spec.axioms.push(Axiom {
            name: "triality".into(),
            value: 3,
            doc: None,
            source: SourceLoc::new("test", 1, 1),
        });
        spec.axioms.push(Axiom {
            name: "octonionDim".into(),
            value: 8,
            doc: None,
            source: SourceLoc::new("test", 2, 1),
        });

        // Test literal
        assert_eq!(spec.evaluate_expr(&Expr::Literal(42)).unwrap(), 42);

        // Test reference
        assert_eq!(
            spec.evaluate_expr(&Expr::Ref("triality".into())).unwrap(),
            3
        );

        // Test binary operation: 3 * 8 = 24
        let expr = Expr::BinOp {
            op: BinOpKind::Mul,
            left: Box::new(Expr::Ref("triality".into())),
            right: Box::new(Expr::Ref("octonionDim".into())),
        };
        assert_eq!(spec.evaluate_expr(&expr).unwrap(), 24);

        // Test power: 2^8 = 256 (bytesPerPage = 2^octonionDim)
        let expr = Expr::Pow {
            base: Box::new(Expr::Literal(2)),
            exp: 8,
        };
        assert_eq!(spec.evaluate_expr(&expr).unwrap(), 256);

        // Test LCM: lcm(48, 256) = 768
        let expr = Expr::Lcm(Box::new(Expr::Literal(48)), Box::new(Expr::Literal(256)));
        assert_eq!(spec.evaluate_expr(&expr).unwrap(), 768);
    }
}
