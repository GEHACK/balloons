//! Automatic printing from end to end: a fake DOMjudge, the running tracker and
//! print queue, and a fake printer that records what it is sent.

mod common;

use bode_backend::{domjudge::Config, printing::Printing, store::Store, tracker::Tracker};
use bode_core::{balloon::Ticket, settings::PrinterSettings};
use common::fresh_store;
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tempfile::TempDir;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;
use tokio::time::{sleep, timeout};

type Received = Arc<Mutex<Vec<Vec<u8>>>>;
type Judgements = Arc<Mutex<&'static str>>;

fn judgements(json: &'static str) -> Judgements {
    Arc::new(Mutex::new(json))
}

/// A fake DOMjudge with one balloon of team `t1`, submitted `age` seconds ago.
/// The test can change the judgements while it runs.
async fn fake_domjudge(
    done: bool,
    age: u64,
    submissions: &'static str,
    judgements: Judgements,
) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}", listener.local_addr().unwrap());
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap()
        .as_secs()
        - age;
    tokio::spawn(async move {
        while let Ok((mut socket, _)) = listener.accept().await {
            let mut request = [0; 4096];
            let n = socket.read(&mut request).await.unwrap_or(0);
            let head = String::from_utf8_lossy(&request[..n]);
            let path = head.split_whitespace().nth(1).unwrap_or("");
            let body = match path.rsplit('/').next().unwrap_or("") {
                "balloons" => format!(
                    r##"[{{"balloonid":1,"time":"{now}.5","contestproblem":{{"id":"p","label":"A","rgb":"#ff0000"}},"team":"t1: Team","teamid":"t1","location":null,"done":{done}}}]"##
                ),
                "teams" => r#"[{"id":"t1","group_ids":[]}]"#.to_string(),
                "state" => r#"{"frozen":null,"thawed":null}"#.to_string(),
                "submissions" => submissions.to_string(),
                "judgements" => judgements.lock().unwrap().to_string(),
                _ => "[]".to_string(),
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

/// Bode with automatic printing on, tracker and print queue running.
async fn run_bode(
    done: bool,
    age: u64,
    submissions: &'static str,
    judgements: Judgements,
) -> (Store, TempDir, Arc<Tracker>, Received) {
    let (store, dir) = fresh_store().await;
    store
        .set_domjudge_config(&Config {
            base_url: fake_domjudge(done, age, submissions, judgements).await,
            user: "balloon".to_string(),
            password: "secret".to_string(),
            contest_id: "demo".to_string(),
        })
        .await
        .unwrap();
    let (address, received) = fake_printer().await;
    let settings = PrinterSettings {
        address,
        width_dots: 384,
        auto_print: true,
    };
    store.set_printer_settings(&settings, &[]).await.unwrap();

    let tracker = Arc::new(Tracker::new(store.clone()));
    let runner = tracker.clone();
    tokio::spawn(async move { runner.run().await });
    let (printing, queue) = Printing::new(store.clone(), tracker.clone());
    tokio::spawn(Arc::new(printing).run(queue));
    (store, dir, tracker, received)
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
    let (store, _dir, tracker, received) = run_bode(false, 0, "[]", judgements("[]")).await;

    wait_for("the ticket to be printed", || async {
        matches!(
            store.tickets().await.unwrap().get(&1),
            Some(Ticket::Printed(_))
        )
    })
    .await;
    refresh_a_few_times(&tracker).await;

    let received = received.lock().unwrap();
    assert_eq!(received.len(), 1, "one ticket, not one per refresh");
    assert!(received[0].windows(3).any(|w| w == b"\x1dv0"), "no image");
}

/// Team t3 submitted before t1 and isn't judged yet.
const T1_AFTER_T3: &str = r#"[{"id":"s0","team_id":"t3","problem_id":"p","time":"2026-12-19T09:59:00.000+01:00"},
    {"id":"s1","team_id":"t1","problem_id":"p","time":"2026-12-19T10:00:00.000+01:00"}]"#;

#[tokio::test(flavor = "multi_thread")]
async fn a_balloon_held_for_the_first_solve_prints_when_released_however_old() {
    let verdicts = judgements(r#"[{"submission_id":"s1","judgement_type_id":"AC"}]"#);
    // Submitted an hour ago: far outside the five minutes of the window.
    let (store, _dir, tracker, received) =
        run_bode(false, 3600, T1_AFTER_T3, verdicts.clone()).await;

    refresh_a_few_times(&tracker).await;
    assert!(received.lock().unwrap().is_empty(), "printed while held");
    assert!(store.tickets().await.unwrap().is_empty(), "seen while held");

    // t3's submission is judged wrong: t1's is the first solve.
    *verdicts.lock().unwrap() = r#"[{"submission_id":"s0","judgement_type_id":"WA"},
        {"submission_id":"s1","judgement_type_id":"AC"}]"#;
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
    let (store, _dir, tracker, received) = run_bode(true, 0, "[]", judgements("[]")).await;

    // Seen means the auto-printer has looked at it and decided.
    wait_for("the balloon to be seen", || async {
        store.tickets().await.unwrap().contains_key(&1)
    })
    .await;
    refresh_a_few_times(&tracker).await;

    assert!(received.lock().unwrap().is_empty());
}
