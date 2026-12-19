use bode_backend::printing::to_print;
use bode_core::balloon::{Balloon, Ticket};

fn balloon(id: u32, submitted_at: Option<f64>) -> Balloon {
    Balloon {
        id,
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
    assert_eq!(to_print(&balloons, &[1, 2, 4], now), [1, 4]);
}

#[test]
fn a_submission_exactly_at_the_window_prints() {
    let now = 10_000.0;
    assert_eq!(to_print(&[balloon(1, Some(now - 300.0))], &[1], now), [1]);
}
