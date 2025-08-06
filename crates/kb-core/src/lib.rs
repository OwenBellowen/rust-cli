//! kb-core: core library for the kb CLI.
//!
//! Provides discovery, parsing, linking, tagging, indexing, stats, and reporting
//! across a "vault" of Markdown files. Current implementation is a scaffold with
//! minimal functionality to compile and run. TODOs mark future work.

pub mod config;
pub mod errors;
pub mod fs;
pub mod frontmatter;
pub mod markdown;
pub mod links;
pub mod tags;
pub mod index;
pub mod stats;
pub mod report;

pub use errors::KbError;

// Common result type used across the library.
pub type Result<T> = std::result::Result<T, KbError>;

// Simple init for tracing subscriber used by consumers/tests.
pub fn init_tracing(filter: Option<&str>) {
    use tracing_subscriber::prelude::*;
    let env_filter = match filter {
        Some(f) => tracing_subscriber::EnvFilter::new(f),
        None => tracing_subscriber::EnvFilter::from_default_env(),
    };

    let fmt_layer = tracing_subscriber::fmt::layer().with_target(false);
    tracing_subscriber::registry().with(env_filter).with(fmt_layer).init();
}

// Minimal no-op entry points for binary wiring (subject to change).
pub fn cmd_lint() -> Result<()> {
    tracing::info!("lint: stub OK");
    Ok(())
}

pub fn cmd_links(format: &str) -> Result<String> {
    tracing::info!(%format, "links: stub");
    Ok(format.to_string())
}

pub fn cmd_tags(format: &str) -> Result<String> {
    tracing::info!(%format, "tags: stub");
    Ok(format.to_string())
}

pub fn cmd_index(format: &str) -> Result<String> {
    tracing::info!(%format, "index: stub");
    Ok(format.to_string())
}

pub fn cmd_stats(format: &str) -> Result<String> {
    tracing::info!(%format, "stats: stub");
    Ok(format.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn config_merge_stub() {
        // Placeholder: pretend merge precedence applied; just ensure functions are callable.
        init_tracing(Some("info"));
        assert!(cmd_lint().is_ok());
        assert_eq!(cmd_links("human").unwrap(), "human");
        assert_eq!(cmd_tags("json").unwrap(), "json");
    }
}