//! Integration tests for the project.
//!
//! Add integration tests here that test multiple components together.

use my_project::{add, subtract, Config};

#[test]
fn test_arithmetic_operations() {
    assert_eq!(add(10, 5), 15);
    assert_eq!(subtract(10, 5), 5);
}

#[test]
fn test_config_creation() {
    let config = Config::new().with_verbose(true);
    assert!(config.verbose);
}

#[test]
fn test_config_default_values() {
    let config = Config::default();
    assert!(!config.verbose);
}
