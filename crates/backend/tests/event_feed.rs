//! The event feed against a fake DOMjudge that streams a chunked response: an
//! event refreshes the tracker at once, a keep-alive only checks the
//! connection, and failed connects back off. Real time, since `follow` sleeps.

mod common;

use bode_backend::{event_feed, store::Store, tracker::Tracker};
use common::{config, fresh_store};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};
use std::time::Duration;
use tempfile::TempDir;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;
use tokio::sync::broadcast;
use tokio::time::{Instant, sleep};

/// A DOMjudge with a streaming event feed (or one that answers 500) and `[]`
/// for every other path. Counts feed connections and `/balloons` requests.
struct FakeFeed {
    url: String,
    feeds: Arc<AtomicUsize>,
    balloons: Arc<AtomicUsize>,
    lines: broadcast::Sender<&'static str>,
}

impl FakeFeed {
    async fn start(fail: bool) -> Self {
        let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
        let url = format!("http://{}", listener.local_addr().unwrap());
        let (lines, _) = broadcast::channel::<&'static str>(8);
        let feeds = Arc::new(AtomicUsize::new(0));
        let balloons = Arc::new(AtomicUsize::new(0));
        let (sender, counted_feeds, counted_balloons) =
            (lines.clone(), feeds.clone(), balloons.clone());
        tokio::spawn(async move {
            while let Ok((mut socket, _)) = listener.accept().await {
                let mut lines = sender.subscribe();
                let (feeds, balloons) = (counted_feeds.clone(), counted_balloons.clone());
                tokio::spawn(async move {
                    let mut head = [0; 4096];
                    let n = socket.read(&mut head).await.unwrap_or(0);
                    let head = String::from_utf8_lossy(&head[..n]);
                    let path = head.split_whitespace().nth(1).unwrap_or("");
                    if !path.contains("event-feed") {
                        if path.ends_with("/balloons") {
                            balloons.fetch_add(1, SeqCst);
                        }
                        let _ = socket
                            .write_all(b"HTTP/1.1 200 OK\r\ncontent-length: 2\r\nconnection: close\r\n\r\n[]")
                            .await;
                        return;
                    }
                    feeds.fetch_add(1, SeqCst);
                    if fail {
                        let _ = socket
                            .write_all(b"HTTP/1.1 500 Internal Server Error\r\ncontent-length: 0\r\nconnection: close\r\n\r\n")
                            .await;
                        return;
                    }
                    let _ = socket
                        .write_all(b"HTTP/1.1 200 OK\r\ntransfer-encoding: chunked\r\n\r\n")
                        .await;
                    while let Ok(line) = lines.recv().await {
                        let chunk = format!("{:x}\r\n{line}\r\n", line.len());
                        if socket.write_all(chunk.as_bytes()).await.is_err() {
                            break;
                        }
                    }
                });
            }
        });
        FakeFeed {
            url,
            feeds,
            balloons,
            lines,
        }
    }

    fn feeds(&self) -> usize {
        self.feeds.load(SeqCst)
    }

    fn balloons(&self) -> usize {
        self.balloons.load(SeqCst)
    }

    /// Streams one chunk to every open feed.
    fn send(&self, chunk: &'static str) {
        self.lines.send(chunk).unwrap();
    }
}

/// Polls `check` every 20 ms for up to `seconds`.
async fn within(seconds: u64, what: &str, check: impl Fn() -> bool) {
    let deadline = Instant::now() + Duration::from_secs(seconds);
    while !check() {
        assert!(Instant::now() < deadline, "no {what} within {seconds} s");
        sleep(Duration::from_millis(20)).await;
    }
}

/// A tracker and the event feed, both on a store pointing at a fake feed.
async fn following(fail: bool) -> (FakeFeed, Store, TempDir) {
    let (store, dir) = fresh_store().await;
    let fake = FakeFeed::start(fail).await;
    store.set_domjudge_config(&config(&fake.url)).await.unwrap();
    let tracker = Arc::new(Tracker::new(store.clone()));
    let runner = tracker.clone();
    tokio::spawn(async move { runner.run().await });
    let followed = store.clone();
    tokio::spawn(async move { event_feed::follow(&followed, &tracker).await });
    (fake, store, dir)
}

#[tokio::test]
async fn an_event_refreshes_the_tracker_before_its_next_tick() {
    let (fake, _store, _dir) = following(false).await;
    within(3, "feed connection and first refresh", || {
        fake.feeds() == 1 && fake.balloons() >= 1
    })
    .await;
    // Past the pause after a refresh, well before the 5 s tick.
    sleep(Duration::from_millis(700)).await;
    let before = fake.balloons();

    fake.send("{\"type\":\"judgements\"}\n");
    within(2, "refresh after the event", || fake.balloons() > before).await;
}

#[tokio::test]
async fn a_keep_alive_keeps_the_feed_while_the_connection_is_unchanged() {
    let (fake, _store, _dir) = following(false).await;
    within(3, "feed connection", || fake.feeds() == 1).await;

    fake.send("\n");
    // Longer than the 1 s before a reconnect.
    sleep(Duration::from_millis(1700)).await;
    assert_eq!(fake.feeds(), 1);
}

#[tokio::test]
async fn a_keep_alive_after_the_connection_changed_reopens_the_feed() {
    let (fake, store, _dir) = following(false).await;
    within(3, "feed connection", || fake.feeds() == 1).await;

    let mut changed = config(&fake.url);
    changed.user = "someone-else".to_string();
    store.set_domjudge_config(&changed).await.unwrap();
    fake.send("\n");
    within(3, "second feed connection", || fake.feeds() == 2).await;
}

#[tokio::test]
async fn failed_connects_back_off_one_two_four_seconds() {
    let (fake, _store, _dir) = following(true).await;
    // Tries at 0 s, 1 s and 3 s; the next would come at 7 s.
    sleep(Duration::from_millis(5500)).await;
    assert_eq!(fake.feeds(), 3);
}
