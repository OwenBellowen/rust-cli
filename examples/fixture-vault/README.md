# Fixture Vault

A minimal example vault for local testing of the `kb` CLI.

Structure:
- `docs/` — documentation-style content
- `notes/` — daily and project notes
- `kb.toml` — vault configuration
- `kb.ignore` — additional ignore rules

Try:

```bash
cargo run -p kb -- --vault examples/fixture-vault --help