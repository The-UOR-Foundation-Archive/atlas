//! My Project Library
//!
//! This crate provides the core functionality for the project.

use thiserror::Error;

/// Errors that can occur in this library.
#[derive(Error, Debug)]
pub enum Error {
    #[error("invalid input: {0}")]
    InvalidInput(String),

    #[error("operation failed: {0}")]
    OperationFailed(String),

    #[error(transparent)]
    Io(#[from] std::io::Error),
}

/// Result type alias for this library.
pub type Result<T> = std::result::Result<T, Error>;

/// Configuration for the application.
#[derive(Debug, Clone, Default)]
pub struct Config {
    pub verbose: bool,
}

impl Config {
    /// Creates a new configuration with default values.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Creates a new configuration with verbose mode enabled.
    #[must_use]
    pub fn with_verbose(mut self, verbose: bool) -> Self {
        self.verbose = verbose;
        self
    }
}

/// Adds two numbers together.
///
/// # Examples
///
/// ```
/// use my_project::add;
/// assert_eq!(add(2, 3), 5);
/// ```
#[must_use]
pub const fn add(left: u64, right: u64) -> u64 {
    left + right
}

/// Subtracts the second number from the first.
///
/// # Examples
///
/// ```
/// use my_project::subtract;
/// assert_eq!(subtract(5, 3), 2);
/// ```
#[must_use]
pub const fn subtract(left: u64, right: u64) -> u64 {
    left.saturating_sub(right)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_add() {
        assert_eq!(add(2, 2), 4);
        assert_eq!(add(0, 0), 0);
        assert_eq!(add(u64::MAX, 0), u64::MAX);
    }

    #[test]
    fn test_subtract() {
        assert_eq!(subtract(5, 3), 2);
        assert_eq!(subtract(3, 5), 0); // saturating
        assert_eq!(subtract(0, 0), 0);
    }

    #[test]
    fn test_config_default() {
        let config = Config::new();
        assert!(!config.verbose);
    }

    #[test]
    fn test_config_builder() {
        let config = Config::new().with_verbose(true);
        assert!(config.verbose);
    }

    #[test]
    fn test_error_display() {
        let err = Error::InvalidInput("test".to_string());
        assert_eq!(err.to_string(), "invalid input: test");
    }
}
