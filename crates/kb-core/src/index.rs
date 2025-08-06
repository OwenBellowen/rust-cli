use std::collections::BTreeMap;

/// Index generation skeleton.
/// For now, a trivial map of "document id/path" -> "title or fallback".
#[derive(Debug, Default, Clone)]
pub struct DocIndex {
    pub entries: BTreeMap<String, String>,
}

impl DocIndex {
    pub fn add(&mut self, id: impl Into<String>, title: Option<String>) {
        let id = id.into();
        let display = title.unwrap_or_else(|| id.clone());
        self.entries.insert(id, display);
    }

    pub fn to_human(&self) -> String {
        let mut out = String::new();
        for (id, title) in &self.entries {
            out.push_str(&format!("- {} :: {}\n", id, title));
        }
        out
    }

    pub fn to_json(&self) -> serde_json::Value {
        serde_json::json!({ "entries": self.entries })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_index() {
        let mut idx = DocIndex::default();
        idx.add("a.md", Some("A".into()));
        idx.add("b.md", None);
        assert!(idx.to_human().contains("a.md"));
        let j = idx.to_json();
        assert!(j.get("entries").is_some());
    }
}