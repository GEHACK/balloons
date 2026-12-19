use bode_backend::printing::to_print;
use bode_core::balloon::{Balloon, Ticket};
use std::collections::HashSet;

fn balloon(id: u32, submitted_at: Option<f64>) -> Balloon {
    Balloon {
        id,
        problem_id: "a".to_string(),
        problem_label: "A".to_string(),
        problem_rgb: "#ff0000".to_string(),
        team_id: "t".to_string(),
        team_name: "Team".to_string(),
        location: None,
        done: false,
        first_solve: false,
        ticket: Ticket::NotPrinted,
        submitted_at,
    }
}

#[test]
fn prints_only_new_recent_balloons() {
    let now = 10_000.0;
    let balloons = [
        balloon(1, Some(now - 10.0)),  // new and recent
        balloon(2, Some(now - 301.0)), // new but older than five minutes
        balloon(3, Some(now - 10.0)),  // recent but already seen
        balloon(4, None),              // unknown time counts as recent
    ];
    assert_eq!(
        to_print(&balloons, &[1, 2, 4], now, &HashSet::new()),
        [1, 4]
    );
}

#[test]
fn a_submission_exactly_at_the_window_prints() {
    let now = 10_000.0;
    let balloons = [balloon(1, Some(now - 300.0))];
    assert_eq!(to_print(&balloons, &[1], now, &HashSet::new()), [1]);
}

#[test]
fn a_delivered_balloon_never_prints() {
    let now = 10_000.0;
    let mut delivered = balloon(1, Some(now - 10.0));
    delivered.done = true;
    assert!(to_print(&[delivered.clone()], &[1], now, &HashSet::from([1])).is_empty());
}

#[test]
fn a_first_solve_prints_however_old() {
    let now = 10_000.0;
    let mut first = balloon(1, Some(now - 600.0));
    first.first_solve = true;
    let later = balloon(2, Some(now - 600.0));
    assert_eq!(
        to_print(&[first, later], &[1, 2], now, &HashSet::new()),
        [1]
    );
}

#[test]
fn a_held_balloon_prints_however_old() {
    let now = 10_000.0;
    let balloons = [balloon(1, Some(now - 600.0))];
    assert_eq!(to_print(&balloons, &[1], now, &HashSet::from([1])), [1]);
    assert!(to_print(&balloons, &[1], now, &HashSet::new()).is_empty());
}
