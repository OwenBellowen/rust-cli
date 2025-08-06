use std::collections::BTreeMap;

/// Simple aggregation skeleton.
/// For now, counts documents and total links/tags provided by callers.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct Stats {
    pub documents: usize,
    pub links: usize,
    pub tags: usize,
    pub extra: BTreeMap<String, usize>,
}

impl Stats {
    pub fn bump_doc(&mut self) {
        self.documents += 1;
    }
    pub fn add_links(&mut self, n: usize) {
        self.links += n;
    }
    pub fn add_tags(&mut self, n: usize) {
        self.tags += n;
    }
    pub fn set(&mut self, key: impl Into<String>, val: usize) {
        self.extra.insert(key.into(), val);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn aggregates_counts() {
        let mut s = Stats::default();
        s.bump_doc();
        s.add_links(3);
        s.add_tags(2);
        s.set("warnings", 1);
        assert_eq!(s.documents, 1);
        assert_eq!(s.links, 3);
        assert_eq!(s.tags, 2);
        assert_eq!(s.extra.get("warnings").copied(), Some(1));
    }
}