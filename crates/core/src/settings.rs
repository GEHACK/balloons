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
    /// Trims whitespace, and the trailing `/` of the URL; else the first
    /// problem a person has to fix, worded for the settings page.
    pub fn parse(self) -> Result<Self, String> {
        let connection = DomjudgeConnection {
            base_url: self.base_url.trim().trim_end_matches('/').to_string(),
            user: self.user.trim().to_string(),
            contest_id: self.contest_id.trim().to_string(),
        };
        connection.validate()?;
        Ok(connection)
    }

    fn validate(&self) -> Result<(), String> {
        let fields = [
            ("URL", &self.base_url),
            ("username", &self.user),
            ("contest id", &self.contest_id),
        ];
        if let Some((name, _)) = fields.iter().find(|(_, value)| value.is_empty()) {
            return Err(format!("The {name} is empty."));
        }
        if !self.base_url.starts_with("http://") && !self.base_url.starts_with("https://") {
            return Err("The URL must start with http:// or https://.".to_string());
        }
        Ok(())
    }
}

/// DOMjudge groups that get special treatment, by group id. A group can be in
/// both sets.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct GroupFilters {
    /// Balloons of these groups aren't shown at all, nor printed.
    pub hidden: HashSet<String>,
    /// Solves of these groups never count as first solve. Hidden groups are
    /// excluded from first solve too.
    pub no_first_solve: HashSet<String>,
}

impl GroupFilters {
    /// Trims the ids and drops empty ones.
    pub fn normalized(self) -> GroupFilters {
        let clean = |ids: HashSet<String>| {
            ids.into_iter()
                .map(|id| id.trim().to_string())
                .filter(|id| !id.is_empty())
                .collect()
        };
        GroupFilters {
            hidden: clean(self.hidden),
            no_first_solve: clean(self.no_first_solve),
        }
    }
}

/// The Typst template tickets print with, and the built-in one (for Restore
/// default).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TicketTemplate {
    pub current: String,
    pub default: String,
}

/// The ESC/POS printer every ticket goes to.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PrinterSettings {
    /// `host` or `host:port`; empty until configured.
    pub address: String,
    /// Width of the print head in dots: 576 for 80 mm paper, 384 for 58 mm.
    pub width_dots: u16,
    /// Print a ticket for every new balloon.
    pub auto_print: bool,
}

/// The raw-printing port nearly every network printer listens on.
pub const DEFAULT_PRINTER_PORT: u16 = 9100;

impl Default for PrinterSettings {
    fn default() -> Self {
        PrinterSettings {
            address: String::new(),
            width_dots: 576,
            auto_print: false,
        }
    }
}

impl PrinterSettings {
    /// Trims the address; else the first problem a person has to fix, worded
    /// for the settings page.
    pub fn parse(self) -> Result<Self, String> {
        let settings = PrinterSettings {
            address: self.address.trim().to_string(),
            ..self
        };
        settings.validate()?;
        Ok(settings)
    }

    fn validate(&self) -> Result<(), String> {
        if self.auto_print && self.address.is_empty() {
            return Err("Set the printer address before turning on automatic printing.".into());
        }
        if !self.address.is_empty() {
            self.host_port()?;
        }
        if !(8..=1024).contains(&self.width_dots) || !self.width_dots.is_multiple_of(8) {
            return Err("The paper width must be a multiple of 8 dots, at most 1024.".into());
        }
        Ok(())
    }

    /// The address split up, with the default port if it has none.
    pub fn host_port(&self) -> Result<(String, u16), String> {
        if self.address.is_empty() {
            return Err("No printer address set.".into());
        }
        match self.address.rsplit_once(':') {
            None => Ok((self.address.clone(), DEFAULT_PRINTER_PORT)),
            Some((host, port)) => match port.parse() {
                Ok(port) if !host.is_empty() => Ok((host.to_string(), port)),
                _ => Err(format!(
                    "The printer address \"{}\" must be host or host:port.",
                    self.address
                )),
            },
        }
    }
}
