//! DOMjudge API v4 wire types, with only the fields Bode uses.

use serde::{Deserialize, Serialize};

/// An entry of `/balloons`.
#[derive(Debug, Deserialize)]
pub struct Balloon {
    #[serde(rename = "balloonid")]
    pub balloon_id: u32,
    /// Submit time as decimal unix seconds, kept as text.
    pub time: String,
    #[serde(rename = "contestproblem")]
    pub contest_problem: ContestProblem,
    /// `"<team id>: <team name>"`.
    pub team: String,
    /// External team id, the same as in `/teams`.
    #[serde(rename = "teamid")]
    pub team_id: String,
    /// The team's room or seat as set in DOMjudge, `null` when unset.
    pub location: Option<String>,
    pub done: bool,
}

#[derive(Debug, Deserialize)]
pub struct ContestProblem {
    pub id: String,
    pub label: String,
    /// `#rrggbb`.
    pub rgb: String,
}

#[derive(Debug, Deserialize)]
pub struct Team {
    pub id: String,
    pub group_ids: Vec<String>,
}

/// An entry of `/submissions`.
#[derive(Debug, Deserialize)]
pub struct Submission {
    pub id: String,
    /// External team id, the same as in `/teams` and `/balloons`.
    pub team_id: String,
    /// External problem id, the same as a balloon's `contestproblem.id`.
    pub problem_id: String,
    /// RFC 3339 with milliseconds, e.g. `2026-12-19T10:00:00.123+01:00`.
    pub time: String,
}

/// An entry of `/judgements`. DOMjudge lists only the valid ones.
#[derive(Debug, Deserialize)]
pub struct Judgement {
    pub submission_id: String,
    /// `None` while judging, `"AC"` when correct.
    pub judgement_type_id: Option<String>,
}

/// A team group (category), e.g. `participants` or `jury`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Group {
    pub id: String,
    pub name: String,
    /// Hidden from DOMjudge's public scoreboard: a hint that its balloons
    /// shouldn't go out either.
    #[serde(default)]
    pub hidden: bool,
}

#[derive(Debug, Deserialize)]
pub struct ContestState {
    pub frozen: Option<String>,
    pub thawed: Option<String>,
}

impl ContestState {
    /// Frozen and not yet thawed.
    pub fn is_frozen(&self) -> bool {
        self.frozen.is_some() && self.thawed.is_none()
    }
}
