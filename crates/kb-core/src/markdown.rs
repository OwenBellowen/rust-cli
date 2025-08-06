use pulldown_cmark::{CowStr, Event, LinkType, Options, Parser, Tag};

/// Parse Markdown and collect outbound links (URLs or references).
/// Stub: returns a vector of (text, destination).
pub fn collect_links(input: &str) -> Vec<(String, String)> {
    let mut opts = Options::empty();
    opts.insert(Options::ENABLE_TABLES);
    opts.insert(Options::ENABLE_FOOTNOTES);
    let parser = Parser::new_ext(input, opts);

    let mut links = Vec::new();
    let mut current_text: Option<String> = None;

    for ev in parser {
        match ev {
            Event::Start(Tag::Link { link_type: _, dest_url, .. }) => {
                // mark start; text comes in subsequent Text events
                current_text = Some(String::new());
                // temporarily store dest in text marker using a separator; refined below
                links.push((
                    String::new(),
                    match dest_url {
                        CowStr::Borrowed(s) => s.to_string(),
                        CowStr::Boxed(b) => b.into_string(),
                        CowStr::Inlined(i) => i.to_string(),
                    },
                ));
            }
            Event::Text(t) => {
                if let Some(txt) = current_text.as_mut() {
                    txt.push_str(&t);
                }
            }
            Event::End(Tag::Link { link_type: _, dest_url: _, .. }) => {
                // patch the last link text
                if let Some(txt) = current_text.take() {
                    if let Some(last) = links.last_mut() {
                        last.0 = txt;
                    }
                }
            }
            Event::Start(Tag::Image { .. }) | Event::End(Tag::Image { .. }) => {
                // ignore images for now
            }
            Event::Code(_) | Event::Html(_) | Event::Rule | Event::SoftBreak | Event::HardBreak => {}
            Event::FootnoteReference(_) => {}
            Event::TaskListMarker(_) => {}
            Event::Start(_) | Event::End(_) => {}
        }
    }

    links
}

/// Extract inline "#tags" using a very simple heuristic from raw text (already stripped of front matter).
pub fn collect_inline_hash_tags(input: &str) -> Vec<String> {
    // Simple regex-free scan to keep deps light here. Tags are words starting with '#'
    // and containing alnum or '-' characters.
    let mut tags = Vec::new();
    for token in input.split_whitespace() {
        if let Some(stripped) = token.strip_prefix('#') {
            let cleaned: String = stripped
                .chars()
                .take_while(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_')
                .collect();
            if !cleaned.is_empty() {
                tags.push(cleaned);
            }
        }
    }
    tags
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_links() {
        let md = "[Rust](https://www.rust-lang.org) and [Local](docs/readme.md)";
        let links = collect_links(md);
        assert_eq!(links.len(), 2);
        assert_eq!(links[0].0, "Rust");
        assert!(links[1].1.contains("docs/readme.md"));
    }

    #[test]
    fn finds_hash_tags() {
        let md = "Some #rust notes with #cli-tools and a #mixed_tag.";
        let tags = collect_inline_hash_tags(md);
        assert!(tags.contains(&"rust".to_string()));
        assert!(tags.contains(&"cli-tools".to_string()));
        assert!(tags.contains(&"mixed_tag".to_string()));
    }
}