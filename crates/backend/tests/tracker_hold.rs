mod common;

use bode_backend::tracker::refresh;
use bode_core::{settings::GroupFilters, snapshot::Snapshot};
use common::{FakeBalloon, FakeDomjudge, config, fresh_store};
use std::collections::HashSet;

/// Problem `p` (label `A`) has an earlier submission of t3 without a verdict,
/// so its first solve is open. Problem `q` (label `B`) is solved by t1.
/// Balloons: 1 undelivered and 2 delivered, both of counting teams on `p`;
/// 3 undelivered on `p` of team `t5`, in a no-first-solve group; 4 on `q`.
const SUBMISSIONS: &str = r#"[
    {"id":"s0","team_id":"t3","problem_id":"p","time":"2026-12-19T09:59:00.000+01:00"},
    {"id":"s1","team_id":"t1","problem_id":"p","time":"2026-12-19T10:00:00.000+01:00"},
    {"id":"s2","team_id":"t4","problem_id":"p","time":"2026-12-19T10:01:00.000+01:00"},
    {"id":"s3","team_id":"t5","problem_id":"p","time":"2026-12-19T09:00:00.000+01:00"},
    {"id":"s4","team_id":"t1","problem_id":"q","time":"2026-12-19T10:00:00.000+01:00"}]"#;
const JUDGEMENTS: &str = r#"[
    {"submission_id":"s1","judgement_type_id":"AC"},
    {"submission_id":"s2","judgement_type_id":"AC"},
    {"submission_id":"s3","judgement_type_id":"AC"},
    {"submission_id":"s4","judgement_type_id":"AC"}]"#;

async fn open_first_solve() -> (Snapshot, Vec<u32>) {
    let (store, _dir) = fresh_store().await;
    let fake = FakeDomjudge::start().await;
    fake.balloon(FakeBalloon::new(1, "t1"))
        .balloon(FakeBalloon::new(2, "t4").done(true))
        .balloon(FakeBalloon::new(3, "t5"))
        .balloon(FakeBalloon::new(4, "t1").problem("q", "B"))
        .team("t1", &["part"])
        .team("t3", &["part"])
        .team("t4", &["part"])
        .team("t5", &["nfs"])
        .submissions(SUBMISSIONS)
        .judgements(JUDGEMENTS);
    store
        .set_domjudge_config(&config(fake.url()))
        .await
        .unwrap();
    store
        .set_group_filters(&GroupFilters {
            no_first_solve: HashSet::from(["nfs".to_string()]),
            ..Default::default()
        })
        .await
        .unwrap();
    refresh(&store).await
}

fn ids(snapshot: &Snapshot) -> Vec<u32> {
    let mut ids: Vec<u32> = snapshot.balloons.iter().map(|b| b.id).collect();
    ids.sort();
    ids
}

#[tokio::test]
async fn only_undelivered_balloons_of_a_waiting_problem_are_held() {
    let (snapshot, held) = open_first_solve().await;

    // Balloon 1 is held; the delivered balloon 2 of the same problem is not.
    assert_eq!(held, [1]);
    assert_eq!(snapshot.held_problems, ["A"]);
    assert!(ids(&snapshot).contains(&2));
    assert!(!ids(&snapshot).contains(&1));
    // A delivered balloon is no first solve: that is still open.
    assert!(
        snapshot
            .balloons
            .iter()
            .all(|b| b.id == 4 || !b.first_solve)
    );
}

#[tokio::test]
async fn a_no_first_solve_team_is_not_held_next_to_a_held_counting_team() {
    let (snapshot, held) = open_first_solve().await;

    // Team t5's balloon 3 stays, although t1's balloon 1 on the same problem
    // is held, and t5's own earlier correct submission doesn't make it first.
    assert!(ids(&snapshot).contains(&3));
    assert!(!held.contains(&3));
    assert!(
        !snapshot
            .balloons
            .iter()
            .find(|b| b.id == 3)
            .unwrap()
            .first_solve
    );
}

#[tokio::test]
async fn a_waiting_problem_does_not_hold_other_problems() {
    let (snapshot, held) = open_first_solve().await;

    assert!(!held.contains(&4));
    let balloon = snapshot.balloons.iter().find(|b| b.id == 4).unwrap();
    assert!(balloon.first_solve);
}
