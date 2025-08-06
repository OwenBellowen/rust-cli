# Concepts Overview

This document outlines the core concepts recognized by the `kb` CLI.

## Vault

A directory tree containing Markdown documents, optionally with:
- `kb.toml` configuration
- `kb.ignore` ignore rules
- `docs/` and `notes/` subtrees

## Document

A Markdown file. It may have:
- Optional YAML front matter delimited by `---`
- Body content parsed with `pulldown-cmark`
- Inline tags like `#productivity` and `#rust`

## Link

A reference from one document to another, or to a section. Broken links are detected by the `links` command (planned).

## Tag

Tokens beginning with `#` in body or defined in front matter `tags:`. Tag normalization/namespace policy is TBD.

Proceed to:
- [`../../README.md`](../../README.md)
- [`../tags/README.md`](../tags/README.md)