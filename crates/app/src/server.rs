//! Server entry point: starts the tracker, the event feed and the print
//! queue, then serves the app.

use crate::webhook;
use anyhow::Context;
use bode_backend::{csrf, event_feed, printing::Printing, store::Store, tracker::Tracker};
use dioxus::prelude::*;
use dioxus::server::axum::{
    Extension,
    extract::Request,
    http::{HeaderMap, StatusCode, header},
    middleware::{Next, from_fn},
    response::{IntoResponse, Response},
    routing::post,
};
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
                .layer(Extension(printing))
                .layer(from_fn(refuse_cross_site)))
        }
    })
}

async fn refuse_cross_site(request: Request, next: Next) -> Response {
    let headers: &HeaderMap = request.headers();
    let text = |name| headers.get(name).and_then(|v| v.to_str().ok());
    if csrf::is_cross_site_write(
        request.method().is_safe(),
        text(header::ORIGIN),
        text(header::HOST),
        text(header::CONTENT_TYPE),
    ) {
        return StatusCode::FORBIDDEN.into_response();
    }
    next.run(request).await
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

    let (printing, queue) = Printing::new(store.clone(), Arc::clone(&tracker));
    let printing = Arc::new(printing);
    tokio::spawn(Arc::clone(&printing).run(queue));

    Ok((store, tracker, printing))
}
