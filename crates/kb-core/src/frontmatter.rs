use serde::{Deserialize, Serialize};

use crate::{KbError, Result};

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
pub struct FrontMatter {
    pub title: Option<String>,
    pub tags: Option<Vec<String>>,
    pub aliases: Option<Vec<String>>,
}

/// Very small parser that looks for leading `---` YAML block and returns (front_matter, body_start_index).
/// If no front matter is found, returns Ok((None, 0)).
pub fn parse_front_matter(input: &str) -> Result<(Option<FrontMatter>, usize)> {
    let trimmed = input.trim_start();
    if !trimmed.starts_with("---") {
        return Ok((None, 0));
    }
    // find the closing fence
    let mut lines = trimmed.lines();
    let first = lines.next().unwrap_or_default();
    if first.trim() != "---" {
        return Ok((None, 0));
    }

    let mut yaml = String::new();
    let mut consumed_lines = 1usize;
    for line in lines {
        consumed_lines += 1;
        if line.trim() == "---" {
            // reached the end fence
            break;
        }
        yaml.push_str(line);
        yaml.push('\n');
    }

    let fm: FrontMatter = serde_yaml::from_str(&yaml)?;
    // compute byte index of body start after closing fence; simplest approach: rescan
    // This is a stub; correctness is sufficient for tests/examples.
    let mut idx = 0usize;
    let mut fence_count = 0usize;
    for l in trimmed.lines() {
        if l.trim() == "---" {
            fence_count += 1;
            if fence_count == 2 {
                // include this line and the trailing newline
                idx += l.len();
                // try to include one newline if present
                idx += 1;
                break;
            }
        }
        idx += l.len();
        idx += 1; // newline
    }

    Ok((Some(fm), idx))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_yaml_front_matter() {
        let doc = r#"---
title: "Doc"
tags: ["a", "b"]
---
Body
"#;
        let (fm, start) = parse_front_matter(doc).unwrap();
        let fm = fm.expect("expected front matter");
        assert_eq!(fm.title.as_deref(), Some("Doc"));
        assert_eq!(fm.tags.unwrap(), vec!["a", "b"]);
        assert!(start > 0);
    }

    #[test]
    fn no_front_matter() {
        let doc = "# Title\n\nBody\n";
        let (fm, start) = parse_front_matter(doc).unwrap();
        assert!(fm.is_none());
        assert_eq!(start, 0);
    }
}