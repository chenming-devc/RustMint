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
