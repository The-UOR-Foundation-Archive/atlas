//! OpenAPI Documentation Generation
//!
//! This module generates OpenAPI 3.0 specifications for the Atlas API.

use utoipa::OpenApi;

/// OpenAPI documentation
#[derive(OpenApi)]
#[openapi(
    info(
        title = "Atlas API",
        version = "0.1.0",
        description = "Atlas computational framework with Lean4-verified primitives.\n\n\
                      The system derives from exactly two axioms:\n\
                      1. Triality = 3 (S₃ outer automorphism of Spin(8))\n\
                      2. Octonion Dimension = 8 (non-associative division algebra)\n\n\
                      Everything else—513 orbits, 12,288 boundary cells, 196,884-dimensional Griess algebra—is mathematically necessary, not arbitrary.",
        contact(
            name = "UOR Foundation",
            email = "atlas@uor.foundation"
        ),
        license(
            name = "MIT OR Apache-2.0"
        )
    ),
    components(
        schemas(
            crate::cosmos::Cosmos,
            crate::cosmos::Constants,
            crate::operations::BoundaryGetRequest,
            crate::operations::BoundaryGetResponse,
            crate::operations::MatmulRequest,
            crate::operations::MatmulResponse,
        )
    ),
    tags(
        (name = "cosmos", description = "Cosmos operations"),
        (name = "boundary", description = "Boundary operations"),
        (name = "atlas", description = "Atlas category operations"),
        (name = "compute", description = "High-performance computations"),
    )
)]
pub struct ApiDoc;

impl ApiDoc {
    /// Generate OpenAPI JSON
    #[must_use]
    pub fn json() -> String {
        Self::openapi()
            .to_json()
            .expect("Failed to serialize OpenAPI to JSON")
    }

    /// Generate OpenAPI YAML
    #[must_use]
    pub fn yaml() -> String {
        Self::openapi()
            .to_yaml()
            .expect("Failed to serialize OpenAPI to YAML")
    }

    /// Write OpenAPI spec to files
    ///
    /// # Errors
    ///
    /// Returns error if file write fails
    pub fn write_files(json_path: &str, yaml_path: &str) -> std::io::Result<()> {
        std::fs::write(json_path, Self::json())?;
        std::fs::write(yaml_path, Self::yaml())?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Once;

    static INIT: Once = Once::new();

    /// Ensure Lean runtime is initialized before tests
    fn ensure_lean_initialized() {
        INIT.call_once(|| {
            atlas_lean_ffi::init::initialize();
        });
    }

    #[test]
    fn test_openapi_generation() {
        ensure_lean_initialized();
        let json = ApiDoc::json();
        assert!(json.contains("Atlas API"));
        assert!(json.contains("Triality"));

        let yaml = ApiDoc::yaml();
        assert!(yaml.contains("Atlas API"));
    }
}
