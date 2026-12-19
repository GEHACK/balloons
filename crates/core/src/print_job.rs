//! Team print jobs: registered through Bode's webhook, delivered by hand like
//! balloons. They exist only in Bode, DOMjudge doesn't know them.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PrintJob {
    pub id: u32,
    /// As the webhook's caller sent it; `None` if it didn't know.
    pub team_name: Option<String>,
    /// The machine that printed.
    pub ip: Option<String>,
    /// When the webhook was called, as "HH:MM" local time.
    pub received_at: String,
    pub done: bool,
}

/// What a cover sheet's barcode holds and the scan box reads: `P<id>`.
pub fn code(id: u32) -> String {
    format!("P{id}")
}

impl PrintJob {
    pub fn code(&self) -> String {
        code(self.id)
    }

    /// Who to bring it to: the team, else the machine.
    pub fn recipient(&self) -> String {
        match (&self.team_name, &self.ip) {
            (Some(team), _) => team.clone(),
            (None, Some(ip)) => format!("machine {ip}"),
            (None, None) => "unknown team".to_string(),
        }
    }
}
