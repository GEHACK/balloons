//! Refreshes the tracker on every DOMjudge event, instead of on its next tick.

use crate::{
    store::Store,
    tracker::{Tracker, client},
};
use reqwest::Response;
use std::time::Duration;

const MIN_BACKOFF: Duration = Duration::from_secs(1);
const MAX_BACKOFF: Duration = Duration::from_secs(60);

/// Never returns: spawn it. Errors are left to the tracker's refresh to report.
pub async fn follow(store: &Store, tracker: &Tracker) -> ! {
    let mut backoff = MIN_BACKOFF;
    loop {
        if let Ok(Some(client)) = client(store).await
            && let Ok(response) = client.open_event_feed().await
        {
            backoff = MIN_BACKOFF;
            read(response, tracker).await;
        }
        tokio::time::sleep(backoff).await;
        backoff = (backoff * 2).min(MAX_BACKOFF);
    }
}

async fn read(mut response: Response, tracker: &Tracker) {
    while let Ok(Some(chunk)) = response.chunk().await {
        // An empty line is a keep-alive.
        if !chunk.trim_ascii().is_empty() {
            tracker.trigger_refresh();
        }
    }
}
