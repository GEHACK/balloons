use bode_core::balloon::{Balloon, Ticket};
use bode_core::print_job::PrintJob;
use bode_core::snapshot::{DomjudgeStatus, Snapshot};
use std::collections::HashMap;

fn balloon(id: u32) -> Balloon {
    Balloon {
        id,
        problem_id: "a".to_string(),
        problem_label: "A".to_string(),
        problem_rgb: "#ff0000".to_string(),
        team_id: "exteam".to_string(),
        team_name: "Example team".to_string(),
        location: None,
        done: false,
        first_solve: false,
        ticket: Default::default(),
        submitted_at: None,
    }
}

fn print_job(id: u32) -> PrintJob {
    PrintJob {
        id,
        team_name: None,
        ip: Some("10.0.0.2".to_string()),
        received_at: "12:00".to_string(),
        done: false,
    }
}

fn ok(balloons: Vec<Balloon>, frozen: bool) -> Snapshot {
    Snapshot {
        balloons,
        frozen,
        status: DomjudgeStatus::Ok,
        ..Default::default()
    }
}

fn error(message: &str) -> Snapshot {
    Snapshot {
        status: DomjudgeStatus::Error(message.to_string()),
        ..Default::default()
    }
}

#[test]
fn ok_replaces_everything() {
    let mut current = ok(vec![balloon(1)], false);
    let new = Snapshot {
        held_problems: vec!["B".to_string()],
        ..ok(vec![balloon(1), balloon(2)], true)
    };

    assert!(current.merge(new.clone()));
    assert_eq!(current, new);
}

#[test]
fn same_snapshot_is_no_change() {
    let mut current = ok(vec![balloon(1)], false);
    let same = current.clone();

    assert!(!current.merge(same));
}

#[test]
fn error_keeps_balloons_and_frozen() {
    let mut current = Snapshot {
        held_problems: vec!["B".to_string()],
        ..ok(vec![balloon(1)], true)
    };

    assert!(current.merge(error("connection refused")));
    assert_eq!(current.balloons, vec![balloon(1)]);
    assert_eq!(current.held_problems, vec!["B".to_string()]);
    assert!(current.frozen);
    assert_eq!(
        current.status,
        DomjudgeStatus::Error("connection refused".to_string())
    );
}

#[test]
fn error_takes_print_jobs() {
    let mut current = ok(vec![balloon(1)], false);
    let new = Snapshot {
        print_jobs: Some(vec![print_job(1)]),
        ..error("connection refused")
    };

    assert!(current.merge(new));
    assert_eq!(current.balloons, vec![balloon(1)]);
    assert_eq!(current.print_jobs, Some(vec![print_job(1)]));
}

#[test]
fn same_error_is_no_change() {
    let mut current = ok(vec![balloon(1)], false);
    current.merge(error("connection refused"));

    assert!(!current.merge(error("connection refused")));
}

#[test]
fn unconfigured_clears_balloons() {
    let mut current = ok(vec![balloon(1)], true);
    let new = Snapshot {
        status: DomjudgeStatus::Unconfigured,
        ..Default::default()
    };

    assert!(current.merge(new.clone()));
    assert_eq!(current, new);
}

#[test]
fn apply_tickets_reports_change_once() {
    let mut snapshot = ok(vec![balloon(1), balloon(2)], false);
    let tickets = HashMap::from([
        (1, Ticket::Printed("14:02".to_string())),
        (2, Ticket::Printing),
    ]);

    assert!(snapshot.apply_tickets(&tickets));
    assert_eq!(
        snapshot.balloons[0].ticket,
        Ticket::Printed("14:02".to_string())
    );
    assert_eq!(snapshot.balloons[1].ticket, Ticket::Printing);
    assert!(!snapshot.apply_tickets(&tickets));
}

#[test]
fn apply_tickets_ignores_unknown_balloons() {
    let mut snapshot = ok(vec![balloon(1)], false);
    let before = snapshot.clone();

    assert!(!snapshot.apply_tickets(&HashMap::from([(9, Ticket::Printing)])));
    assert_eq!(snapshot, before);
}

#[test]
fn apply_tickets_keeps_balloons_without_an_entry() {
    let mut snapshot = ok(vec![balloon(1), balloon(2)], false);
    snapshot.balloons[1].ticket = Ticket::Failed("no paper".to_string());

    assert!(snapshot.apply_tickets(&HashMap::from([(1, Ticket::Printing)])));
    assert_eq!(snapshot.balloons[0].ticket, Ticket::Printing);
    assert_eq!(
        snapshot.balloons[1].ticket,
        Ticket::Failed("no paper".to_string())
    );
    assert_eq!(balloon(3).ticket, Ticket::NotPrinted);
}
