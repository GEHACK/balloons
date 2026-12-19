//! Refreshes the tracker on every DOMjudge event, instead of on its next tick.

use crate::{
    domjudge::{Client, Config},
    store::Store,
    tracker::Tracker,
};
use reqwest::Response;
use std::time::Duration;

const MIN_BACKOFF: Duration = Duration::from_secs(1);
const MAX_BACKOFF: Duration = Duration::from_secs(60);

/// Never returns: spawn it. Errors are left to the tracker's refresh to report.
pub async fn follow(store: &Store, tracker: &Tracker) -> ! {
    let mut backoff = MIN_BACKOFF;
    loop {
        if let Ok(Some(config)) = store.domjudge_config().await
            && let Ok(client) = Client::new(config.clone())
            && let Ok(response) = client.open_event_feed().await
        {
            backoff = MIN_BACKOFF;
            read(response, store, tracker, &config).await;
        }
        tokio::time::sleep(backoff).await;
        backoff = (backoff * 2).min(MAX_BACKOFF);
    }
}

/// Reads until the feed ends, or until the stored connection no longer is
/// `config`: then the feed belongs to the old contest.
async fn read(mut response: Response, store: &Store, tracker: &Tracker, config: &Config) {
    while let Ok(Some(chunk)) = response.chunk().await {
        if !chunk.trim_ascii().is_empty() {
            tracker.trigger_refresh();
        } else if store.domjudge_config().await.ok().flatten().as_ref() != Some(config) {
            // A keep-alive, every 10 seconds: a cheap moment to check.
            return;
        }
    }
}
