//! Settings an admin edits in the web UI.

use serde::{Deserialize, Serialize};
use std::collections::HashSet;

/// The DOMjudge connection as the settings page shows it: everything except
/// the password, which never leaves the server.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct DomjudgeConnection {
    /// Where DOMjudge runs, e.g. `https://judge.example.com`, without `/api`.
    pub base_url: String,
    pub user: String,
    pub contest_id: String,
}

impl DomjudgeConnection {
    /// Trims whitespace, and the trailing `/` of the URL.
    pub fn normalized(self) -> Self {
        DomjudgeConnection {
            base_url: self.base_url.trim().trim_end_matches('/').to_string(),
            user: self.user.trim().to_string(),
            contest_id: self.contest_id.trim().to_string(),
        }
    }

    /// The first problem a person has to fix, worded for the settings page.
    pub fn validate(&self) -> Result<(), String> {
        let fields = [
            ("URL", &self.base_url),
            ("username", &self.user),
            ("contest id", &self.contest_id),
        ];
        if let Some((name, _)) = fields.iter().find(|(_, value)| value.trim().is_empty()) {
            return Err(format!("The {name} is empty."));
        }
        if !self.base_url.starts_with("http://") && !self.base_url.starts_with("https://") {
            return Err("The URL must start with http:// or https://.".to_string());
        }
        Ok(())
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Settings {
    /// IANA name such as `"Europe/Amsterdam"`. `None` means server time.
    pub timezone: Option<String>,
    pub loom_url: String,
}

/// DOMjudge groups that get special treatment. A group can be in both sets.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct GroupFilters {
    /// Balloons of these groups aren't shown at all.
    pub hidden: HashSet<String>,
    /// Solves of these groups never count as first solve.
    pub no_first_solve: HashSet<String>,
}
