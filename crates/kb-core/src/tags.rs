use std::collections::{BTreeMap, BTreeSet};

/// Tag extraction skeleton combining front matter tags and inline hash tags.
#[derive(Debug, Default, Clone)]
pub struct TagSummary {
    pub counts: BTreeMap<String, usize>,
    pub documents: BTreeMap<String, BTreeSet<String>>, // tag -> set of document ids/paths
}

impl TagSummary {
    pub fn add_doc_tags<I: IntoIterator<Item = String>>(&mut self, doc_id: &str, tags: I) {
        let mut seen: BTreeSet<String> = BTreeSet::new();
        for t in tags {
            if t.is_empty() {
                continue;
            }
            if seen.insert(t.clone()) {
                *self.counts.entry(t.clone()).or_insert(0) += 1;
                self.documents.entry(t).or_default().insert(doc_id.to_string());
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn summary_counts_unique_per_doc() {
        let mut s = TagSummary::default();
        s.add_doc_tags("a.md", vec!["rust".into(), "rust".into(), "cli".into()]);
        s.add_doc_tags("b.md", vec!["rust".into()]);
        assert_eq!(s.counts.get("rust").copied().unwrap_or(0), 2);
        assert_eq!(s.counts.get("cli").copied().unwrap_or(0), 1);
        assert!(s.documents.get("rust").unwrap().contains("a.md"));
        assert!(s.documents.get("rust").unwrap().contains("b.md"));
    }
}