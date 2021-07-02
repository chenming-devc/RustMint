use anyhow::Result;
use chrono::Local;
use clap::{Parser, Subcommand};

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
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    match cli.command {
        Commands::Record { network, project, note } => {
            record_entry(network, project, note)?;
        }
        Commands::View { count } => {
            show_recent(count)?;
        }
        Commands::Summary { period } => {
            build_summary(period)?;
        }
    }
    Ok(())
}

fn record_entry(network: String, project: String, note: String) -> Result<()> {
    let timestamp = Local::now();
    println!("Recording mint for {project} on {network} at {timestamp}");
    // persistence will be added later
    Ok(())
}

fn show_recent(count: usize) -> Result<()> {
    println!("Showing {count} recent ledger entries");
    Ok(())
}

fn build_summary(period: Option<String>) -> Result<()> {
    println!("Building a short summary for {:?}", period);
    Ok(())
}
