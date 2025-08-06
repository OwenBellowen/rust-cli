# Usage

This workspace provides a CLI `kb` to inspect and report on a knowledge base (vault).

Basic usage:

```bash
kb --vault /path/to/vault --help
```

Subcommands (stubs for now):
- `lint` — Validate vault structure and content.
- `links` — Analyze and report links.
- `tags` — Extract and summarize tags.
- `index` — Build a simple content index.
- `stats` — Aggregate basic repository statistics.

Global flags (planned):
- `--vault <PATH>` path to the vault root
- `--format <human|json>`
- `-v, --verbose` increase verbosity (multiple times)
- `-q, --quiet` reduce output

See also:
- [`docs/config.md`](docs/config.md)
- [`docs/rules.md`](docs/rules.md)
- [`docs/performance.md`](docs/performance.md)
- [`docs/contributing.md`](docs/contributing.md)