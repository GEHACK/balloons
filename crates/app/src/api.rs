//! Server functions: the UI's only way to the backend. The browser never talks
//! to DOMjudge itself.

use bode_core::snapshot::Snapshot;
use dioxus::fullstack::ServerEvents;
use dioxus::prelude::*;
#[cfg(feature = "server")]
use {
    bode_backend::tracker::Tracker,
    dioxus::server::axum::{BoxError, Extension},
    std::sync::Arc,
    tokio_stream::StreamExt,
};

#[get("/api/snapshot", tracker: Extension<Arc<Tracker>>)]
pub async fn snapshot() -> Result<Snapshot, ServerFnError> {
    Ok(tracker.snapshot())
}

/// The current snapshot, then every change, until the client disconnects.
#[get("/api/snapshots", tracker: Extension<Arc<Tracker>>)]
pub async fn snapshots() -> Result<ServerEvents<Snapshot>, ServerFnError> {
    Ok(ServerEvents::from_stream(
        tracker.updates().map(Ok::<_, BoxError>),
    ))
}

#[post("/api/balloons/delivered", tracker: Extension<Arc<Tracker>>)]
pub async fn set_delivered(balloon_id: u32, delivered: bool) -> Result<(), ServerFnError> {
    tracker
        .set_delivered(balloon_id, delivered)
        .await
        .map_err(|e| ServerFnError::new(format!("{e:#}")))
}
