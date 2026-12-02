//! Server entry point: starts the tracker and the print queue, then serves
//! the app.

use crate::webhook;
use anyhow::Context;
use bode_backend::{event_feed, printing::Printing, store::Store, tracker::Tracker};
use dioxus::prelude::*;
use dioxus::server::axum::{Extension, routing::post};
use std::sync::Arc;

pub fn run(app: fn() -> Element) -> anyhow::Result<()> {
    let runtime = tokio::runtime::Runtime::new()?;
    let (store, tracker, printing) = runtime.block_on(start())?;

    // `serve` calls this again on every hot reload, so it must stay cheap: the
    // tracker is started once, above, and only shared here.
    let _guard = runtime.enter();
    dioxus::serve(move || {
        let (store, tracker, printing) =
            (store.clone(), Arc::clone(&tracker), Arc::clone(&printing));
        async move {
            Ok(dioxus::server::router(app)
                .route(webhook::PATH, post(webhook::register))
                .layer(Extension(store))
                .layer(Extension(tracker))
                .layer(Extension(printing)))
        }
    })
}

async fn start() -> anyhow::Result<(Store, Arc<Tracker>, Arc<Printing>)> {
    let path = std::env::var("STATE_DB").unwrap_or_else(|_| "bode.db".to_string());
    let store = Store::open(&path)
        .await
        .with_context(|| format!("opening {path}"))?;
    let tracker = Arc::new(Tracker::new(store.clone()));

    let runner = Arc::clone(&tracker);
    tokio::spawn(async move { runner.run().await });
    let (follower, feed_store) = (Arc::clone(&tracker), store.clone());
    tokio::spawn(async move { event_feed::follow(&feed_store, &follower).await });

    let printing = Arc::new(Printing::new(store.clone(), Arc::clone(&tracker)));
    tokio::spawn(Arc::clone(&printing).run());

    Ok((store, tracker, printing))
}
