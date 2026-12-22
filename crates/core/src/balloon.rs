//! Balloons as Bode shows them, and how they're made from DOMjudge's.

use crate::domjudge;
use crate::settings::GroupFilters;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::hash::Hash;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Balloon {
    pub id: u32,
    /// DOMjudge's external problem id.
    pub problem_id: String,
    pub problem_label: String,
    pub problem_rgb: String,
    pub team_id: String,
    /// Without DOMjudge's `"<team id>: "` prefix.
    pub team_name: String,
    pub location: Option<String>,
    pub done: bool,
    /// The earliest correct submission of this problem that counts. Set by the
    /// server once that is certain.
    pub first_solve: bool,
    pub ticket: Ticket,
    /// When the solving submission was submitted, in unix seconds. `None` if
    /// DOMjudge's time couldn't be read.
    pub submitted_at: Option<f64>,
}

impl Balloon {
    /// Whether it was submitted at most `window` seconds before `now` (unix
    /// seconds). An unknown time counts as recent.
    pub fn submitted_within(&self, now: f64, window: f64) -> bool {
        self.submitted_at.is_none_or(|at| now - at <= window)
    }

    /// Black or white, whichever reads better on the `#rrggbb` problem colour.
    /// A channel that can't be read counts as 0.
    pub fn text_color(&self) -> &'static str {
        let rgb = &self.problem_rgb;
        let channel = |i: usize| {
            rgb.get(i..i + 2)
                .and_then(|hex| u8::from_str_radix(hex, 16).ok())
                .map_or(0.0, f32::from)
        };
        let luminance = 0.299 * channel(1) + 0.587 * channel(3) + 0.114 * channel(5);
        if luminance > 150.0 { "black" } else { "white" }
    }
}

/// Where the balloon's printed ticket stands.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub enum Ticket {
    #[default]
    NotPrinted,
    /// Queued or being sent to the printer.
    Printing,
    /// At this local time, e.g. `"14:02"`.
    Printed(String),
    /// The last attempt failed, with the error.
    Failed(String),
}

/// Drops balloons of hidden groups. A team missing from `teams` stays
/// visible, so an incomplete team list never hides a balloon.
pub fn from_domjudge(
    balloons: Vec<domjudge::Balloon>,
    teams: &[domjudge::Team],
    filters: &GroupFilters,
) -> Vec<Balloon> {
    let team_groups = team_groups(teams);
    balloons
        .into_iter()
        .filter(|balloon| !is_hidden(balloon, &team_groups, filters))
        .map(to_balloon)
        .collect()
}

fn team_groups(teams: &[domjudge::Team]) -> HashMap<&str, &[String]> {
    teams
        .iter()
        .map(|team| (team.id.as_str(), team.group_ids.as_slice()))
        .collect()
}

fn is_hidden(
    balloon: &domjudge::Balloon,
    team_groups: &HashMap<&str, &[String]>,
    filters: &GroupFilters,
) -> bool {
    let groups = team_groups
        .get(balloon.team_id.as_str())
        .copied()
        .unwrap_or(&[]);
    any_in(groups, &filters.hidden)
}

fn to_balloon(balloon: domjudge::Balloon) -> Balloon {
    Balloon {
        id: balloon.balloon_id,
        problem_id: balloon.contest_problem.id,
        problem_label: balloon.contest_problem.label,
        problem_rgb: balloon.contest_problem.rgb,
        team_id: balloon.team_id,
        team_name: strip_label(&balloon.team).to_string(),
        location: balloon.location,
        done: balloon.done,
        first_solve: false,
        ticket: Ticket::NotPrinted,
        submitted_at: balloon.time.parse().ok(),
    }
}

fn strip_label(team: &str) -> &str {
    match team.split_once(":") {
        Some((_, name)) => name.trim(),
        None => team,
    }
}

fn any_in<T: Hash + Eq>(items: &[T], set: &HashSet<T>) -> bool {
    items.iter().any(|item| set.contains(item))
}
