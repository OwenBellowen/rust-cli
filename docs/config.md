# Configuration

`kb-core` will load configuration from `kb.toml` at the vault root, environment variables, and CLI flags (merge order TBD).

## File: `kb.toml`

Example minimal file:

```toml
# Vault name
name = "Fixture Vault"

# Output format: "human" or "json"
format = "human"

# Optional ignore file path (relative to vault root)
ignore_file = "kb.ignore"
```

## Environment Variables (planned)

- `KB_LOG` — tracing filter, e.g. `info,kb_core=debug`
- `KB_FORMAT` — overrides output format

## Precedence (planned)

CLI > env vars > `kb.toml` > defaults.

See also [`docs/usage.md`](docs/usage.md).