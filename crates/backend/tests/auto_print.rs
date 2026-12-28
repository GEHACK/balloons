//! Automatic printing from end to end: a fake DOMjudge, the running tracker and
//! print queue, and a fake printer that records what it is sent.

mod common;

use bode_backend::{printing::Printing, store::Store, tracker::Tracker};
use bode_core::{balloon::Ticket, settings::PrinterSettings, snapshot::DomjudgeStatus};
use common::{FakeBalloon, FakeDomjudge, config, fresh_store};
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tempfile::TempDir;
use tokio::io::AsyncReadExt;
use tokio::net::TcpListener;
use tokio::time::{sleep, timeout};

type Received = Arc<Mutex<Vec<Vec<u8>>>>;

/// A fake DOMjudge with one balloon of team `t1`, submitted `age` seconds ago.
/// The test can change the judgements while it runs.
async fn fake_domjudge(done: bool, age: u64, submissions: &str, judgements: &str) -> FakeDomjudge {
    let fake = FakeDomjudge::start().await;
    fake.balloon(FakeBalloon::new(1, "t1").age(age).done(done))
        .team("t1", &[])
        .submissions(submissions)
        .judgements(judgements)
        .default_body("[]");
    fake
}

/// A fake printer: its address, and the bytes of every connection it got.
async fn fake_printer() -> (String, Received) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap().to_string();
    let received = Received::default();
    let sink = received.clone();
    tokio::spawn(async move {
        while let Ok((mut socket, _)) = listener.accept().await {
            let sink = sink.clone();
            tokio::spawn(async move {
                let mut bytes = Vec::new();
                let _ = socket.read_to_end(&mut bytes).await;
                sink.lock().unwrap().push(bytes);
            });
        }
    });
    (address, received)
}

/// Bode with automatic printing on or off, tracker and print queue running.
async fn run_bode(
    done: bool,
    age: u64,
    submissions: &str,
    judgements: &str,
    auto_print: bool,
) -> (Store, TempDir, Arc<Tracker>, Received, FakeDomjudge) {
    let (store, dir) = fresh_store().await;
    let fake = fake_domjudge(done, age, submissions, judgements).await;
    store
        .set_domjudge_config(&config(fake.url()))
        .await
        .unwrap();
    let (address, received) = fake_printer().await;
    let settings = PrinterSettings {
        address,
        width_dots: 384,
        auto_print,
    };
    store.set_printer_settings(&settings, &[]).await.unwrap();

    let tracker = Arc::new(Tracker::new(store.clone()));
    let runner = tracker.clone();
    tokio::spawn(async move { runner.run().await });
    let (printing, queue) = Printing::new(store.clone(), tracker.clone());
    tokio::spawn(Arc::new(printing).run(queue));
    (store, dir, tracker, received, fake)
}

async fn wait_for<F: Future<Output = bool>>(what: &str, mut check: impl FnMut() -> F) {
    let waiting = async {
        while !check().await {
            sleep(Duration::from_millis(50)).await;
        }
    };
    timeout(Duration::from_secs(20), waiting)
        .await
        .unwrap_or_else(|_| panic!("timed out waiting for {what}"));
}

/// Lets several refreshes go by.
async fn refresh_a_few_times(tracker: &Tracker) {
    for _ in 0..3 {
        tracker.trigger_refresh();
        sleep(Duration::from_millis(600)).await;
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn a_new_recent_balloon_prints_once() {
    let (store, _dir, tracker, received, _fake) = run_bode(false, 0, "[]", "[]", true).await;

    wait_for("the ticket to be printed", || async {
        matches!(
            store.tickets().await.unwrap().get(&1),
            Some(Ticket::Printed(_))
        )
    })
    .await;
    refresh_a_few_times(&tracker).await;

    {
        let received = received.lock().unwrap();
        assert_eq!(received.len(), 1, "one ticket, not one per refresh");
        assert!(received[0].windows(3).any(|w| w == b"\x1dv0"), "no image");
    }

    // The store keeps `YYYY-MM-DD HH:MM:SS` and shows `HH:MM`.
    let Some(Ticket::Printed(at)) = store.tickets().await.unwrap().remove(&1) else {
        panic!("not printed any more");
    };
    let digits: Vec<bool> = at.chars().map(|c| c.is_ascii_digit()).collect();
    assert_eq!(digits, [true, true, false, true, true], "{at:?}");
    assert_eq!(&at[2..3], ":", "{at:?}");
}

/// Team t3 submitted before t1 and isn't judged yet.
const T1_AFTER_T3: &str = r#"[{"id":"s0","team_id":"t3","problem_id":"p","time":"2026-12-19T09:59:00.000+01:00"},
    {"id":"s1","team_id":"t1","problem_id":"p","time":"2026-12-19T10:00:00.000+01:00"}]"#;

#[tokio::test(flavor = "multi_thread")]
async fn a_balloon_held_for_the_first_solve_prints_when_released_however_old() {
    // Submitted an hour ago: far outside the five minutes of the window.
    let (store, _dir, tracker, received, fake) = run_bode(
        false,
        3600,
        T1_AFTER_T3,
        r#"[{"submission_id":"s1","judgement_type_id":"AC"}]"#,
        true,
    )
    .await;

    refresh_a_few_times(&tracker).await;
    assert!(received.lock().unwrap().is_empty(), "printed while held");
    assert!(store.tickets().await.unwrap().is_empty(), "seen while held");

    // t3's submission is judged wrong: t1's is the first solve.
    fake.judgements(
        r#"[{"submission_id":"s0","judgement_type_id":"WA"},
        {"submission_id":"s1","judgement_type_id":"AC"}]"#,
    );
    tracker.trigger_refresh();
    wait_for("the released balloon to be printed", || async {
        matches!(
            store.tickets().await.unwrap().get(&1),
            Some(Ticket::Printed(_))
        )
    })
    .await;
}

#[tokio::test(flavor = "multi_thread")]
async fn a_delivered_balloon_prints_nothing() {
    let (store, _dir, tracker, received, _fake) = run_bode(true, 0, "[]", "[]", true).await;

    // Seen means the auto-printer has looked at it and decided.
    wait_for("the balloon to be seen", || async {
        store.tickets().await.unwrap().contains_key(&1)
    })
    .await;
    refresh_a_few_times(&tracker).await;

    assert!(received.lock().unwrap().is_empty());
}

#[tokio::test(flavor = "multi_thread")]
async fn an_old_balloon_that_is_neither_held_nor_the_first_solve_is_not_printed() {
    // Submitted an hour ago, and team t2 solved the problem before it: not
    // held, not the first solve, outside the five minutes.
    let (store, _dir, tracker, received, _fake) = run_bode(
        false,
        3600,
        r#"[{"id":"s0","team_id":"t2","problem_id":"p","time":"2026-12-19T09:59:00.000+01:00"},
        {"id":"s1","team_id":"t1","problem_id":"p","time":"2026-12-19T10:00:00.000+01:00"}]"#,
        r#"[{"submission_id":"s0","judgement_type_id":"AC"},
        {"submission_id":"s1","judgement_type_id":"AC"}]"#,
        true,
    )
    .await;

    // Seen means the auto-printer has looked at it and decided.
    wait_for("the balloon to be seen", || async {
        store.tickets().await.unwrap().contains_key(&1)
    })
    .await;
    refresh_a_few_times(&tracker).await;

    assert!(received.lock().unwrap().is_empty());
    assert_eq!(store.tickets().await.unwrap()[&1], Ticket::NotPrinted);
}

#[tokio::test(flavor = "multi_thread")]
async fn with_automatic_printing_off_nothing_prints_and_nothing_is_seen() {
    let (store, _dir, tracker, received, _fake) = run_bode(false, 0, "[]", "[]", false).await;

    wait_for("the balloon to show up", || async {
        !tracker.snapshot().balloons.is_empty()
    })
    .await;
    refresh_a_few_times(&tracker).await;

    assert!(received.lock().unwrap().is_empty());
    assert!(store.tickets().await.unwrap().is_empty(), "seen while off");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_new_contest_prints_reused_ids_and_nothing_twice() {
    let (store, _dir, tracker, received, fake) = run_bode(false, 0, "[]", "[]", true).await;
    wait_for("the ticket to be printed", || async {
        matches!(
            store.tickets().await.unwrap().get(&1),
            Some(Ticket::Printed(_))
        )
    })
    .await;
    refresh_a_few_times(&tracker).await;

    // Clicked while the old contest is still connected.
    tracker.start_new_contest().await.unwrap();
    refresh_a_few_times(&tracker).await;
    assert_eq!(received.lock().unwrap().len(), 1, "printed again");

    // The same id with another submit time: the next contest's balloon.
    fake.balloon(FakeBalloon::new(1, "t1").age(60));
    tracker.trigger_refresh();
    wait_for("the reused id to be printed", || async {
        received.lock().unwrap().len() == 2
    })
    .await;
}

#[tokio::test(flavor = "multi_thread")]
async fn a_manually_printed_ticket_knows_its_submit_time() {
    let (store, _dir, tracker, _received, _fake) = run_bode(false, 0, "[]", "[]", false).await;
    wait_for("the balloon to show up", || async {
        !tracker.snapshot().balloons.is_empty()
    })
    .await;
    // DOMjudge goes down: no refresh can fill in the time afterwards.
    store
        .set_domjudge_config(&config("http://127.0.0.1:1"))
        .await
        .unwrap();
    tracker.trigger_refresh();
    wait_for("the refresh that can't connect", || async {
        matches!(tracker.snapshot().status, DomjudgeStatus::Error(_))
    })
    .await;

    // Our own queue, to print as the Print button does.
    let (printing, _) = Printing::new(store.clone(), tracker.clone());
    let (queue, receiver) = tokio::sync::mpsc::unbounded_channel();
    let running = tokio::spawn(Arc::new(printing).run(receiver));
    queue.send(1).unwrap();
    wait_for("the ticket to be printed", || async {
        matches!(
            store.tickets().await.unwrap().get(&1),
            Some(Ticket::Printed(_))
        )
    })
    .await;

    // Another contest's balloon with the same id.
    store
        .forget_other_contest(&HashMap::from([(1, 1.0)]))
        .await
        .unwrap();
    assert!(!store.tickets().await.unwrap().contains_key(&1));
    // Before `queue` drops, which `run` takes for impossible.
    running.abort();
}
