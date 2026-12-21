use bode_core::balloon::Balloon;
use bode_core::print_job::PrintJob;
use bode_core::scan::{Code, Item, Lookup, lookup, parse};

fn balloon(id: u32, done: bool) -> Balloon {
    Balloon {
        id,
        problem_id: "a".to_string(),
        problem_label: "A".to_string(),
        problem_rgb: "#ff0000".to_string(),
        team_id: "exteam".to_string(),
        team_name: "Example team".to_string(),
        location: Some("Room 1".to_string()),
        done,
        first_solve: false,
        ticket: Default::default(),
        submitted_at: None,
    }
}

fn job(id: u32, team_name: Option<&str>, ip: Option<&str>, done: bool) -> PrintJob {
    PrintJob {
        id,
        team_name: team_name.map(str::to_string),
        ip: ip.map(str::to_string),
        received_at: "12:00".to_string(),
        done,
    }
}

#[test]
fn balloon_and_print_job() {
    assert_eq!(parse("B42"), Some(Code::Balloon(42)));
    assert_eq!(parse("P7"), Some(Code::PrintJob(7)));
}

#[test]
fn prefix_is_case_insensitive_and_whitespace_ignored() {
    assert_eq!(parse(" b42\n"), Some(Code::Balloon(42)));
    assert_eq!(parse("p7"), Some(Code::PrintJob(7)));
}

#[test]
fn rejects_anything_else() {
    for input in [
        "",
        "42",
        "B",
        "B-1",
        "B+1",
        "B4 2",
        "X42",
        "B99999999999",
        "https://x/scan?id=4",
    ] {
        assert_eq!(parse(input), None, "{input:?}");
    }
}

#[test]
fn not_a_code_is_a_problem_quoting_the_text() {
    assert_eq!(
        lookup("hello", &[], None),
        Lookup::Problem("\"hello\" is not a Bode code. Scan it again.".to_string())
    );
}

#[test]
fn unknown_balloon_is_a_problem() {
    assert_eq!(
        lookup("B2", &[balloon(1, false)], None),
        Lookup::Problem(
            "There's no balloon B2. Scan the ticket again, or deliver it from the list."
                .to_string()
        )
    );
}

#[test]
fn undelivered_balloon_is_delivered_whatever_the_case() {
    let balloons = [balloon(1, true), balloon(2, false)];
    assert_eq!(
        lookup(" b2 ", &balloons, None),
        Lookup::Deliver(Item::Balloon(balloon(2, false)))
    );
}

#[test]
fn done_balloon_is_already_delivered() {
    assert_eq!(
        lookup("B1", &[balloon(1, true)], None),
        Lookup::AlreadyDelivered(Item::Balloon(balloon(1, true)))
    );
}

#[test]
fn print_job_while_print_jobs_are_off_is_a_problem() {
    assert_eq!(
        lookup("P7", &[], None),
        Lookup::Problem(
            "P7 is a print job, and print jobs are turned off in the settings.".to_string()
        )
    );
    // Turned on, the same code is unknown rather than off.
    assert_eq!(
        lookup("P7", &[], Some(&[])),
        Lookup::Problem(
            "There's no print job P7. Scan the cover sheet again, or deliver it from the list."
                .to_string()
        )
    );
}

#[test]
fn print_jobs_deliver_or_are_already_delivered() {
    let jobs = [job(7, None, None, false), job(8, None, None, true)];
    assert_eq!(
        lookup("p7", &[], Some(&jobs)),
        Lookup::Deliver(Item::PrintJob(jobs[0].clone()))
    );
    assert_eq!(
        lookup("P8", &[], Some(&jobs)),
        Lookup::AlreadyDelivered(Item::PrintJob(jobs[1].clone()))
    );
}

#[test]
fn balloon_and_print_job_ids_are_separate() {
    let jobs = [job(1, None, None, false)];
    assert_eq!(
        lookup("B1", &[], Some(&jobs)),
        Lookup::Problem(
            "There's no balloon B1. Scan the ticket again, or deliver it from the list."
                .to_string()
        )
    );
    assert_eq!(
        lookup("P1", &[balloon(1, false)], Some(&[])),
        Lookup::Problem(
            "There's no print job P1. Scan the cover sheet again, or deliver it from the list."
                .to_string()
        )
    );
}

#[test]
fn item_code_and_text() {
    let b = Item::Balloon(balloon(4, false));
    assert_eq!(b.code(), Code::Balloon(4));
    assert_eq!(b.name(), "A for Example team");
    assert_eq!(b.detail(), "Room 1");
    let mut no_room = balloon(4, false);
    no_room.location = None;
    assert_eq!(Item::Balloon(no_room).detail(), "no location");

    let j = Item::PrintJob(job(3, Some("Team"), Some("10.0.0.2"), false));
    assert_eq!(j.code(), Code::PrintJob(3));
    assert_eq!(j.name(), "print job P3 for Team");
    assert_eq!(j.detail(), "machine 10.0.0.2");
}

#[test]
fn print_job_detail_without_team_is_when_it_came_in() {
    for ip in [Some("10.0.0.2"), None] {
        let j = Item::PrintJob(job(3, None, ip, false));
        assert_eq!(j.detail(), "received 12:00");
    }
    assert_eq!(
        Item::PrintJob(job(3, None, Some("10.0.0.2"), false)).name(),
        "print job P3 for machine 10.0.0.2"
    );
}
