# justfile for rust-cli workspace

set shell := ["cmd", "/C"]

# Format the entire workspace
fmt:
    cargo fmt --all

# Run clippy with warnings as errors (except on Windows CI peculiar lints)
clippy:
    cargo clippy --all-targets --all-features -- -D warnings

# Run tests (workspace)
test:
    cargo test --workspace

# Build all crates
build:
    cargo build --workspace

# Run kb with default args
run:
    cargo run -p kb -- --help

# Run example: point kb at the fixture vault
run-example:
    cargo run -p kb -- --vault examples/fixture-vault --help