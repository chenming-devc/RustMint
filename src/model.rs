use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Serialize, Deserialize)]
pub struct MintEvent {
    pub timestamp: DateTime<Utc>,
    pub network: String,
    pub project: String,
    pub note: String,
}

impl MintEvent {
    pub fn new(network: String, project: String, note: String) -> Self {
        Self {
            timestamp: Utc::now(),
            network,
            project,
            note,
        }
    }

    pub fn summary_line(&self) -> String {
        let note_snippet = if self.note.is_empty() {
            "no note".to_string()
        } else {
            self.note.clone()
        };
        format!("[{}] {} on {} — {}", self.timestamp, self.project, self.network, note_snippet)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chrono::{TimeZone, Utc};

    #[test]
    fn summary_line_contains_network_and_project() {
        let event = MintEvent {
            timestamp: Utc.ymd(2021, 7, 1).and_hms(12, 34, 56),
            network: "Ethereum".to_string(),
            project: "SoloMint".to_string(),
            note: "gas was calm".to_string(),
        };
        let line = event.summary_line();
        assert!(line.contains("Ethereum"));
        assert!(line.contains("SoloMint"));
        assert!(line.contains("gas was calm"));
    }
}
