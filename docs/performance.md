# Performance

This project aims to scale to medium-to-large vaults with thousands of Markdown files.

## Goals

- Efficient filesystem traversal with ignore support
- Parallel analysis where safe
- Incremental work where possible
- Low memory overhead

## Techniques (planned)

1. Traversal
   - Use `ignore` crate for gitignore-style filtering and `.gitignore` honor
   - Support `kb.ignore` additional patterns
   - Use `walkdir` for directory walking when customized behavior is needed

2. Parsing
   - `pulldown-cmark` with SIMD feature for fast Markdown parsing
   - YAML front matter parsed via `serde_yaml`
   - Optional memory-mapped file reading behind the `mmap` feature

3. Concurrency
   - Use `rayon` for parallel iteration over files
   - Bounded channels or work-stealing iterators where appropriate

4. Caching (future)
   - Content hashing to skip unchanged files
   - On-disk cache under `.kb/` directory

## Configuration

- `KB_LOG` environment variable to drive `tracing-subscriber` filtering, e.g.
  - `RUST_LOG=info,kb_core=debug` (or via `KB_LOG` in CLI)
- Format selectable between human|json to trade readability vs. throughput

## Benchmarks (TBD)

- Synthetic vault generator to produce N files with controlled link/tag density
- Throughput and latency measurements across file counts and sizes
- Memory footprint tracking

See also:
- [`docs/usage.md`](docs/usage.md)
- [`docs/rules.md`](docs/rules.md)