mod config;
mod export;
mod model;
mod storage;

use anyhow::Result;
use clap::{Parser, Subcommand};
use model::MintEvent;
use storage::{build_summary, record_entry, show_recent};

#[derive(Parser)]
#[command(author, version, about = "NebulaLedger CLI", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Commands,
}

#[derive(Subcommand)]
enum Commands {
    /// Record a mint event that caught my attention
    Record {
        #[arg(short, long)]
        network: String,
        #[arg(short, long)]
        project: String,
        #[arg(short, long, default_value = "")]
        note: String,
    },
    /// View the latest entries in the ledger
    View {
        #[arg(short, long, default_value = "10")]
        count: usize,
    },
    /// Generate a brief summary of what stood out
    Summary {
        #[arg(short, long)]
        period: Option<String>,
    },
    /// Export a Markdown preview of the latest highlights
    Export {
        #[arg(short, long)]
        dest: Option<String>,
    },
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    match cli.command {
        Commands::Record { network, project, note } => {
            let event = MintEvent::new(network, project, note);
            record_entry(event)?;
        }
        Commands::View { count } => {
            show_recent(count)?;
        }
        Commands::Summary { period } => {
            build_summary(period)?;
        }
        Commands::Export { dest } => {
            storage::export_highlights(dest)?;
        }
    }
    Ok(())
}
