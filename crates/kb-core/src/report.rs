use serde::Serialize;

/// Human | JSON formatting skeleton for various summaries.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Format {
    Human,
    Json,
}

impl Format {
    pub fn from_str(s: &str) -> Self {
        match s.to_ascii_lowercase().as_str() {
            "json" => Format::Json,
            _ => Format::Human,
        }
    }
}

pub fn render<T>(format: Format, value: &T) -> String
where
    T: Serialize + std::fmt::Debug,
{
    match format {
        Format::Human => format!("{:#?}", value),
        Format::Json => serde_json::to_string_pretty(value).unwrap_or_else(|_| "{}".into()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    #[test]
    fn renders_human_and_json() {
        let mut m = BTreeMap::new();
        m.insert("a", 1);
        let human = render(Format::Human, &m);
        let json = render(Format::Json, &m);
        assert!(human.contains("a"));
        assert!(json.contains("\"a\""));
    }
}