//! Server entry point: starts the tracker, then serves the app.

use anyhow::Context;
use bode_backend::{event_feed, store::Store, tracker::Tracker};
use dioxus::prelude::*;
use dioxus::server::axum::Extension;
use std::sync::Arc;

pub fn run(app: fn() -> Element) -> anyhow::Result<()> {
    let runtime = tokio::runtime::Runtime::new()?;
    let (store, tracker) = runtime.block_on(start())?;

    // `serve` calls this again on every hot reload, so it must stay cheap: the
    // tracker is started once, above, and only shared here.
    let _guard = runtime.enter();
    dioxus::serve(move || {
        let (store, tracker) = (store.clone(), Arc::clone(&tracker));
        async move {
            Ok(dioxus::server::router(app)
                .layer(Extension(store))
                .layer(Extension(tracker)))
        }
    })
}

async fn start() -> anyhow::Result<(Store, Arc<Tracker>)> {
    let path = std::env::var("STATE_DB").unwrap_or_else(|_| "bode.db".to_string());
    let store = Store::open(&path)
        .await
        .with_context(|| format!("opening {path}"))?;
    let tracker = Arc::new(Tracker::new(store.clone()));

    let runner = Arc::clone(&tracker);
    tokio::spawn(async move { runner.run().await });
    let (follower, feed_store) = (Arc::clone(&tracker), store.clone());
    tokio::spawn(async move { event_feed::follow(&feed_store, &follower).await });

    Ok((store, tracker))
}
