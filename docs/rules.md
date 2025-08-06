# Rules

This document outlines the validation and quality rules the CLI will eventually enforce. Current implementation is stubbed; rules listed here are placeholders and subject to change.

## Categories

1. Structure
   - Vault must contain `README.md`
   - `docs/` and `notes/` directories are recommended
   - No binary blobs in `notes/` unless explicitly allowed

2. File Naming
   - Markdown files use `.md`
   - Daily notes follow `YYYY-MM-DD.md`
   - Project notes use kebab-case, e.g., `kb-cli.md`

3. Front Matter
   - Optional YAML front matter:
     - `title` (string)
     - `tags` (array of strings)
     - `aliases` (array of strings)

4. Links
   - Prefer relative links
   - Broken links are reported as warnings or errors (configurable)
   - Support for wiki-links (planned)

5. Tags
   - Inline tags with `#tag-like-this`
   - Tags from front matter merged with inline tags
   - Normalization rules TBD

6. Performance
   - Large files may be memory mapped under the `mmap` feature (planned)
   - Parallel traversal using Rayon

## Severity Levels (planned)

- error — fails `lint`
- warning — reported but does not fail
- info — informational

Configuration in `kb.toml` will tune enabled rules and severity mapping.

See also:
- [`docs/usage.md`](docs/usage.md)
- [`docs/config.md`](docs/config.md)
- [`docs/performance.md`](docs/performance.md)