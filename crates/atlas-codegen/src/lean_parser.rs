//! Lean4 source file parser
//!
//! This module provides utilities for parsing Lean4 source files and
//! extracting definitions, theorems, and documentation.

use anyhow::{Context, Result};
use regex::Regex;
use std::path::Path;

/// A parsed Lean4 definition
#[derive(Debug, Clone)]
pub struct LeanDef {
    /// Kind of definition (def, theorem, structure, inductive, etc.)
    pub kind: DefKind,
    /// Name of the definition
    pub name: String,
    /// Type signature (if available)
    pub type_sig: Option<String>,
    /// Body/value of the definition
    pub body: Option<String>,
    /// Documentation comment
    pub doc: Option<String>,
    /// Line number in source file
    pub line: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DefKind {
    Def,
    Theorem,
    Lemma,
    Structure,
    Inductive,
    Abbrev,
    Instance,
    Class,
    Axiom,
}

impl DefKind {
    fn from_str(s: &str) -> Option<Self> {
        match s {
            "def" => Some(Self::Def),
            "theorem" => Some(Self::Theorem),
            "lemma" => Some(Self::Lemma),
            "structure" => Some(Self::Structure),
            "inductive" => Some(Self::Inductive),
            "abbrev" => Some(Self::Abbrev),
            "instance" => Some(Self::Instance),
            "class" => Some(Self::Class),
            "axiom" => Some(Self::Axiom),
            _ => None,
        }
    }
}

/// Parse a Lean4 source file and extract definitions
pub fn parse_lean_file(path: &Path) -> Result<Vec<LeanDef>> {
    let content = std::fs::read_to_string(path)
        .with_context(|| format!("Failed to read {}", path.display()))?;

    parse_lean_content(&content, path.to_string_lossy().as_ref())
}

/// Parse Lean4 content from a string
pub fn parse_lean_content(content: &str, _filename: &str) -> Result<Vec<LeanDef>> {
    let mut defs = Vec::new();
    let lines: Vec<&str> = content.lines().collect();

    // Regex patterns for Lean4 syntax
    let def_pattern =
        Regex::new(r"^(def|theorem|lemma|structure|inductive|abbrev|instance|class|axiom)\s+(\w+)")
            .unwrap();
    let doc_pattern = Regex::new(r"^/--(.*)--/").unwrap();
    let simple_doc_pattern = Regex::new(r"^--\s*(.*)").unwrap();

    let mut current_doc: Option<String> = None;

    for (line_num, line) in lines.iter().enumerate() {
        let trimmed = line.trim();

        // Check for documentation comments
        if let Some(caps) = doc_pattern.captures(trimmed) {
            current_doc = Some(caps[1].trim().to_string());
            continue;
        }

        // Check for simple doc comments (-- comment)
        if trimmed.starts_with("--") {
            if let Some(caps) = simple_doc_pattern.captures(trimmed) {
                let comment = caps[1].trim();
                // Only treat as doc if it looks like documentation
                if !comment.is_empty() && current_doc.is_none() {
                    // Accumulate simple comments
                }
            }
            continue;
        }

        // Skip attribute lines (we don't use them currently)
        if trimmed.starts_with('@') {
            continue;
        }

        // Check for definition
        if let Some(caps) = def_pattern.captures(trimmed) {
            let kind_str = &caps[1];
            let name = caps[2].to_string();

            if let Some(kind) = DefKind::from_str(kind_str) {
                // Extract type signature and body
                let (type_sig, body) = extract_def_parts(trimmed, &lines, line_num);

                defs.push(LeanDef {
                    kind,
                    name,
                    type_sig,
                    body,
                    doc: current_doc.take(),
                    line: (line_num + 1) as u32,
                });
            }
        } else {
            // Reset doc comment if we see a non-definition line
            current_doc = None;
        }
    }

    Ok(defs)
}

/// Extract type signature and body from a definition
fn extract_def_parts(
    first_line: &str,
    lines: &[&str],
    start_line: usize,
) -> (Option<String>, Option<String>) {
    // Simple extraction: look for := or where
    let mut full_def = first_line.to_string();

    // Handle multi-line definitions
    let mut brace_count = 0;
    let mut paren_count = 0;
    let mut in_string = false;

    for c in first_line.chars() {
        match c {
            '{' if !in_string => brace_count += 1,
            '}' if !in_string => brace_count -= 1,
            '(' if !in_string => paren_count += 1,
            ')' if !in_string => paren_count -= 1,
            '"' => in_string = !in_string,
            _ => {}
        }
    }

    // If definition continues on next lines
    let mut line_idx = start_line + 1;
    while (brace_count > 0 || paren_count > 0) && line_idx < lines.len() {
        let line = lines[line_idx];
        full_def.push('\n');
        full_def.push_str(line);

        for c in line.chars() {
            match c {
                '{' if !in_string => brace_count += 1,
                '}' if !in_string => brace_count -= 1,
                '(' if !in_string => paren_count += 1,
                ')' if !in_string => paren_count -= 1,
                '"' => in_string = !in_string,
                _ => {}
            }
        }

        line_idx += 1;
    }

    // Split at := or where
    if let Some(idx) = full_def.find(":=") {
        let type_part = &full_def[..idx];
        let body_part = &full_def[idx + 2..];

        // Extract type from type_part (after the name and :)
        let type_sig = type_part
            .rfind(':')
            .map(|colon_idx| type_part[colon_idx + 1..].trim().to_string());

        let body = Some(body_part.trim().to_string());
        (type_sig, body)
    } else if let Some(idx) = full_def.find(" where") {
        let type_part = &full_def[..idx];
        let type_sig = type_part
            .rfind(':')
            .map(|colon_idx| type_part[colon_idx + 1..].trim().to_string());
        (type_sig, None)
    } else {
        (None, None)
    }
}

/// Extract a numeric value from a Lean4 expression
pub fn extract_numeric_value(expr: &str) -> Option<u64> {
    let trimmed = expr.trim();

    // Direct numeric literal
    if let Ok(v) = trimmed.parse::<u64>() {
        return Some(v);
    }

    // Handle expressions like "by decide" or "by native_decide" followed by actual value
    // These are proof terms, not values

    // Handle simple arithmetic expressions
    if let Some(result) = evaluate_simple_expr(trimmed) {
        return Some(result);
    }

    None
}

/// Evaluate simple arithmetic expressions
fn evaluate_simple_expr(expr: &str) -> Option<u64> {
    let expr = expr.trim();

    // Direct number
    if let Ok(v) = expr.parse::<u64>() {
        return Some(v);
    }

    // Multiplication: a * b
    if let Some(idx) = expr.find('*') {
        let left = evaluate_simple_expr(&expr[..idx])?;
        let right = evaluate_simple_expr(&expr[idx + 1..])?;
        return Some(left * right);
    }

    // Addition: a + b
    if let Some(idx) = expr.find('+') {
        let left = evaluate_simple_expr(&expr[..idx])?;
        let right = evaluate_simple_expr(&expr[idx + 1..])?;
        return Some(left + right);
    }

    // Power: 2^n or a^b
    if let Some(idx) = expr.find('^') {
        let base = evaluate_simple_expr(&expr[..idx])?;
        let exp = evaluate_simple_expr(&expr[idx + 1..])?;
        return Some(base.pow(exp as u32));
    }

    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_parse_def() {
        let content = r#"
def triality : Nat := 3

def octonionDim : Nat := 8

theorem axiom_product : triality * octonionDim = 24 := by decide
"#;

        let defs = parse_lean_content(content, "test.lean").unwrap();
        assert_eq!(defs.len(), 3);

        assert_eq!(defs[0].name, "triality");
        assert_eq!(defs[0].kind, DefKind::Def);

        assert_eq!(defs[1].name, "octonionDim");

        assert_eq!(defs[2].name, "axiom_product");
        assert_eq!(defs[2].kind, DefKind::Theorem);
    }

    #[test]
    fn test_extract_numeric_value() {
        assert_eq!(extract_numeric_value("3"), Some(3));
        assert_eq!(extract_numeric_value("8"), Some(8));
        assert_eq!(extract_numeric_value("3 * 8"), Some(24));
        assert_eq!(extract_numeric_value("2^11"), Some(2048));
        assert_eq!(extract_numeric_value("48 * 256"), Some(12288));
    }
}
