//! What the tracker adds on top of a DOMjudge refresh: the ticket overlay
//! (printing, printed, failed), the set of balloons that were held back, and
//! "new contest".

mod common;

use bode_backend::{printing::Printing, store::Store, tracker::Tracker};
use bode_core::{
    balloon::Ticket,
    settings::{GroupFilters, PrinterSettings},
    snapshot::{DomjudgeStatus, Snapshot},
};
use common::{FakeBalloon, FakeDomjudge, config, fresh_store};
use std::{
    collections::HashSet,
    sync::{Arc, Mutex},
    time::Duration,
};
use tokio::{
    io::AsyncReadExt,
    net::TcpListener,
    time::{sleep, timeout},
};
use tokio_stream::StreamExt;

type Received = Arc<Mutex<Vec<Vec<u8>>>>;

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

fn ticket_of(snapshot: &Snapshot, id: u32) -> Ticket {
    snapshot
        .balloons
        .iter()
        .find(|b| b.id == id)
        .unwrap_or_else(|| panic!("balloon {id} not in the snapshot"))
        .ticket
        .clone()
}

fn spawn_tracker(store: &Store) -> Arc<Tracker> {
    let tracker = Arc::new(Tracker::new(store.clone()));
    let runner = tracker.clone();
    tokio::spawn(async move { runner.run().await });
    tracker
}

#[tokio::test(flavor = "multi_thread")]
async fn the_snapshot_shows_a_ticket_printing_then_how_it_ended() {
    let (store, _dir) = fresh_store().await;
    let fake = FakeDomjudge::start().await;
    fake.balloon(FakeBalloon::new(1, "t1").age(0))
        .balloon(FakeBalloon::new(2, "t2").age(0))
        .team("t1", &[])
        .team("t2", &[])
        .default_body("[]");
    store
        .set_domjudge_config(&config(fake.url()))
        .await
        .unwrap();
    // Balloon 2 was printed before Bode started: the first refresh shows it.
    store
        .record_printed(2, "2026-12-19 10:05:00")
        .await
        .unwrap();
    let tracker = spawn_tracker(&store);

    wait_for("the first refresh", || async {
        tracker.snapshot().balloons.len() == 2
    })
    .await;
    let snapshot = tracker.snapshot();
    assert_eq!(ticket_of(&snapshot, 1), Ticket::NotPrinted);
    assert_eq!(ticket_of(&snapshot, 2), Ticket::Printed("10:05".into()));

    let mut updates = tracker.updates();
    updates.next().await.unwrap();

    // Printing is published to subscribers, and only one print can hold it.
    assert!(tracker.start_printing(1));
    let published = timeout(Duration::from_secs(2), updates.next())
        .await
        .expect("start_printing published nothing")
        .unwrap();
    assert_eq!(ticket_of(&published, 1), Ticket::Printing);
    assert!(!tracker.start_printing(1), "second start while printing");
    assert!(!tracker.start_printing(99), "balloon not in the list");

    // Refreshes keep showing Printing over the stored state, and keep the
    // stored state of the others.
    refresh_a_few_times(&tracker).await;
    let snapshot = tracker.snapshot();
    assert_eq!(ticket_of(&snapshot, 1), Ticket::Printing);
    assert_eq!(ticket_of(&snapshot, 2), Ticket::Printed("10:05".into()));

    // A failed print shows its error right away, and frees the balloon.
    store.record_failed(1, "boom").await.unwrap();
    tracker.finish_printing(1).await;
    assert_eq!(
        ticket_of(&tracker.snapshot(), 1),
        Ticket::Failed("boom".into())
    );
    assert!(tracker.start_printing(1), "start after finish");
    store
        .record_printed(1, "2026-12-19 10:06:00")
        .await
        .unwrap();
    tracker.finish_printing(1).await;
    assert_eq!(
        ticket_of(&tracker.snapshot(), 1),
        Ticket::Printed("10:06".into())
    );

    // The stored state survives later refreshes.
    refresh_a_few_times(&tracker).await;
    let snapshot = tracker.snapshot();
    assert_eq!(ticket_of(&snapshot, 1), Ticket::Printed("10:06".into()));
    assert_eq!(ticket_of(&snapshot, 2), Ticket::Printed("10:05".into()));

    // Nothing changed, so nobody is woken.
    while timeout(Duration::from_millis(100), updates.next())
        .await
        .is_ok()
    {}
    tracker.finish_printing(1).await;
    assert!(
        timeout(Duration::from_millis(300), updates.next())
            .await
            .is_err(),
        "an unchanged ticket woke the subscribers"
    );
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

/// Problem `p`: t3 submitted first and isn't judged, t1 and t2 solved it.
const T3_BEFORE_T1_AND_T2: &str = r#"[{"id":"s0","team_id":"t3","problem_id":"p","time":"2026-12-19T09:58:00.000+01:00"},
    {"id":"s1","team_id":"t1","problem_id":"p","time":"2026-12-19T10:00:00.000+01:00"},
    {"id":"s2","team_id":"t2","problem_id":"p","time":"2026-12-19T10:01:00.000+01:00"}]"#;

#[tokio::test(flavor = "multi_thread")]
async fn balloons_held_for_the_first_solve_all_print_when_released_however_old() {
    let (store, _dir) = fresh_store().await;
    let fake = FakeDomjudge::start().await;
    // Both submitted an hour ago: far outside the auto-print window.
    fake.balloon(FakeBalloon::new(1, "t1").age(3600))
        .balloon(FakeBalloon::new(2, "t2").age(3600))
        .team("t1", &[])
        .team("t2", &[])
        .team("t3", &[])
        .submissions(T3_BEFORE_T1_AND_T2)
        .judgements(
            r#"[{"submission_id":"s1","judgement_type_id":"AC"},
            {"submission_id":"s2","judgement_type_id":"AC"}]"#,
        )
        .default_body("[]");
    store
        .set_domjudge_config(&config(fake.url()))
        .await
        .unwrap();
    let (address, received) = fake_printer().await;
    let settings = PrinterSettings {
        address,
        width_dots: 384,
        auto_print: true,
    };
    store.set_printer_settings(&settings, &[]).await.unwrap();
    let tracker = spawn_tracker(&store);
    let (printing, queue) = Printing::new(store.clone(), tracker.clone());
    tokio::spawn(Arc::new(printing).run(queue));

    wait_for("both balloons to be held", || async {
        tracker.held() == HashSet::from([1, 2])
    })
    .await;
    assert!(tracker.snapshot().balloons.is_empty(), "held shown");

    // t3's submission is judged wrong: t1 has the first solve, t2 is only
    // released, and prints because it was held.
    fake.judgements(
        r#"[{"submission_id":"s0","judgement_type_id":"WA"},
        {"submission_id":"s1","judgement_type_id":"AC"},
        {"submission_id":"s2","judgement_type_id":"AC"}]"#,
    );
    tracker.trigger_refresh();
    wait_for("both released balloons to be printed", || async {
        let tickets = store.tickets().await.unwrap();
        [1, 2]
            .iter()
            .all(|id| matches!(tickets.get(id), Some(Ticket::Printed(_))))
    })
    .await;
    assert_eq!(received.lock().unwrap().len(), 2, "one ticket each");
    let snapshot = tracker.snapshot();
    assert!(
        snapshot
            .balloons
            .iter()
            .find(|b| b.id == 1)
            .unwrap()
            .first_solve
    );
    assert!(
        !snapshot
            .balloons
            .iter()
            .find(|b| b.id == 2)
            .unwrap()
            .first_solve
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn a_new_contest_forgets_tickets_print_jobs_first_solves_and_held_balloons() {
    let (store, _dir) = fresh_store().await;
    let fake = FakeDomjudge::start().await;
    fake.balloon(FakeBalloon::new(1, "t1").age(3600))
        .team("t1", &[])
        .team("t3", &[])
        .submissions(
            r#"[{"id":"s0","team_id":"t3","problem_id":"p","time":"2026-12-19T09:59:00.000+01:00"},
            {"id":"s1","team_id":"t1","problem_id":"p","time":"2026-12-19T10:00:00.000+01:00"}]"#,
        )
        .judgements(r#"[{"submission_id":"s1","judgement_type_id":"AC"}]"#)
        .default_body("[]");
    store
        .set_domjudge_config(&config(fake.url()))
        .await
        .unwrap();
    let tracker = spawn_tracker(&store);
    wait_for("balloon 1 to be held", || async {
        tracker.held() == HashSet::from([1])
    })
    .await;

    // From here DOMjudge is gone: a refresh can't record anything new, so what
    // is left in the store after "new contest" is what it failed to clear.
    let unreachable = config("http://127.0.0.1:1");
    store.set_domjudge_config(&unreachable).await.unwrap();
    wait_for("the refresh that can't connect", || async {
        tracker.trigger_refresh();
        matches!(tracker.snapshot().status, DomjudgeStatus::Error(_))
    })
    .await;
    store.set_print_jobs_enabled(true).await.unwrap();
    store
        .add_print_job(Some("team"), None, "2026-12-19 10:00:00")
        .await
        .unwrap();
    store
        .record_printed(1, "2026-12-19 10:00:00")
        .await
        .unwrap();
    store
        .record_first_solves(
            &[("p".to_string(), "t1".to_string())],
            &GroupFilters::default(),
            &unreachable,
        )
        .await
        .unwrap();
    wait_for("the print job to be published", || async {
        tracker.trigger_refresh();
        tracker
            .snapshot()
            .print_jobs
            .is_some_and(|jobs| jobs.len() == 1)
    })
    .await;
    assert_eq!(store.first_solves().await.unwrap().len(), 1);

    tracker.start_new_contest().await.unwrap();

    assert!(store.tickets().await.unwrap().is_empty(), "tickets");
    assert!(store.print_jobs().await.unwrap().is_empty(), "print jobs");
    assert!(
        store.first_solves().await.unwrap().is_empty(),
        "first solves"
    );
    assert!(tracker.held().is_empty(), "held balloons");
    wait_for("the print jobs to be published empty", || async {
        tracker.snapshot().print_jobs == Some(Vec::new())
    })
    .await;
}
