# Contributing

Thanks for your interest in contributing!

## Getting Started

1. Install Rust (stable) and the `rustfmt` and `clippy` components. See [`rust-toolchain.toml`](rust-toolchain.toml).
2. Optional: install `just` for convenient task running.
3. Build and test the workspace:

```bash
cargo fmt --all
cargo clippy --all-targets --all-features -- -D warnings
cargo build --workspace
cargo test --workspace
```

## Development

- Keep changes small and focused.
- Add tests for new behavior where reasonable.
- Prefer `anyhow::Result` at leaf binaries and `thiserror` in libraries.
- Use `tracing` for diagnostics; adjust verbosity with env filter.

## Project Layout

- Library: `crates/kb-core`
- CLI: `crates/kb`
- Docs: `docs/`
- Examples: `examples/fixture-vault/`

## License

By contributing, you agree that your contributions are licensed under either:
- Apache License, Version 2.0
- MIT license