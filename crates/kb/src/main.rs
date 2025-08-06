use anyhow::Result;
use clap::{ArgAction, Parser, Subcommand, ValueEnum};
use tracing_subscriber::EnvFilter;

#[derive(Debug, Clone, ValueEnum)]
enum Output {
    Human,
    Json,
}

impl Output {
    fn as_str(&self) -> &'static str {
        match self {
            Output::Human => "human",
            Output::Json => "json",
        }
    }
}

#[derive(Debug, Parser)]
#[command(name = "kb", version, about = "Knowledge Base CLI", long_about = None)]
struct Cli {
    /// Path to the vault root
    #[arg(global = true, long, value_name = "PATH")]
    vault: Option<String>,

    /// Output format
    #[arg(global = true, long, value_enum, default_value_t = Output::Human)]
    format: Output,

    /// Increase verbosity (-v, -vv, -vvv)
    #[arg(global = true, short, long, action = ArgAction::Count)]
    verbose: u8,

    /// Reduce output
    #[arg(global = true, short, long)]
    quiet: bool,

    #[command(subcommand)]
    command: Option<Command>,
}

#[derive(Debug, Subcommand)]
enum Command {
    /// Validate vault structure and content
    Lint,
    /// Analyze and report links
    Links,
    /// Extract and summarize tags
    Tags,
    /// Build a simple content index
    Index,
    /// Aggregate basic repository statistics
    Stats,
}

fn init_tracing(verbosity: u8, quiet: bool) {
    // Base level: info. More -v increases verbosity.
    let base = if quiet {
        "warn".to_string()
    } else {
        match verbosity {
            0 => "info".to_string(),
            1 => "info,kb=debug,kb_core=debug".to_string(),
            2 => "debug,kb=trace,kb_core=trace".to_string(),
            _ => "trace".to_string(),
        }
    };

    let filter = std::env::var("KB_LOG").unwrap_or(base);
    let env_filter = EnvFilter::new(filter);
    let fmt_layer = tracing_subscriber::fmt::layer().with_target(false);
    tracing_subscriber::registry().with(env_filter).with(fmt_layer).init();
}

fn main() -> Result<()> {
    let cli = Cli::parse();

    // Initialize tracing
    init_tracing(cli.verbose, cli.quiet);

    // Also initialize library side (no-op-safe double init is fine across tests vs bin)
    kb_core::init_tracing(None);

    let format = cli.format.as_str();

    match cli.command.unwrap_or(Command::Lint) {
        Command::Lint => {
            kb_core::cmd_lint()?;
            println!("lint: OK (stub)");
        }
        Command::Links => {
            let out = kb_core::cmd_links(format)?;
            println!("{out}");
        }
        Command::Tags => {
            let out = kb_core::cmd_tags(format)?;
            println!("{out}");
        }
        Command::Index => {
            let out = kb_core::cmd_index(format)?;
            println!("{out}");
        }
        Command::Stats => {
            let out = kb_core::cmd_stats(format)?;
            println!("{out}");
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use assert_cmd::prelude::*;
    use std::process::Command;

    #[test]
    fn prints_help() {
        let mut cmd = Command::cargo_bin("kb").unwrap();
        cmd.arg("--help");
        cmd.assert().success();
    }
}