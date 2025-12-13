# Tracing Guide for Atlas Users

Atlas uses the Rust `tracing` ecosystem for structured logging and observability. This guide explains how to enable and configure tracing in your applications that use Atlas.

## Table of Contents

- [Quick Start](#quick-start)
- [Tracing Levels](#tracing-levels)
- [Configuration](#configuration)
- [Performance Considerations](#performance-considerations)
- [Integration Examples](#integration-examples)
- [Troubleshooting](#troubleshooting)

## Quick Start

### Step 1: Add Dependencies

Add `tracing-subscriber` to your `Cargo.toml`:

```toml
[dependencies]
atlas = "0.1"
tracing-subscriber = { version = "0.3", features = ["env-filter"] }
```

### Step 2: Initialize the Subscriber

In your application's `main.rs` or initialization code:

```rust
use tracing_subscriber::{fmt, EnvFilter};

fn main() {
    // Initialize tracing subscriber
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::from_default_env())
        .init();

    // Now use Atlas...
    let cosmos = atlas::Cosmos::new();
}
```

### Step 3: Control Verbosity

Set the `RUST_LOG` environment variable to control what gets logged:

```bash
# Default: show INFO and above
RUST_LOG=info cargo run

# Show DEBUG for atlas-runtime only
RUST_LOG=atlas_runtime=debug cargo run

# Show everything (very verbose)
RUST_LOG=trace cargo run

# Fine-grained control
RUST_LOG=atlas_api=info,atlas_runtime=debug,atlas_memory=trace cargo run
```

## Tracing Levels

Atlas emits structured events at different levels:

### ERROR

**Critical failures** that indicate bugs or environmental problems:

- Conservation law violations (indicates computational error)
- Cell index out of bounds
- Page I/O failures
- Invalid page data

**Example output:**
```
2024-01-15T10:23:45.123Z ERROR atlas_runtime: Conservation law violated initial_budget=100 final_budget=95 delta=-5
```

### WARN

**Non-fatal issues** that may impact performance:

- Low locality with large operation counts
- LRU cache thrashing
- Suboptimal parallel execution patterns

**Example output:**
```
2024-01-15T10:23:45.456Z  WARN atlas_runtime: Large operation with low locality mutation_count=150000 locality=0.42
```

### INFO

**High-level operations** useful for understanding application flow:

- Operation execution start/complete
- Matrix multiplication invocations
- Boundary value queries
- Major phase transitions

**Example output:**
```
2024-01-15T10:23:45.789Z  INFO atlas_api::operations: matmul_large size=256
2024-01-15T10:23:46.012Z  INFO atlas_api::cosmos: Cosmos::new
```

### DEBUG

**Detailed execution flow** for debugging:

- Algorithm parameters (matrix dimensions, tile counts)
- Partition statistics
- CRT operation details
- Decision points (parallel vs sequential execution)

**Example output:**
```
2024-01-15T10:23:45.890Z DEBUG atlas_api::operations: matmul_primitives n=256
2024-01-15T10:23:45.891Z DEBUG atlas_runtime: Parallel execution decision locality_ratio=0.97 parallel_threshold=0.95 mutation_count=100000 decision="parallel"
```

### TRACE

**Fine-grained details** (only enable when debugging specific issues):

- Individual mutation applications
- LRU cache hits/misses
- Page loads/stores
- Per-iteration details

**Example output:**
```
2024-01-15T10:23:45.900Z TRACE atlas_memory: load_page vstart=0 count=256
2024-01-15T10:23:45.901Z TRACE atlas_runtime: Cache hit - updating LRU page=42
```

## Configuration

### Basic Configuration

```rust
use tracing_subscriber::fmt;

// Simple format (human-readable)
tracing_subscriber::fmt()
    .init();
```

### With Environment Filter

```rust
use tracing_subscriber::{fmt, EnvFilter};

tracing_subscriber::fmt()
    .with_env_filter(
        EnvFilter::try_from_default_env()
            .unwrap_or_else(|_| EnvFilter::new("info"))
    )
    .init();
```

### With Timestamps and Line Numbers

```rust
tracing_subscriber::fmt()
    .with_env_filter(EnvFilter::from_default_env())
    .with_target(true)           // Show module path
    .with_thread_ids(true)        // Show thread IDs
    .with_line_number(true)       // Show line numbers
    .with_file(true)              // Show file names
    .init();
```

### JSON Format (for Production)

```rust
tracing_subscriber::fmt()
    .json()                       // JSON format for log aggregation
    .with_env_filter(EnvFilter::from_default_env())
    .init();
```

**Example JSON output:**
```json
{"timestamp":"2024-01-15T10:23:45.789Z","level":"INFO","target":"atlas_api::operations","fields":{"size":256},"span":{"name":"matmul_large"}}
```

### Custom Format

```rust
tracing_subscriber::fmt()
    .with_env_filter(EnvFilter::from_default_env())
    .compact()                    // Compact format (less verbose)
    .init();
```

## Performance Considerations

### Overhead by Level

| Configuration | Overhead | Use Case |
|--------------|----------|----------|
| Feature disabled | **0%** | Never want tracing |
| No subscriber active | **<0.1%** | Default for libraries |
| INFO level | **~1-2%** | Production deployments |
| DEBUG level | **~3-5%** | Development/staging |
| TRACE level | **~5-10%** | Debugging specific issues |

### Best Practices for Production

1. **Use INFO level** as default:
   ```bash
   RUST_LOG=info
   ```

2. **Enable DEBUG for specific modules** when investigating issues:
   ```bash
   RUST_LOG=info,atlas_runtime=debug
   ```

3. **Avoid TRACE in hot paths** unless actively debugging:
   - TRACE level creates many events in performance-critical code
   - Only enable temporarily when needed

4. **Use async logging** for high-throughput applications:
   ```rust
   use tracing_appender::non_blocking;

   let (non_blocking, _guard) = non_blocking(std::io::stdout());
   tracing_subscriber::fmt()
       .with_writer(non_blocking)
       .init();
   ```

### Disabling Tracing

To completely disable tracing overhead:

```toml
[dependencies]
atlas = { version = "0.1", default-features = false }
```

Or explicitly disable the feature:

```toml
[dependencies]
atlas = { version = "0.1", default-features = false, features = ["parallel", "mmap"] }
```

## Integration Examples

### OpenTelemetry Integration

Export traces to OpenTelemetry-compatible backends (Jaeger, Zipkin, etc.):

```toml
[dependencies]
tracing-opentelemetry = "0.22"
opentelemetry = "0.21"
opentelemetry-jaeger = "0.20"
```

```rust
use opentelemetry::global;
use tracing_subscriber::layer::SubscriberExt;
use tracing_subscriber::Registry;

fn main() {
    // Initialize Jaeger exporter
    let tracer = opentelemetry_jaeger::new_agent_pipeline()
        .with_service_name("atlas-app")
        .install_simple()
        .expect("Failed to initialize Jaeger exporter");

    // Create OpenTelemetry layer
    let telemetry = tracing_opentelemetry::layer().with_tracer(tracer);

    // Create subscriber with OpenTelemetry layer
    let subscriber = Registry::default().with(telemetry);
    tracing::subscriber::set_global_default(subscriber)
        .expect("Failed to set subscriber");

    // Your Atlas application code...
    let cosmos = atlas::Cosmos::new();

    // Shutdown tracer on exit
    global::shutdown_tracer_provider();
}
```

### File Logging with Rotation

```toml
[dependencies]
tracing-appender = "0.2"
```

```rust
use tracing_appender::rolling::{RollingFileAppender, Rotation};
use tracing_subscriber::fmt;

fn main() {
    // Create a file appender that rotates daily
    let file_appender = RollingFileAppender::new(
        Rotation::DAILY,
        "/var/log/atlas",
        "atlas.log"
    );

    tracing_subscriber::fmt()
        .with_writer(file_appender)
        .with_env_filter(EnvFilter::from_default_env())
        .init();

    // Your Atlas application...
}
```

### Multiple Subscribers (Console + File)

```rust
use tracing_subscriber::{layer::SubscriberExt, Registry};

fn main() {
    // Console layer
    let console_layer = tracing_subscriber::fmt::layer()
        .with_writer(std::io::stdout);

    // File layer
    let file_appender = tracing_appender::rolling::daily("/var/log/atlas", "atlas.log");
    let file_layer = tracing_subscriber::fmt::layer()
        .json()
        .with_writer(file_appender);

    // Combine layers
    let subscriber = Registry::default()
        .with(console_layer)
        .with(file_layer);

    tracing::subscriber::set_global_default(subscriber)
        .expect("Failed to set subscriber");
}
```

### Custom Filtering

```rust
use tracing_subscriber::{EnvFilter, fmt};

fn main() {
    let filter = EnvFilter::new("info")
        // Enable debug for specific modules
        .add_directive("atlas_runtime=debug".parse().unwrap())
        .add_directive("atlas_memory=debug".parse().unwrap())
        // Disable noisy dependencies
        .add_directive("tokio=warn".parse().unwrap());

    tracing_subscriber::fmt()
        .with_env_filter(filter)
        .init();
}
```

## Troubleshooting

### No Output When Running

**Problem:** No tracing output appears when running your application.

**Solutions:**

1. Ensure you've initialized a subscriber:
   ```rust
   tracing_subscriber::fmt().init();
   ```

2. Check `RUST_LOG` environment variable:
   ```bash
   RUST_LOG=debug cargo run
   ```

3. Verify the tracing feature is enabled:
   ```toml
   atlas = { version = "0.1", features = ["tracing"] }  # Usually enabled by default
   ```

### Too Much Output

**Problem:** TRACE level generates overwhelming amounts of data.

**Solution:** Use more granular filtering:

```bash
# Only show TRACE for specific module
RUST_LOG=info,atlas_runtime::page_store=trace cargo run
```

### Performance Impact

**Problem:** Application is slow with tracing enabled.

**Solutions:**

1. Reduce verbosity:
   ```bash
   RUST_LOG=info  # Instead of debug or trace
   ```

2. Use async logging:
   ```rust
   use tracing_appender::non_blocking;
   let (non_blocking, _guard) = non_blocking(std::io::stdout());
   tracing_subscriber::fmt()
       .with_writer(non_blocking)
       .init();
   ```

3. Disable tracing for production:
   ```toml
   [dependencies]
   atlas = { version = "0.1", default-features = false, features = ["parallel", "mmap"] }
   ```

### Structured Fields Not Showing

**Problem:** Structured fields (like `size=256`) don't appear.

**Solution:** Use JSON format or ensure your formatter supports fields:

```rust
tracing_subscriber::fmt()
    .json()  // JSON always shows structured fields
    .init();
```

## Advanced Topics

### Conditional Tracing

You can programmatically check if a tracing level is enabled before expensive operations:

```rust
use tracing::Level;

if tracing::enabled!(Level::DEBUG) {
    let expensive_debug_info = compute_statistics();
    tracing::debug!(?expensive_debug_info, "Computed stats");
}
```

### Custom Spans

Create custom spans in your application code that integrates with Atlas tracing:

```rust
use tracing::info_span;

fn process_batch() {
    let _span = info_span!("batch_processing", batch_size=1000).entered();

    // Your code that uses Atlas
    let cosmos = atlas::Cosmos::new();
    let result = cosmos.matmul_large(256, 256);

    // Span automatically closes when _span is dropped
}
```

### Filtering by Module Path

```bash
# Show everything from atlas-runtime, but only INFO from other crates
RUST_LOG=atlas_runtime=trace,atlas=info

# Multiple specific modules
RUST_LOG=atlas_runtime::page_store=trace,atlas_api::operations=debug
```

## Further Reading

- [Tracing Documentation](https://docs.rs/tracing/)
- [Tracing Subscriber Guide](https://docs.rs/tracing-subscriber/)
- [OpenTelemetry Rust](https://github.com/open-telemetry/opentelemetry-rust)
- [Atlas API Documentation](https://docs.rs/atlas/)

## Support

For issues related to tracing in Atlas:
- Open an issue at https://github.com/UOR-Foundation/atlas/issues
- Check existing discussions for tracing-related topics
