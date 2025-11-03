mod config;
mod types;
mod parser;
mod metrics;
mod exporter;
mod commands;

use clap::{Parser, Subcommand};

/// Root CLI entrypoint for CodeGlyph
#[derive(Parser)]
#[command(name = "CodeGlyph", version = "0.1.0", author = "rhmvl")]
#[command(about = "CodeGlyph – a Rust-based code analysis and visualization tool")]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Analyze a file or project and output metrics/graph JSON
    Analyze(commands::analyze::AnalyzeCmd),
    // Future commands (placeholders)
    // Watch(commands::watch::WatchCmd),
    // Serve(commands::serve::ServeCmd),
    // Export(commands::export::ExportCmd),
}

fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();

    match cli.command {
        Commands::Analyze(cmd) => cmd.run()?,
        // Commands::Watch(cmd) => cmd.run()?,
        // Commands::Serve(cmd) => cmd.run()?,
        // Commands::Export(cmd) => cmd.run()?,
    }

    Ok(())
}
