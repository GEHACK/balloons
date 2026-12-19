//! Which team solved each problem first, and whether that is certain yet.

use anyhow::Context;
use bode_core::domjudge::{Judgement, Submission, Team};
use bode_core::settings::GroupFilters;
use std::collections::{HashMap, HashSet};

/// Where a problem's first solve stands.
#[derive(Debug, PartialEq)]
pub enum FirstSolve {
    /// Certain: this team's submission is the earliest counting correct one,
    /// with nothing counting pending before it.
    Team(String),
    /// A counting submission earlier than any counting correct one still
    /// waits for its verdict.
    Waiting,
}

/// Teams whose submissions don't count: in a hidden or a no-first-solve
/// group. Teams missing from `teams` count.
pub fn excluded_teams<'a>(teams: &'a [Team], filters: &GroupFilters) -> HashSet<&'a str> {
    teams
        .iter()
        .filter(|t| {
            t.group_ids
                .iter()
                .any(|g| filters.hidden.contains(g) || filters.no_first_solve.contains(g))
        })
        .map(|t| t.id.as_str())
        .collect()
}

/// Per problem id. Problems without a counting submission that is correct or
/// pending are missing: nothing to wait for, no first solve yet.
pub fn first_solves(
    submissions: &[Submission],
    judgements: &[Judgement],
    excluded: &HashSet<&str>,
) -> anyhow::Result<HashMap<String, FirstSolve>> {
    // DOMjudge lists judgements by id, so a later one for a submission wins.
    let verdicts: HashMap<&str, Option<&str>> = judgements
        .iter()
        .map(|j| (j.submission_id.as_str(), j.judgement_type_id.as_deref()))
        .collect();
    let mut counting = Vec::new();
    for s in submissions
        .iter()
        .filter(|s| !excluded.contains(s.team_id.as_str()))
    {
        let at: jiff::Timestamp = s
            .time
            .parse()
            .with_context(|| format!("reading the time of submission {}", s.id))?;
        counting.push((at, s));
    }
    // Stable, so equal times keep DOMjudge's order.
    counting.sort_by_key(|(at, _)| *at);

    let mut out = HashMap::new();
    for (_, s) in counting {
        // No judgement yet, or one still running: pending.
        let standing = match verdicts.get(s.id.as_str()).copied().flatten() {
            None => FirstSolve::Waiting,
            Some("AC") => FirstSolve::Team(s.team_id.clone()),
            Some(_) => continue,
        };
        out.entry(s.problem_id.clone()).or_insert(standing);
    }
    Ok(out)
}
