mod common;

use bode_backend::{
    domjudge::Config,
    store::Store,
    tracker::{Tracker, refresh},
};
use bode_core::{settings::GroupFilters, snapshot::DomjudgeStatus};
use common::fresh_store;
use std::{
    collections::{HashMap, HashSet},
    sync::{Arc, Mutex},
    time::Duration,
};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::time::timeout;
use tokio_stream::StreamExt;

/// Nothing listens on port 1, so the connection is refused right away.
async fn configure_unreachable(store: &Store) {
    store
        .set_domjudge_config(&Config {
            base_url: "http://127.0.0.1:1".to_string(),
            user: "balloon".to_string(),
            password: "secret".to_string(),
            contest_id: "demo".to_string(),
        })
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

type Judgements = Arc<Mutex<&'static str>>;

fn judgements(json: &'static str) -> Judgements {
    Arc::new(Mutex::new(json))
}

/// A fake DOMjudge answering `/balloons`, `/teams`, `/state`, `/submissions`
/// and `/judgements`: balloon 1 of team `t1`, balloon 2 of team `t2`, which is
/// in group `jury`. The test can change the judgements between refreshes.
async fn fake_domjudge(submissions: &'static str, judgements: Judgements) -> String {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    tokio::spawn(async move {
        while let Ok((mut socket, _)) = listener.accept().await {
            let mut request = [0; 4096];
            let n = socket.read(&mut request).await.unwrap_or(0);
            let head = String::from_utf8_lossy(&request[..n]);
            let path = head.split_whitespace().nth(1).unwrap_or("");
            let balloon = |id: u32, team: &str| {
                format!(
                    r##"{{"balloonid":{id},"time":"1000.5","contestproblem":{{"id":"p","label":"A","rgb":"#ff0000"}},"team":"{team}: Team","teamid":"{team}","location":null,"done":false}}"##
                )
            };
            let body = match path.rsplit('/').next().unwrap_or("") {
                "balloons" => format!("[{},{}]", balloon(1, "t1"), balloon(2, "t2")),
                "teams" => r#"[{"id":"t1","group_ids":["part"]},{"id":"t2","group_ids":["jury"]}]"#
                    .to_string(),
                "state" => r#"{"frozen":null,"thawed":null}"#.to_string(),
                "submissions" => submissions.to_string(),
                "judgements" => judgements.lock().unwrap().to_string(),
                _ => "{}".to_string(),
            };
            let response = format!(
                "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
                body.len()
            );
            let _ = socket.write_all(response.as_bytes()).await;
        }
    });
    url
}

/// A store connected to the fake DOMjudge, hiding group `jury`.
async fn fake_contest(
    submissions: &'static str,
    judgements: Judgements,
) -> (Store, tempfile::TempDir) {
    let (store, dir) = fresh_store().await;
    store
        .set_domjudge_config(&Config {
            base_url: fake_domjudge(submissions, judgements).await,
            user: "balloon".to_string(),
            password: "secret".to_string(),
            contest_id: "demo".to_string(),
        })
        .await
        .unwrap();
    store
        .set_group_filters(&GroupFilters {
            hidden: HashSet::from(["jury".to_string()]),
            ..Default::default()
        })
        .await
        .unwrap();
    (store, dir)
}

#[tokio::test]
async fn refresh_hides_filtered_balloons_and_records_them_as_seen() {
    let (store, _dir) = fake_contest(SOLVED, judgements(SOLVED_VERDICT)).await;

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
    assert_eq!(store.mark_seen(&[1, 2]).await.unwrap(), [1]);
}

const T1_AFTER_T3: &str = r#"[{"id":"s0","team_id":"t3","problem_id":"p","time":"2026-12-19T09:59:00.000+01:00"},
    {"id":"s1","team_id":"t1","problem_id":"p","time":"2026-12-19T10:00:00.000+01:00"}]"#;

#[tokio::test]
async fn refresh_holds_balloons_until_the_first_solve_is_certain() {
    // Team t3 submitted before t1 and isn't judged yet.
    let (store, _dir) = fake_contest(T1_AFTER_T3, judgements(SOLVED_VERDICT)).await;

    let (snapshot, held) = refresh(&store).await;

    assert_eq!(snapshot.status, DomjudgeStatus::Ok);
    assert!(snapshot.balloons.is_empty());
    assert_eq!(held, [1]);
    assert_eq!(snapshot.held_problems, ["A"]);
    assert!(store.first_solves().await.unwrap().is_empty());
    // The held balloon isn't recorded as seen, so it prints once released.
    assert_eq!(store.mark_seen(&[1, 2]).await.unwrap(), [1]);
}

#[tokio::test]
async fn a_no_first_solve_team_is_never_held() {
    let (store, _dir) = fake_contest(T1_AFTER_T3, judgements(SOLVED_VERDICT)).await;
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
    let (store, _dir) = fake_contest("not json", judgements("not json")).await;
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
    let verdicts = judgements(SOLVED_VERDICT);
    let (store, _dir) = fake_contest(T1_AFTER_T3, verdicts.clone()).await;
    assert_eq!(refresh(&store).await.1, [1]);

    // t3's submission is judged wrong: t1 is certain.
    *verdicts.lock().unwrap() = r#"[{"submission_id":"s0","judgement_type_id":"WA"},
        {"submission_id":"s1","judgement_type_id":"AC"}]"#;
    let (released, held) = refresh(&store).await;
    assert!(held.is_empty());
    assert!(released.held_problems.is_empty());
    assert_eq!(released.balloons.len(), 1);
    assert!(released.balloons[0].first_solve);
    let stored = HashMap::from([("p".to_string(), "t1".to_string())]);
    assert_eq!(store.first_solves().await.unwrap(), stored);

    // A rejudge makes t3's submission correct, and earlier than t1's.
    *verdicts.lock().unwrap() = r#"[{"submission_id":"s0","judgement_type_id":"AC"},
        {"submission_id":"s1","judgement_type_id":"AC"}]"#;
    let (rejudged, held) = refresh(&store).await;
    assert!(held.is_empty());
    assert!(rejudged.balloons[0].first_solve);
    assert_eq!(store.first_solves().await.unwrap(), stored);
}
