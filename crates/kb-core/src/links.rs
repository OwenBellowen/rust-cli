use std::path::PathBuf;

/// Placeholder link resolution/validation API.
///
/// For now, keeps a simple structure that future implementations can expand.
#[derive(Debug, Clone, Default)]
pub struct Link {
    pub text: String,
    pub dest: String,
    pub source: PathBuf,
}

#[derive(Debug, Clone, Default)]
pub struct LinkReport {
    pub total: usize,
    pub broken: usize,
    pub items: Vec<Link>,
}

pub fn validate_links(_links: &[Link]) -> LinkReport {
    // Stub: pretend all links are fine.
    LinkReport {
        total: _links.len(),
        broken: 0,
        items: _links.to_vec(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_ok() {
        let rep = validate_links(&[]);
        assert_eq!(rep.total, 0);
        assert_eq!(rep.broken, 0);
    }
}