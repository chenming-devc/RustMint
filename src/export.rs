use crate::model::MintEvent;
use std::fmt::Write;

pub fn render_markdown(events: &[MintEvent]) -> String {
    let mut output = String::with_capacity(512);
    writeln!(output, "# NebulaLedger weekly preview\n").ok();
    writeln!(output, "Generated on {}\n", chrono::Utc::now().format("%Y-%m-%d"))
        .ok();
    let highlight_count = events.len().min(5);
    for event in events.iter().rev().take(highlight_count) {
        writeln!(output, "## {} on {}", event.project, event.network).ok();
        writeln!(output, "- Timestamp: {}", event.timestamp).ok();
        writeln!(output, "- Note: {}\n", if event.note.is_empty() { "(no note)" } else { &event.note })
            .ok();
    }
    output
}

pub fn persist_preview(path: &str, payload: &str) -> std::io::Result<()> {
    std::fs::write(path, payload)
}
