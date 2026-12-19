use bode_backend::first_solve::{FirstSolve, excluded_teams, first_solves};
use bode_core::domjudge::{Judgement, Submission, Team};
use bode_core::settings::GroupFilters;
use std::collections::HashSet;

fn sub(id: &str, team: &str, time: &str) -> Submission {
    Submission {
        id: id.to_string(),
        team_id: team.to_string(),
        problem_id: "p".to_string(),
        time: format!("2026-12-19T{time}.000+01:00"),
    }
}

fn verdict(submission: &str, verdict: Option<&str>) -> Judgement {
    Judgement {
        submission_id: submission.to_string(),
        judgement_type_id: verdict.map(str::to_string),
    }
}

fn standing(
    submissions: &[Submission],
    judgements: &[Judgement],
    excluded: &[&str],
) -> Option<FirstSolve> {
    let excluded = excluded.iter().copied().collect();
    first_solves(submissions, judgements, &excluded)
        .unwrap()
        .remove("p")
}

fn team(t: &str) -> Option<FirstSolve> {
    Some(FirstSolve::Team(t.to_string()))
}

#[test]
fn earliest_correct_wins_and_later_pending_does_not_matter() {
    let subs = [sub("s1", "t1", "10:00:00"), sub("s2", "t2", "10:01:00")];
    let judged = [verdict("s1", Some("AC"))];
    assert_eq!(standing(&subs, &judged, &[]), team("t1"));
}

#[test]
fn an_earlier_submission_without_verdict_holds_the_problem() {
    let subs = [sub("s1", "t1", "10:00:00"), sub("s2", "t2", "10:01:00")];
    let judged = [verdict("s2", Some("AC"))];
    assert_eq!(standing(&subs, &judged, &[]), Some(FirstSolve::Waiting));
}

#[test]
fn a_judgement_still_running_counts_as_pending() {
    let subs = [sub("s1", "t1", "10:00:00"), sub("s2", "t2", "10:01:00")];
    let judged = [verdict("s1", None), verdict("s2", Some("AC"))];
    assert_eq!(standing(&subs, &judged, &[]), Some(FirstSolve::Waiting));
}

#[test]
fn an_earlier_rejected_submission_is_skipped() {
    let subs = [sub("s1", "t1", "10:00:00"), sub("s2", "t2", "10:01:00")];
    let judged = [verdict("s1", Some("WA")), verdict("s2", Some("AC"))];
    assert_eq!(standing(&subs, &judged, &[]), team("t2"));
}

#[test]
fn excluded_teams_neither_hold_nor_win() {
    let subs = [
        sub("s1", "jury", "09:00:00"),
        sub("s2", "t2", "10:00:00"),
        sub("s3", "jury", "09:30:00"),
    ];
    let judged = [verdict("s2", Some("AC")), verdict("s3", Some("AC"))];
    assert_eq!(standing(&subs, &judged, &["jury"]), team("t2"));
}

#[test]
fn order_comes_from_the_parsed_time_not_the_text_or_the_list() {
    // 09:30 UTC is 10:30 in Amsterdam, later than 10:00+01:00.
    let mut utc = sub("s1", "t1", "00:00:00");
    utc.time = "2026-12-19T09:30:00.000+00:00".to_string();
    let subs = [utc, sub("s2", "t2", "10:00:00")];
    let judged = [verdict("s1", Some("AC")), verdict("s2", Some("AC"))];
    assert_eq!(standing(&subs, &judged, &[]), team("t2"));
}

#[test]
fn a_problem_nobody_counting_solved_has_no_entry() {
    let subs = [sub("s1", "t1", "10:00:00")];
    let judged = [verdict("s1", Some("WA"))];
    assert_eq!(standing(&subs, &judged, &[]), None);
}

#[test]
fn an_unreadable_time_is_an_error() {
    let mut s = sub("s1", "t1", "10:00:00");
    s.time = "yesterday".to_string();
    let err = first_solves(&[s], &[], &HashSet::new()).unwrap_err();
    assert!(format!("{err:#}").contains("submission s1"));
}

#[test]
fn hidden_and_no_first_solve_groups_are_excluded() {
    let team = |id: &str, group: &str| Team {
        id: id.to_string(),
        group_ids: vec![group.to_string()],
    };
    let teams = [team("a", "h"), team("b", "n"), team("c", "x")];
    let filters = GroupFilters {
        hidden: HashSet::from(["h".to_string()]),
        no_first_solve: HashSet::from(["n".to_string()]),
    };
    assert_eq!(excluded_teams(&teams, &filters), HashSet::from(["a", "b"]));
}
