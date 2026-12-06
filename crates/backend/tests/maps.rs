use bode_backend::maps::Maps;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpListener;

/// Answers every request with `status` and `body`; returns its URL and how
/// many requests it got.
async fn server(status: &'static str, body: &'static [u8]) -> (String, Arc<AtomicUsize>) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let url = format!("http://{}/map.png", listener.local_addr().unwrap());
    let requests = Arc::new(AtomicUsize::new(0));
    let counter = requests.clone();
    tokio::spawn(async move {
        while let Ok((mut socket, _)) = listener.accept().await {
            counter.fetch_add(1, Ordering::SeqCst);
            let mut request = [0; 4096];
            let _ = socket.read(&mut request).await;
            let head = format!(
                "HTTP/1.1 {status}\r\ncontent-length: {}\r\n\r\n",
                body.len()
            );
            let _ = socket.write_all(head.as_bytes()).await;
            let _ = socket.write_all(body).await;
        }
    });
    (url, requests)
}

#[tokio::test]
async fn fetches_once_then_from_the_cache() {
    let (url, requests) = server("200 OK", b"image").await;
    let maps = Maps::new();

    assert_eq!(maps.fetch(&url).await.unwrap(), b"image");
    assert_eq!(maps.fetch(&url).await.unwrap(), b"image");
    assert_eq!(requests.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn failures_are_not_cached() {
    let (url, requests) = server("404 Not Found", b"").await;
    let maps = Maps::new();

    let err = maps.fetch(&url).await.unwrap_err();
    assert!(
        format!("{err:#}").contains("404"),
        "unexpected error: {err:#}"
    );
    maps.fetch(&url).await.unwrap_err();
    assert_eq!(requests.load(Ordering::SeqCst), 2);
}

#[tokio::test]
async fn unreachable_fails() {
    // Nothing listens on port 1.
    Maps::new()
        .fetch("http://127.0.0.1:1/map.png")
        .await
        .unwrap_err();
}
