//! A failing read or an unreachable DOMjudge keeps what is on screen.

mod common;

use bode_backend::{store::Store, tracker::Tracker};
use bode_core::snapshot::{DomjudgeStatus, Snapshot};
use common::{FakeBalloon, FakeDomjudge, config, fresh_store};
use sqlx::{SqlitePool, sqlite::SqliteConnectOptions};
use std::{sync::Arc, time::Duration};
use tempfile::TempDir;
use tokio::time::timeout;
use tokio_stream::{StreamExt, wrappers::WatchStream};

/// A tracker on a fake DOMjudge with balloon 1 and one stored print job,
/// already refreshed, with `run` spawned.
async fn running_tracker() -> (Arc<Tracker>, Store, TempDir, FakeDomjudge) {
    let (store, dir) = fresh_store().await;
    let fake = FakeDomjudge::start().await;
    fake.balloon(FakeBalloon::new(1, "t1"))
        .team("t1", &["part"]);
    store
        .set_domjudge_config(&config(fake.url()))
        .await
        .unwrap();
    store
        .add_print_job(Some("Team A"), None, "2026-12-19 10:00:00")
        .await
        .unwrap();
    let tracker = Arc::new(Tracker::new(store.clone()));
    let runner = Arc::clone(&tracker);
    tokio::spawn(async move { runner.run().await });
    let first = wait_for(tracker.updates(), |s| {
        s.status == DomjudgeStatus::Ok && s.print_jobs.is_some()
    })
    .await;
    assert_eq!(first.balloons.len(), 1);
    assert_eq!(first.print_jobs.unwrap().len(), 1);
    (tracker, store, dir, fake)
}

async fn wait_for(
    mut updates: WatchStream<Snapshot>,
    done: impl Fn(&Snapshot) -> bool,
) -> Snapshot {
    let found = async {
        while let Some(snapshot) = updates.next().await {
            if done(&snapshot) {
                return snapshot;
            }
        }
        unreachable!("the tracker keeps the channel open")
    };
    timeout(Duration::from_secs(10), found)
        .await
        .expect("no matching snapshot within 10 seconds")
}

/// Makes every read of the print jobs fail, through a second connection.
async fn drop_print_jobs_table(dir: &TempDir) {
    let opts = SqliteConnectOptions::new().filename(dir.path().join("db.db"));
    let pool = SqlitePool::connect_with(opts).await.unwrap();
    sqlx::query("DROP TABLE print_jobs")
        .execute(&pool)
        .await
        .unwrap();
}

#[tokio::test]
async fn a_failing_print_job_read_keeps_the_shown_print_jobs_during_a_refresh() {
    let (tracker, _store, dir, fake) = running_tracker().await;
    drop_print_jobs_table(&dir).await;

    // Balloon 2 only shows up in a refresh that ran after the drop.
    fake.balloon(FakeBalloon::new(2, "t1"));
    tracker.trigger_refresh();
    let refreshed = wait_for(tracker.updates(), |s| s.balloons.len() == 2).await;

    assert_eq!(refreshed.status, DomjudgeStatus::Ok);
    let jobs = refreshed.print_jobs.expect("print jobs were blanked");
    assert_eq!(jobs.len(), 1);
    assert_eq!(jobs[0].team_name.as_deref(), Some("Team A"));
}

#[tokio::test]
async fn publishing_print_jobs_that_cannot_be_read_changes_nothing() {
    let (store, dir) = fresh_store().await;
    let tracker = Tracker::new(store.clone());
    store
        .add_print_job(Some("Team A"), None, "2026-12-19 10:00:00")
        .await
        .unwrap();
    tracker.publish_print_jobs().await;
    let before = tracker.snapshot();
    assert_eq!(before.print_jobs.as_ref().map(Vec::len), Some(1));
    drop_print_jobs_table(&dir).await;

    let mut updates = tracker.updates();
    updates.next().await.unwrap(); // the current snapshot
    tracker.publish_print_jobs().await;

    assert_eq!(tracker.snapshot(), before);
    assert!(
        timeout(Duration::from_millis(300), updates.next())
            .await
            .is_err(),
        "subscribers woke for an unchanged snapshot"
    );
}

#[tokio::test]
async fn an_unreachable_domjudge_keeps_the_balloons_and_shows_the_error() {
    let (tracker, store, _dir, _fake) = running_tracker().await;

    store
        .set_domjudge_config(&config("http://127.0.0.1:1"))
        .await
        .unwrap();
    tracker.trigger_refresh();
    let failed = wait_for(tracker.updates(), |s| {
        matches!(s.status, DomjudgeStatus::Error(_))
    })
    .await;

    assert_eq!(failed.balloons.len(), 1);
    assert_eq!(failed.balloons[0].id, 1);
    assert_eq!(failed.print_jobs.map(|jobs| jobs.len()), Some(1));
}
