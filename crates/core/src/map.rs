//! The map on a ticket: an image from a URL with placeholders, so any service
//! that serves a team's map (loom, a folder of PNGs) works.

use serde::{Deserialize, Serialize};

/// The placeholders a map URL may hold.
pub const PLACEHOLDERS: [&str; 2] = ["{team_id}", "{location}"];

/// Whether tickets get a map, and the URL they get it from.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct MapSettings {
    pub enabled: bool,
    pub url: MapUrl,
}

/// A URL with placeholders, e.g.
/// `https://loom.gehack.nl/api/map-image?team_id={team_id}`. Empty: no maps.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct MapUrl(pub String);

impl MapUrl {
    /// The trimmed URL, or the first problem a person has to fix, worded for
    /// the settings page.
    pub fn parse(self) -> Result<Self, String> {
        let url = MapUrl(self.0.trim().to_string());
        url.validate()?;
        Ok(url)
    }

    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    fn validate(&self) -> Result<(), String> {
        if self.is_empty() {
            return Ok(());
        }
        if !self.0.starts_with("http://") && !self.0.starts_with("https://") {
            return Err("The map URL must start with http:// or https://.".to_string());
        }
        let mut rest = self.0.as_str();
        while let Some(start) = rest.find('{') {
            let placeholder = match rest[start..].find('}') {
                Some(end) => &rest[start..=start + end],
                None => &rest[start..],
            };
            if !PLACEHOLDERS.contains(&placeholder) {
                return Err(format!(
                    "The map URL has {placeholder}; it can only hold {}.",
                    PLACEHOLDERS.join(" and ")
                ));
            }
            rest = &rest[start + placeholder.len()..];
        }
        Ok(())
    }

    /// The URL for one team, the values percent-encoded. `None` when there
    /// are no maps.
    pub fn for_team(&self, team_id: &str, location: Option<&str>) -> Option<String> {
        if self.is_empty() {
            return None;
        }
        Some(
            self.0
                .replace("{team_id}", &encode(team_id))
                .replace("{location}", &encode(location.unwrap_or_default())),
        )
    }
}

/// Percent-encodes all but the unreserved characters of RFC 3986.
fn encode(value: &str) -> String {
    value
        .bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' => {
                (b as char).to_string()
            }
            _ => format!("%{b:02X}"),
        })
        .collect()
}
