use thiserror::Error;

#[derive(Debug, Error)]
pub enum KbError {
    #[error("config parse error: {0}")]
    ConfigParse(String),

    #[error("io error: {0}")]
    Io(#[from] std::io::Error),

    #[error("yaml error: {0}")]
    Yaml(#[from] serde_yaml::Error),

    #[error("toml error: {0}")]
    Toml(#[from] toml::de::Error),

    #[error("invalid data: {0}")]
    Invalid(String),
}

impl KbError {
    pub fn config_parse<E: std::fmt::Display>(e: E) -> Self {
        KbError::ConfigParse(e.to_string())
    }
}