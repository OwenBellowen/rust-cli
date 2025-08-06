use serde::{Deserialize, Serialize};

use crate::{KbError, Result};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(default)]
pub struct Config {
    /// Vault display name
    pub name: String,
    /// Output format: "human" | "json"
    pub format: String,
    /// Optional ignore file relative to vault root
    pub ignore_file: Option<String>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            name: "Vault".to_string(),
            format: "human".to_string(),
            ignore_file: Some("kb.ignore".to_string()),
        }
    }
}

impl Config {
    /// Merge precedence stub:
    /// Later config overrides earlier values if set (CLI > env > file > defaults).
    pub fn merge(a: Config, b: Config) -> Config {
        Config {
            name: if b.name != Config::default().name { b.name } else { a.name },
            format: if b.format != Config::default().format { b.format } else { a.format },
            ignore_file: b.ignore_file.or(a.ignore_file),
        }
    }

    /// Parse from TOML bytes.
    pub fn from_toml_bytes(bytes: &[u8]) -> Result<Config> {
        let cfg: Config = toml::from_slice(bytes).map_err(KbError::config_parse)?;
        Ok(cfg)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn merge_stub_overrides_non_default_values() {
        let a = Config::default();
        let mut b = Config::default();
        b.format = "json".into();
        let merged = Config::merge(a.clone(), b.clone());
        assert_eq!(merged.format, "json");
        // unchanged fields fallback
        assert_eq!(merged.name, a.name);
        assert_eq!(merged.ignore_file, a.ignore_file);
    }
}