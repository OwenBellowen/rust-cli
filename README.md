# rust-cli

A Rust workspace containing:
- `kb-core` — core library for knowledge base discovery, parsing, and reporting
- `kb` — CLI tool powered by `kb-core`

Status: scaffold with minimal, compilable stubs. TODOs are left where detailed logic will be implemented.

## Prerequisites

- Rust (stable channel)
- Optional: `just` for task running (https://github.com/casey/just)

## Quickstart

Clone/open the workspace and run:

```bash
# Format, lint, build, and test (requires `just`)
just fmt
just clippy
just build
just test

# Or with cargo only:
cargo fmt --all
cargo clippy --all-targets --all-features -- -D warnings
cargo build --workspace
cargo test --workspace
```

Run the CLI:

```bash
# Show help
cargo run -p kb -- --help

# Point to the example fixture vault
cargo run -p kb -- --vault examples/fixture-vault --help
```

## Project Structure

- `crates/kb-core` — library with modules:
  - `config`, `errors`, `fs`, `frontmatter`, `markdown`, `links`, `tags`, `index`, `stats`, `report`
- `crates/kb` — binary crate with subcommands:
  - `lint`, `links`, `tags`, `index`, `stats`
- `docs/` — workspace documentation
- `examples/fixture-vault` — a small example vault layout for local testing

## Development Notes

- The workspace uses resolver = 2 and Rust 2021 edition.
- `rust-toolchain.toml` pins the toolchain to stable with rustfmt and clippy components.
- Windows-friendly: no symlinks; minimal path assumptions.

## License

Licensed under either of
- Apache License, Version 2.0
- MIT license

at your option.