//! The state Bode shows, as one value.

use crate::balloon::{Balloon, Ticket};
use crate::print_job::PrintJob;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// Everything Bode knows at one moment, published after each refresh.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub struct Snapshot {
    pub balloons: Vec<Balloon>,
    /// Labels of the problems whose balloons are held back until their first
    /// solve is certain: they are in DOMjudge's list but not in `balloons`.
    pub held_problems: Vec<String>,
    /// `None` while print jobs are turned off.
    pub print_jobs: Option<Vec<PrintJob>>,
    pub frozen: bool,
    pub status: DomjudgeStatus,
}

/// How the last attempt to reach DOMjudge went.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
pub enum DomjudgeStatus {
    /// No DOMjudge connection stored yet.
    #[default]
    Unconfigured,
    Ok,
    /// The error and its causes, readable for the admin.
    Error(String),
}

impl Snapshot {
    /// Takes in a freshly fetched snapshot and reports whether anything
    /// changed. On an error the balloons and `frozen` are kept, so a DOMjudge
    /// hiccup doesn't empty the screen. Print jobs don't come from DOMjudge, so
    /// they are always taken.
    pub fn merge(&mut self, new: Snapshot) -> bool {
        let wanted = match new.status {
            DomjudgeStatus::Error(e) => Snapshot {
                status: DomjudgeStatus::Error(e),
                print_jobs: new.print_jobs,
                ..self.clone()
            },
            _ => new,
        };
        if *self == wanted {
            return false;
        }
        *self = wanted;
        true
    }

    /// Sets each balloon's ticket from `tickets`; reports whether any changed.
    /// Balloons missing from `tickets` keep their state.
    pub fn apply_tickets(&mut self, tickets: &HashMap<u32, Ticket>) -> bool {
        let mut changed = false;
        for balloon in &mut self.balloons {
            if let Some(ticket) = tickets.get(&balloon.id)
                && balloon.ticket != *ticket
            {
                balloon.ticket = ticket.clone();
                changed = true;
            }
        }
        changed
    }
}
