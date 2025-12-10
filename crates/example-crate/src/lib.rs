//! Example Crate
//!
//! This crate demonstrates the workspace structure pattern.
//! Replace this with your actual crate functionality.

use thiserror::Error;

/// Errors that can occur in this crate.
#[derive(Error, Debug)]
pub enum Error {
    /// An invalid argument was provided.
    #[error("invalid argument: {0}")]
    InvalidArgument(String),
}

/// Result type alias for this crate.
pub type Result<T> = std::result::Result<T, Error>;

/// An example struct demonstrating the crate pattern.
///
/// # Examples
///
/// ```
/// use example_crate::Example;
///
/// let example = Example::new("test");
/// assert_eq!(example.name(), "test");
/// ```
#[derive(Debug, Clone)]
pub struct Example {
    name: String,
}

impl Example {
    /// Creates a new Example with the given name.
    ///
    /// # Examples
    ///
    /// ```
    /// use example_crate::Example;
    ///
    /// let example = Example::new("my-example");
    /// ```
    #[must_use]
    pub fn new(name: impl Into<String>) -> Self {
        Self { name: name.into() }
    }

    /// Returns the name of this example.
    #[must_use]
    pub fn name(&self) -> &str {
        &self.name
    }

    /// Validates the example name.
    ///
    /// # Errors
    ///
    /// Returns an error if the name is empty.
    pub fn validate(&self) -> Result<()> {
        if self.name.is_empty() {
            return Err(Error::InvalidArgument("name cannot be empty".to_string()));
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_example_new() {
        let example = Example::new("test");
        assert_eq!(example.name(), "test");
    }

    #[test]
    fn test_example_validate_success() {
        let example = Example::new("valid");
        assert!(example.validate().is_ok());
    }

    #[test]
    fn test_example_validate_empty_name() {
        let example = Example::new("");
        let result = example.validate();
        assert!(result.is_err());
    }

    #[test]
    fn test_error_display() {
        let err = Error::InvalidArgument("test".to_string());
        assert_eq!(err.to_string(), "invalid argument: test");
    }
}
