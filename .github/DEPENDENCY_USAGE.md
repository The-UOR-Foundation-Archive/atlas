# Using Atlas and Hologram-Backend as Dependencies

This guide explains how to use the Atlas and Hologram-Backend crates from GitHub's private cargo registry in your projects.

## Setup

### 1. Configure Cargo to Use GitHub Packages

Add the following to your `~/.cargo/config.toml`:

```toml
[registries.github]
index = "sparse+https://github.com/YOUR_ORG/atlas.git"
token = "YOUR_GITHUB_TOKEN"

[registry]
default = "github"
```

Replace `YOUR_ORG` with your GitHub organization name and `YOUR_GITHUB_TOKEN` with a Personal Access Token that has `read:packages` permission.

### 2. Generate a GitHub Personal Access Token

1. Go to GitHub Settings → Developer settings → Personal access tokens → Tokens (classic)
2. Click "Generate new token (classic)"
3. Select scopes:
   - `read:packages` (to download packages)
   - `write:packages` (if you need to publish)
4. Copy the generated token

### 3. Set the Token as an Environment Variable

```bash
export CARGO_REGISTRY_TOKEN=your_github_token
```

Or add it to your `~/.cargo/credentials`:

```toml
[registries.github]
token = "your_github_token"
```

## Using in Your Project

### Basic Atlas Dependency

Add to your `Cargo.toml`:

```toml
[dependencies]
atlas = { registry = "github", version = "0.1" }
```

### Hologram-Backend Dependency

```toml
[dependencies]
hologram-backend = { registry = "github", version = "0.1" }
hologram-backend-cpu = { registry = "github", version = "0.1" }  # For CPU execution
```

### With Specific Features

```toml
[dependencies]
atlas = { registry = "github", version = "0.1", features = ["lean-ffi", "parallel"] }
hologram-backend = { registry = "github", version = "0.1", features = ["lean-ffi"] }
```

## Example Project

Here's a complete example:

**Cargo.toml:**
```toml
[package]
name = "my-project"
version = "0.1.0"
edition = "2021"

[dependencies]
# Atlas for mathematical verification and fusion maps
atlas = { registry = "github", version = "0.1", features = ["parallel"] }

# Hologram-backend for execution
hologram-backend = { registry = "github", version = "0.1" }
hologram-backend-cpu = { registry = "github", version = "0.1" }
```

**src/main.rs:**
```rust
use hologram_backend::{ResCRT, ResCRTPacked};
use atlas::fusion::SIGMOID_MAP;

fn main() {
    // Use CRT types from hologram-backend
    let value = ResCRT::from_val(42);
    println!("CRT value: {:?}", value);
    
    // Use fusion maps from atlas
    let sigmoid_result = atlas::fusion::apply_class_map(42, &SIGMOID_MAP);
    println!("Sigmoid class: {}", sigmoid_result);
}
```

## Architecture

```
Your Project
    ↓ depends on
hologram-backend (execution layer)
    ├── ResCRT types
    ├── Backend trait
    └── ISA definition
    ↓ depends on
atlas (verification layer)
    ├── Fusion maps (SIGMOID_MAP, etc.)
    ├── Lean4 proofs
    └── Mathematical primitives
```

## CI/CD Integration

### GitHub Actions

Add this to your project's `.github/workflows/ci.yml`:

```yaml
- name: Configure cargo for GitHub packages
  run: |
    mkdir -p ~/.cargo
    echo '[registries.github]' >> ~/.cargo/config.toml
    echo 'index = "sparse+https://github.com/YOUR_ORG/atlas.git"' >> ~/.cargo/config.toml
    echo 'token = "${{ secrets.GITHUB_TOKEN }}"' >> ~/.cargo/config.toml

- name: Build
  run: cargo build --release
  env:
    CARGO_REGISTRIES_GITHUB_TOKEN: ${{ secrets.GITHUB_TOKEN }}
```

## Troubleshooting

### Authentication Errors

If you see authentication errors:
1. Verify your token has `read:packages` permission
2. Check that the token is correctly set in `~/.cargo/config.toml`
3. Ensure the registry index URL matches your organization

### Version Conflicts

If you encounter version conflicts:
```bash
cargo clean
cargo update
```

### Network Issues

For private registries behind corporate proxies:
```toml
[http]
proxy = "http://proxy.example.com:8080"
```

## Publishing New Versions

To publish new versions:

1. Update version in `Cargo.toml`
2. Create a git tag: `git tag v0.1.1`
3. Push the tag: `git push origin v0.1.1`
4. GitHub Actions will automatically publish to the registry

## Support

For issues or questions:
- File an issue on GitHub
- Check the [main README](../README.md) for documentation
- Review the [CLAUDE.md](../CLAUDE.md) for development guidelines
