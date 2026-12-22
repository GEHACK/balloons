mod common;

use bode_backend::tracker::{Tracker, groups, refresh};
use bode_core::{domjudge::Group, snapshot::Snapshot};
use common::{FakeBalloon, FakeDomjudge, config, fresh_store};
use std::{sync::Arc, time::Duration};
use tokio::time::timeout;
use tokio_stream::StreamExt;

/// A running tracker on a fake DOMjudge with balloon 1 of team `t1`.
async fn running_tracker() -> (Arc<Tracker>, FakeDomjudge, tempfile::TempDir) {
    let (store, dir) = fresh_store().await;
    let fake = FakeDomjudge::start().await;
    fake.balloon(FakeBalloon::new(1, "t1"))
        .team("t1", &["part"]);
    store
        .set_domjudge_config(&config(fake.url()))
        .await
        .unwrap();
    let tracker = Arc::new(Tracker::new(store));
    let runner = Arc::clone(&tracker);
    tokio::spawn(async move { runner.run().await });
    (tracker, fake, dir)
}

/// Waits for a snapshot that satisfies `wanted`, well within the 5 s interval,
/// so only a triggered refresh can get there.
async fn wait_for(tracker: &Tracker, wanted: impl Fn(&Snapshot) -> bool) -> Snapshot {
    let mut updates = tracker.updates();
    timeout(Duration::from_secs(3), async {
        while let Some(snapshot) = updates.next().await {
            if wanted(&snapshot) {
                return snapshot;
            }
        }
        unreachable!("the stream never ends")
    })
    .await
    .expect("no matching snapshot within 3 seconds")
}

#[tokio::test]
async fn delivering_and_undoing_posts_to_domjudge_and_refreshes() {
    let (tracker, fake, _dir) = running_tracker().await;
    wait_for(&tracker, |s| s.balloons.len() == 1).await;

    tracker.set_delivered(1, true).await.unwrap();
    assert_eq!(fake.is_done(1), Some(true));
    assert!(
        fake.requests().contains(&(
            "POST".to_string(),
            "/api/v4/contests/demo/balloons/1/done".to_string()
        )),
        "requests: {:?}",
        fake.requests()
    );
    // The refresh it triggers shows the balloon as delivered, within the 5 s interval.
    wait_for(&tracker, |s| s.balloons.iter().any(|b| b.done)).await;

    tracker.set_delivered(1, false).await.unwrap();
    assert_eq!(fake.is_done(1), Some(false));
    assert!(
        fake.requests().contains(&(
            "POST".to_string(),
            "/api/v4/contests/demo/balloons/1/undone".to_string()
        )),
        "requests: {:?}",
        fake.requests()
    );
    wait_for(&tracker, |s| {
        s.balloons.len() == 1 && s.balloons.iter().all(|b| !b.done)
    })
    .await;
}

#[tokio::test]
async fn set_delivered_of_an_unknown_balloon_fails() {
    let (store, _dir) = fresh_store().await;
    let fake = FakeDomjudge::start().await;
    store
        .set_domjudge_config(&config(fake.url()))
        .await
        .unwrap();
    let tracker = Tracker::new(store);

    let err = tracker.set_delivered(9, true).await.unwrap_err();
    assert!(
        format!("{err:#}").contains("marking balloon 9 delivered"),
        "unexpected error: {err:#}"
    );
}

#[tokio::test]
async fn a_trigger_refreshes_before_the_interval() {
    let (tracker, fake, _dir) = running_tracker().await;
    wait_for(&tracker, |s| s.balloons.len() == 1).await;

    fake.balloon(FakeBalloon::new(2, "t1"));
    tracker.trigger_refresh();

    wait_for(&tracker, |s| s.balloons.len() == 2).await;
}

#[tokio::test]
async fn groups_come_from_domjudge() {
    let (store, _dir) = fresh_store().await;
    let fake = FakeDomjudge::start().await;
    fake.group("g1", "Participants", false)
        .group("g2", "Jury", true);
    store
        .set_domjudge_config(&config(fake.url()))
        .await
        .unwrap();

    let found = groups(&store).await.unwrap();

    assert_eq!(
        found,
        Some(vec![
            Group {
                id: "g1".to_string(),
                name: "Participants".to_string(),
                hidden: false,
            },
            Group {
                id: "g2".to_string(),
                name: "Jury".to_string(),
                hidden: true,
            },
        ])
    );
}

#[tokio::test]
async fn groups_without_a_connection_are_none() {
    let (store, _dir) = fresh_store().await;

    assert_eq!(groups(&store).await.unwrap(), None);
}

#[tokio::test]
async fn groups_of_an_unreachable_domjudge_fail() {
    let (store, _dir) = fresh_store().await;
    store
        .set_domjudge_config(&config("http://127.0.0.1:1"))
        .await
        .unwrap();

    let err = groups(&store).await.unwrap_err();

    assert!(
        format!("{err:#}").contains("fetching groups"),
        "unexpected error: {err:#}"
    );
}

#[tokio::test]
async fn a_frozen_contest_shows_in_the_snapshot_until_thawed() {
    let (store, _dir) = fresh_store().await;
    let fake = FakeDomjudge::start().await;
    store
        .set_domjudge_config(&config(fake.url()))
        .await
        .unwrap();

    assert!(!refresh(&store).await.0.frozen);

    fake.state(Some("2026-12-19T12:00:00.000+01:00"), None);
    assert!(refresh(&store).await.0.frozen);

    fake.state(
        Some("2026-12-19T12:00:00.000+01:00"),
        Some("2026-12-19T13:00:00.000+01:00"),
    );
    assert!(!refresh(&store).await.0.frozen);
}

#[tokio::test]
async fn publishing_print_jobs_wakes_subscribers_only_on_a_change() {
    let (store, _dir) = fresh_store().await;
    store.set_print_jobs_enabled(true).await.unwrap();
    let tracker = Tracker::new(store.clone());
    let mut updates = tracker.updates();
    assert_eq!(updates.next().await.unwrap().print_jobs, None);

    // Turning them on publishes an empty list.
    tracker.publish_print_jobs().await;
    let first = timeout(Duration::from_secs(3), updates.next())
        .await
        .expect("no update for the first publish")
        .unwrap();
    assert_eq!(first.print_jobs, Some(vec![]));

    // The same list again is no news.
    tracker.publish_print_jobs().await;
    assert!(
        timeout(Duration::from_millis(300), updates.next())
            .await
            .is_err(),
        "an unchanged list woke the subscribers"
    );

    store
        .add_print_job(Some("team"), None, "2026-12-19 10:00:00")
        .await
        .unwrap();
    tracker.publish_print_jobs().await;
    let second = timeout(Duration::from_secs(3), updates.next())
        .await
        .expect("no update for the new print job")
        .unwrap();
    assert_eq!(second.print_jobs.unwrap().len(), 1);
}
