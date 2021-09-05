use anyhow::{Context, Result};
use crate::{config::SUPPORTED_NETWORKS, export, model::MintEvent};
use serde_json::to_writer_pretty;
use std::collections::BTreeMap;
use std::fs::File;
use std::io::{BufReader, BufWriter};
use std::path::Path;

const LEDGER_FILE: &str = "events.json";

pub fn record_entry(event: MintEvent) -> Result<()> {
    let mut events = read_events().unwrap_or_else(|_| Vec::new());
    events.push(event);
    persist_events(&events)?;
    println!("Ledger update saved with {} entries", events.len());
    Ok(())
}

pub fn show_recent(count: usize) -> Result<()> {
    let events = read_events()?;
    println!("Latest {} entries in NebulaLedger:", count);
    for entry in events.iter().rev().take(count) {
        println!("{}", entry.summary_line());
    }
    Ok(())
}

pub fn build_summary(period: Option<String>) -> Result<()> {
    let events = read_events()?;
    let mut per_network = BTreeMap::new();
    for entry in &events {
        *per_network.entry(entry.network.clone()).or_insert(0usize) += 1;
    }
    let period_label = period.unwrap_or_else(|| "recent".to_string());
    println!("NebulaLedger summary for {}:", period_label);
    for &network in SUPPORTED_NETWORKS {
        let count = per_network.get(network).copied().unwrap_or(0);
        println!("  - {}: {} mint notes", network, count);
    }
    for (network, count) in per_network {
        if SUPPORTED_NETWORKS.contains(&network.as_str()) {
            continue;
        }
        println!("  - {}: {} mint notes (custom network)", network, count);
    }
    Ok(())
}

pub fn read_events() -> Result<Vec<MintEvent>> {
    let path = Path::new(LEDGER_FILE);
    if !path.exists() {
        return Ok(Vec::new());
    }
    let file = File::open(path).context("opening ledger file")?;
    let reader = BufReader::new(file);
    let events = serde_json::from_reader(reader).context("parsing ledger entries")?;
    Ok(events)
}

fn persist_events(events: &[MintEvent]) -> Result<()> {
    let file = File::create(LEDGER_FILE).context("creating ledger file")?;
    let writer = BufWriter::new(file);
    to_writer_pretty(writer, events).context("serializing ledger events")?;
    Ok(())
}

pub fn export_highlights(destination: Option<String>) -> Result<()> {
    let events = read_events()?;
    let markdown = export::render_markdown(&events);
    let target = destination.unwrap_or_else(|| "preview.md".to_string());
    export::persist_preview(&target, &markdown).context("writing preview file")?;
    println!(\"Preview saved to {}\", target);
    Ok(())
}
