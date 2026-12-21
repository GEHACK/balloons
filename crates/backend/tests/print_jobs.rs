mod common;

use bode_backend::print_jobs::{self, Submission};
use bode_backend::tracker::Tracker;
use common::fresh_store;
use sqlx::{Row, SqlitePool, sqlite::SqliteConnectOptions};

#[test]
fn the_answer_holds_the_scan_code_or_an_empty_one() {
    let json = |id| serde_json::to_string(&print_jobs::answer(id)).unwrap();
    assert_eq!(json(Some(3)), r#"{"print_job_id":"P3"}"#);
    assert_eq!(json(None), r#"{"print_job_id":""}"#);
}

fn submission(team: Option<&str>, ip: Option<&str>) -> Submission {
    Submission {
        team_name: team.map(str::to_string),
        ip: ip.map(str::to_string),
    }
}

#[test]
fn reads_what_cuproxy_sends() {
    // A second print from the same machine: cuproxy also sends its own keys
    // and what earlier hooks answered, including our previous code.
    let body = br#"{"requesting_ip":"10.1.2.3","name":"Team Rocket","print_job_id":"P4",
        "webhook_name":"printjob","webhook_method":"POST","webhook_url":"http://x/api/print-jobs"}"#;

    let job = Submission::parse(body, Some("10.1.2.3"));

    assert_eq!(job, submission(Some("Team Rocket"), Some("10.1.2.3")));
}

#[test]
fn invalid_json_still_registers_the_machine() {
    // cuproxy doesn't escape backslashes.
    let body = br#"{"requesting_ip":"10.1.2.3","name":"Back\slash"}"#;

    let job = Submission::parse(body, Some("10.1.2.3"));

    assert_eq!(job, submission(None, Some("10.1.2.3")));
}

#[test]
fn falls_back_to_the_first_forwarded_address() {
    let job = Submission::parse(b"", Some(" 10.1.2.3 , 10.0.0.1"));

    assert_eq!(job, submission(None, Some("10.1.2.3")));
}

#[test]
fn ignores_empty_and_non_text_fields() {
    let body = br#"{"name":"  ","requesting_ip":["10.1.2.3"]}"#;

    assert_eq!(Submission::parse(body, None), submission(None, None));
}

#[test]
fn takes_numbers_as_text() {
    let body = br#"{"name":42}"#;

    assert_eq!(Submission::parse(body, None), submission(Some("42"), None));
}

#[test]
fn takes_booleans_as_text() {
    let body = br#"{"name":true}"#;

    assert_eq!(
        Submission::parse(body, None),
        submission(Some("true"), None)
    );
}

#[tokio::test]
async fn register_publishes_the_job() {
    let (store, _dir) = fresh_store().await;
    let tracker = Tracker::new(store.clone());

    let first = print_jobs::register(&store, &tracker, submission(Some("A"), None))
        .await
        .unwrap()
        .unwrap();
    let second = print_jobs::register(&store, &tracker, submission(None, Some("10.1.2.3")))
        .await
        .unwrap()
        .unwrap();

    assert_eq!(second, first + 1);
    let jobs = tracker.snapshot().print_jobs.unwrap();
    assert_eq!(jobs.len(), 2);
    assert_eq!(jobs[0].team_name.as_deref(), Some("A"));
    assert_eq!(jobs[1].ip.as_deref(), Some("10.1.2.3"));
    assert!(!jobs[0].done);
}

/// `YYYY-MM-DD HH:MM:SS`, checked by position; the clock itself is not compared.
fn is_stored_time(text: &str) -> bool {
    text.len() == 19
        && text.chars().enumerate().all(|(i, c)| match i {
            4 | 7 => c == '-',
            10 => c == ' ',
            13 | 16 => c == ':',
            _ => c.is_ascii_digit(),
        })
}

#[tokio::test]
async fn the_receive_time_is_stored_as_text_and_shown_as_hours_and_minutes() {
    let (store, dir) = fresh_store().await;
    let tracker = Tracker::new(store.clone());
    print_jobs::register(&store, &tracker, submission(Some("A"), None))
        .await
        .unwrap();

    let shown = &tracker.snapshot().print_jobs.unwrap()[0].received_at;
    assert!(
        shown.len() == 5
            && shown.chars().enumerate().all(|(i, c)| if i == 2 {
                c == ':'
            } else {
                c.is_ascii_digit()
            }),
        "shown time {shown:?} is not HH:MM"
    );
    let options = SqliteConnectOptions::new().filename(dir.path().join("db.db"));
    let pool = SqlitePool::connect_with(options).await.unwrap();
    let stored: String = sqlx::query("SELECT received_at FROM print_jobs")
        .fetch_one(&pool)
        .await
        .unwrap()
        .get(0);
    assert!(is_stored_time(&stored), "stored time {stored:?}");
    assert_eq!(&stored[11..16], shown);
}

#[tokio::test]
async fn deliver_and_undo() {
    let (store, _dir) = fresh_store().await;
    let tracker = Tracker::new(store.clone());
    let id = print_jobs::register(&store, &tracker, Submission::default())
        .await
        .unwrap()
        .unwrap();
    let done = || tracker.snapshot().print_jobs.unwrap()[0].done;

    print_jobs::set_delivered(&store, &tracker, id, true)
        .await
        .unwrap();
    assert!(done());

    print_jobs::set_delivered(&store, &tracker, id, false)
        .await
        .unwrap();
    assert!(!done());
}

#[tokio::test]
async fn turned_off_registers_nothing_and_hides_the_list() {
    let (store, _dir) = fresh_store().await;
    let tracker = Tracker::new(store.clone());
    print_jobs::register(&store, &tracker, submission(Some("A"), None))
        .await
        .unwrap();

    print_jobs::set_enabled(&store, &tracker, false)
        .await
        .unwrap();
    let id = print_jobs::register(&store, &tracker, submission(Some("B"), None))
        .await
        .unwrap();

    assert_eq!(id, None);
    assert_eq!(tracker.snapshot().print_jobs, None);
}

#[tokio::test]
async fn turning_on_again_shows_the_earlier_jobs() {
    let (store, _dir) = fresh_store().await;
    let tracker = Tracker::new(store.clone());
    print_jobs::register(&store, &tracker, submission(Some("A"), None))
        .await
        .unwrap();
    print_jobs::set_enabled(&store, &tracker, false)
        .await
        .unwrap();

    print_jobs::set_enabled(&store, &tracker, true)
        .await
        .unwrap();

    let jobs = tracker.snapshot().print_jobs.unwrap();
    assert_eq!(jobs.len(), 1);
    assert_eq!(jobs[0].team_name.as_deref(), Some("A"));
}

#[tokio::test]
async fn delivering_an_unknown_job_fails() {
    let (store, _dir) = fresh_store().await;
    let tracker = Tracker::new(store.clone());

    let error = print_jobs::set_delivered(&store, &tracker, 7, true)
        .await
        .unwrap_err();

    assert_eq!(error.to_string(), "there is no print job P7");
}
