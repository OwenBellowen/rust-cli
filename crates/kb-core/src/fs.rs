use std::path::{Path, PathBuf};

use ignore::{DirEntry, WalkBuilder, WalkState};
use tracing::{debug, trace};

use crate::{Result};

/// Basic file discovery respecting .gitignore and an optional extra ignore file (e.g., kb.ignore).
/// Returns a list of Markdown files (.md) under `root`.
pub fn discover_markdown(root: &Path, extra_ignore: Option<&Path>) -> Result<Vec<PathBuf>> {
    let mut builder = WalkBuilder::new(root);
    builder.hidden(false); // still respect ignore rules, but don't auto-hide dotfiles if allowed by ignore
    builder.git_ignore(true);
    builder.git_global(true);
    builder.git_exclude(true);

    if let Some(extra) = extra_ignore {
        if extra.exists() {
            debug!(?extra, "adding extra ignore file");
            builder.add_ignore(extra);
        } else {
            debug!(?extra, "extra ignore file does not exist (skipping)");
        }
    }

    // Collect markdown files
    let mut files = Vec::new();
    let mut walker = builder.build_parallel();
    walker.run(|| {
        let files = &mut files;
        Box::new(move |result| {
            match result {
                Ok(entry) => {
                    if should_visit(&entry) {
                        if is_markdown(&entry) {
                            trace!(path = ?entry.path(), "matched markdown");
                            files.push(entry.path().to_path_buf());
                        }
                        WalkState::Continue
                    } else {
                        WalkState::Skip
                    }
                }
                Err(err) => {
                    // For now, log and continue. Future: bubble up via channel.
                    debug!("walker error: {err}");
                    WalkState::Continue
                }
            }
        })
    });

    Ok(files)
}

fn should_visit(entry: &DirEntry) -> bool {
    // ignore crate already filters per ignore specs; we may add extra rules later.
    true
}

fn is_markdown(entry: &DirEntry) -> bool {
    entry
        .path()
        .extension()
        .map(|e| e.eq_ignore_ascii_case("md"))
        .unwrap_or(false)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::tempdir;

    #[test]
    fn discover_respects_extension() {
        let dir = tempdir().unwrap();
        let root = dir.path();
        fs::write(root.join("a.md"), "# A").unwrap();
        fs::write(root.join("a.txt"), "nope").unwrap();

        let found = discover_markdown(root, None).unwrap();
        assert!(found.iter().any(|p| p.ends_with("a.md")));
        assert!(!found.iter().any(|p| p.ends_with("a.txt")));
    }
}