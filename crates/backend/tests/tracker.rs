mod common;

use bode_backend::{
    store::Store,
    tracker::{Tracker, refresh},
};
use bode_core::{settings::GroupFilters, snapshot::DomjudgeStatus};
use common::{FakeBalloon, FakeDomjudge, config, fresh_store};
use std::{
    collections::{HashMap, HashSet},
    sync::Arc,
    time::Duration,
};
use tokio::time::timeout;
use tokio_stream::StreamExt;

/// Nothing listens on port 1, so the connection is refused right away.
async fn configure_unreachable(store: &Store) {
    store
        .set_domjudge_config(&config("http://127.0.0.1:1"))
        .await
        .unwrap();
}

#[tokio::test]
async fn unconfigured_store_gives_unconfigured() {
    let (store, _dir) = fresh_store().await;
    let (snapshot, _) = refresh(&store).await;
    assert_eq!(snapshot.status, DomjudgeStatus::Unconfigured);
    assert!(snapshot.balloons.is_empty());
}

#[tokio::test]
async fn unreachable_domjudge_gives_error() {
    let (store, _dir) = fresh_store().await;
    configure_unreachable(&store).await;

    let (snapshot, _) = refresh(&store).await;
    assert!(
        matches!(snapshot.status, DomjudgeStatus::Error(_)),
        "expected an error, got {:?}",
        snapshot.status
    );
}

#[tokio::test]
async fn fresh_tracker_is_unconfigured() {
    let (store, _dir) = fresh_store().await;
    let tracker = Tracker::new(store);

    assert_eq!(tracker.snapshot().status, DomjudgeStatus::Unconfigured);
}

#[tokio::test]
async fn set_delivered_without_connection_fails() {
    let (store, _dir) = fresh_store().await;
    let tracker = Tracker::new(store);

    let err = tracker.set_delivered(1, true).await.unwrap_err();
    assert!(
        format!("{err:#}").contains("not configured"),
        "unexpected error: {err:#}"
    );
}

#[tokio::test]
async fn set_delivered_on_unreachable_domjudge_fails() {
    let (store, _dir) = fresh_store().await;
    configure_unreachable(&store).await;
    let tracker = Tracker::new(store);

    let err = tracker.set_delivered(1, true).await.unwrap_err();
    assert!(
        format!("{err:#}").contains("marking balloon 1 delivered"),
        "unexpected error: {err:#}"
    );
}

#[tokio::test]
async fn set_undelivered_on_unreachable_domjudge_fails() {
    let (store, _dir) = fresh_store().await;
    configure_unreachable(&store).await;
    let tracker = Tracker::new(store);

    let err = tracker.set_delivered(1, false).await.unwrap_err();
    assert!(
        format!("{err:#}").contains("marking balloon 1 undelivered"),
        "unexpected error: {err:#}"
    );
}

#[tokio::test]
async fn updates_start_with_the_current_snapshot() {
    let (store, _dir) = fresh_store().await;
    let tracker = Tracker::new(store);

    let first = tracker.updates().next().await.unwrap();
    assert_eq!(first.status, DomjudgeStatus::Unconfigured);
}

#[tokio::test]
async fn a_balloon_that_is_not_listed_is_not_queued_for_printing() {
    let (store, _dir) = fresh_store().await;
    let tracker = Tracker::new(store);

    assert!(!tracker.start_printing(7));
}

#[tokio::test]
async fn updates_follow_the_running_tracker() {
    let (store, _dir) = fresh_store().await;
    configure_unreachable(&store).await;
    let tracker = Arc::new(Tracker::new(store));
    let mut updates = tracker.updates();

    let runner = Arc::clone(&tracker);
    tokio::spawn(async move { runner.run().await });

    let error = async {
        while let Some(snapshot) = updates.next().await {
            if matches!(snapshot.status, DomjudgeStatus::Error(_)) {
                return;
            }
        }
    };
    timeout(Duration::from_secs(10), error)
        .await
        .expect("no error snapshot within 10 seconds");
}

const SOLVED: &str =
    r#"[{"id":"s1","team_id":"t1","problem_id":"p","time":"2026-12-19T10:00:00.000+01:00"}]"#;
const SOLVED_VERDICT: &str = r#"[{"submission_id":"s1","judgement_type_id":"AC"}]"#;

/// A fake DOMjudge with balloon 1 of team `t1` (group `part`) and balloon 2 of
/// team `t2`, which is in group `jury`.
async fn fake_domjudge(submissions: &str, judgements: &str) -> FakeDomjudge {
    let fake = FakeDomjudge::start().await;
    fake.balloon(FakeBalloon::new(1, "t1"))
        .balloon(FakeBalloon::new(2, "t2"))
        .team("t1", &["part"])
        .team("t2", &["jury"])
        .submissions(submissions)
        .judgements(judgements);
    fake
}

/// A store connected to the fake DOMjudge, hiding group `jury`. The test can
/// change the fake's judgements between refreshes.
async fn fake_contest(
    submissions: &str,
    judgements: &str,
) -> (Store, tempfile::TempDir, FakeDomjudge) {
    let (store, dir) = fresh_store().await;
    let fake = fake_domjudge(submissions, judgements).await;
    store
        .set_domjudge_config(&config(fake.url()))
        .await
        .unwrap();
    store
        .set_group_filters(&GroupFilters {
            hidden: HashSet::from(["jury".to_string()]),
            ..Default::default()
        })
        .await
        .unwrap();
    (store, dir, fake)
}

#[tokio::test]
async fn refresh_hides_filtered_balloons_and_records_them_as_seen() {
    let (store, _dir, _fake) = fake_contest(SOLVED, SOLVED_VERDICT).await;

    let (snapshot, _) = refresh(&store).await;

    assert_eq!(snapshot.status, DomjudgeStatus::Ok);
    let ids: Vec<u32> = snapshot.balloons.iter().map(|b| b.id).collect();
    assert_eq!(ids, [1]);
    assert!(snapshot.balloons[0].first_solve);
    assert_eq!(
        store.first_solves().await.unwrap(),
        HashMap::from([("p".to_string(), "t1".to_string())])
    );
    // The hidden balloon counts as seen, the shown one is left for printing.
    assert_eq!(store.mark_seen(&[(1, None), (2, None)]).await.unwrap(), [1]);
}

const T1_AFTER_T3: &str = r#"[{"id":"s0","team_id":"t3","problem_id":"p","time":"2026-12-19T09:59:00.000+01:00"},
    {"id":"s1","team_id":"t1","problem_id":"p","time":"2026-12-19T10:00:00.000+01:00"}]"#;

#[tokio::test]
async fn refresh_holds_balloons_until_the_first_solve_is_certain() {
    // Team t3 submitted before t1 and isn't judged yet.
    let (store, _dir, _fake) = fake_contest(T1_AFTER_T3, SOLVED_VERDICT).await;

    let (snapshot, held) = refresh(&store).await;

    assert_eq!(snapshot.status, DomjudgeStatus::Ok);
    assert!(snapshot.balloons.is_empty());
    assert_eq!(held, [1]);
    assert_eq!(snapshot.held_problems, ["A"]);
    assert!(store.first_solves().await.unwrap().is_empty());
    // The held balloon isn't recorded as seen, so it prints once released.
    assert_eq!(store.mark_seen(&[(1, None), (2, None)]).await.unwrap(), [1]);
}

#[tokio::test]
async fn a_no_first_solve_team_is_never_held() {
    let (store, _dir, _fake) = fake_contest(T1_AFTER_T3, SOLVED_VERDICT).await;
    store
        .set_group_filters(&GroupFilters {
            hidden: HashSet::from(["jury".to_string()]),
            no_first_solve: HashSet::from(["part".to_string()]),
        })
        .await
        .unwrap();

    // t3 is still pending, but t1 can't be first anyway.
    let (snapshot, held) = refresh(&store).await;

    assert!(held.is_empty());
    assert_eq!(snapshot.balloons.len(), 1);
    assert!(!snapshot.balloons[0].first_solve);
}

#[tokio::test]
async fn a_problem_solved_only_by_no_first_solve_teams_needs_no_submissions() {
    // Unreadable submissions would fail the refresh if they were fetched.
    let (store, _dir, _fake) = fake_contest("not json", "not json").await;
    store
        .set_group_filters(&GroupFilters {
            hidden: HashSet::from(["jury".to_string()]),
            no_first_solve: HashSet::from(["part".to_string()]),
        })
        .await
        .unwrap();

    let (snapshot, held) = refresh(&store).await;

    assert_eq!(snapshot.status, DomjudgeStatus::Ok);
    assert!(held.is_empty());
    assert_eq!(snapshot.balloons.len(), 1);
    assert!(!snapshot.balloons[0].first_solve);
}

#[tokio::test]
async fn a_released_first_solve_stays_with_its_team_after_a_rejudge() {
    let (store, _dir, fake) = fake_contest(T1_AFTER_T3, SOLVED_VERDICT).await;
    assert_eq!(refresh(&store).await.1, [1]);

    // t3's submission is judged wrong: t1 is certain.
    fake.judgements(
        r#"[{"submission_id":"s0","judgement_type_id":"WA"},
        {"submission_id":"s1","judgement_type_id":"AC"}]"#,
    );
    let (released, held) = refresh(&store).await;
    assert!(held.is_empty());
    assert!(released.held_problems.is_empty());
    assert_eq!(released.balloons.len(), 1);
    assert!(released.balloons[0].first_solve);
    let stored = HashMap::from([("p".to_string(), "t1".to_string())]);
    assert_eq!(store.first_solves().await.unwrap(), stored);

    // A rejudge makes t3's submission correct, and earlier than t1's.
    fake.judgements(
        r#"[{"submission_id":"s0","judgement_type_id":"AC"},
        {"submission_id":"s1","judgement_type_id":"AC"}]"#,
    );
    let (rejudged, held) = refresh(&store).await;
    assert!(held.is_empty());
    assert!(rejudged.balloons[0].first_solve);
    assert_eq!(store.first_solves().await.unwrap(), stored);
}
