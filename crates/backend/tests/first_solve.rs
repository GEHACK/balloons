use bode_backend::first_solve::{FirstSolve, excluded_teams, first_solves};
use bode_core::domjudge::{Judgement, Submission, Team};
use bode_core::settings::GroupFilters;
use std::collections::{HashMap, HashSet};

fn sub(id: &str, team: &str, time: &str) -> Submission {
    sub_on(id, team, "p", time)
}

fn sub_on(id: &str, team: &str, problem: &str, time: &str) -> Submission {
    Submission {
        id: id.to_string(),
        team_id: team.to_string(),
        problem_id: problem.to_string(),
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

fn standings(
    submissions: &[Submission],
    judgements: &[Judgement],
    excluded: &[&str],
) -> HashMap<String, FirstSolve> {
    let excluded = excluded.iter().copied().collect();
    first_solves(submissions, judgements, &excluded).unwrap()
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
fn a_later_judgement_of_a_submission_wins_over_an_earlier_one() {
    let subs = [sub("s1", "t1", "10:00:00"), sub("s2", "t2", "10:01:00")];
    // A rejudge: running, then correct.
    let judged = [verdict("s1", None), verdict("s1", Some("AC"))];
    assert_eq!(standing(&subs, &judged, &[]), team("t1"));
    // A rejudge: correct, then wrong, so the next submission is first.
    let judged = [
        verdict("s1", Some("AC")),
        verdict("s1", Some("WA")),
        verdict("s2", Some("AC")),
    ];
    assert_eq!(standing(&subs, &judged, &[]), team("t2"));
    // A rejudge: wrong, then running again, which holds the problem.
    let judged = [
        verdict("s1", Some("WA")),
        verdict("s1", None),
        verdict("s2", Some("AC")),
    ];
    assert_eq!(standing(&subs, &judged, &[]), Some(FirstSolve::Waiting));
}

#[test]
fn equal_times_keep_the_order_of_the_list() {
    let both_correct = [verdict("s1", Some("AC")), verdict("s2", Some("AC"))];
    let subs = [sub("s1", "t1", "10:00:00"), sub("s2", "t2", "10:00:00")];
    assert_eq!(standing(&subs, &both_correct, &[]), team("t1"));
    let subs = [sub("s2", "t2", "10:00:00"), sub("s1", "t1", "10:00:00")];
    assert_eq!(standing(&subs, &both_correct, &[]), team("t2"));

    // A pending one listed before a correct one of the same time holds the
    // problem; listed after it, it doesn't.
    let judged = [verdict("s2", Some("AC"))];
    let subs = [sub("s1", "t1", "10:00:00"), sub("s2", "t2", "10:00:00")];
    assert_eq!(standing(&subs, &judged, &[]), Some(FirstSolve::Waiting));
    let subs = [sub("s2", "t2", "10:00:00"), sub("s1", "t1", "10:00:00")];
    assert_eq!(standing(&subs, &judged, &[]), team("t2"));
}

#[test]
fn each_problem_is_settled_on_its_own() {
    let subs = [
        sub_on("s1", "t1", "a", "10:00:00"),
        sub_on("s2", "t2", "a", "10:01:00"),
        sub_on("s3", "t2", "b", "10:02:00"),
        sub_on("s4", "t1", "b", "10:03:00"),
        sub_on("s5", "t1", "c", "10:04:00"),
    ];
    // a: s1 is pending, so it waits. b: t2 is first. c: only rejected.
    let judged = [
        verdict("s2", Some("AC")),
        verdict("s3", Some("AC")),
        verdict("s4", Some("AC")),
        verdict("s5", Some("WA")),
    ];
    let expected = HashMap::from([
        ("a".to_string(), FirstSolve::Waiting),
        ("b".to_string(), FirstSolve::Team("t2".to_string())),
    ]);
    assert_eq!(standings(&subs, &judged, &[]), expected);
}

#[test]
fn only_counting_teams_make_a_problem_wait() {
    let subs = [
        sub_on("s1", "jury", "a", "09:00:00"),
        sub_on("s2", "t1", "b", "09:00:00"),
    ];
    // The excluded team's pending submission leaves problem a without entry.
    let expected = HashMap::from([("b".to_string(), FirstSolve::Waiting)]);
    assert_eq!(standings(&subs, &[], &["jury"]), expected);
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
