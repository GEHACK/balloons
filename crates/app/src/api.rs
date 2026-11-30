//! Server functions: the UI's only way to the backend. The browser never talks
//! to DOMjudge itself.

use bode_core::{settings::DomjudgeConnection, snapshot::Snapshot};
use dioxus::fullstack::ServerEvents;
use dioxus::prelude::*;
#[cfg(feature = "server")]
use {
    bode_backend::{domjudge::Config, store::Store, tracker::Tracker},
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
        .map_err(server_error)
}

/// `None` until a connection is saved. Never includes the password.
#[get("/api/settings/domjudge", store: Extension<Store>)]
pub async fn domjudge_connection() -> Result<Option<DomjudgeConnection>, ServerFnError> {
    let config = store.domjudge_config().await.map_err(server_error)?;
    Ok(config.map(|config| config.connection()))
}

/// An empty `password` keeps the current one.
#[post("/api/settings/domjudge", store: Extension<Store>, tracker: Extension<Arc<Tracker>>)]
pub async fn set_domjudge_connection(
    connection: DomjudgeConnection,
    password: Option<String>,
) -> Result<(), ServerFnError> {
    let current = store.domjudge_config().await.map_err(server_error)?;
    let config =
        Config::from_settings(connection, password, current.as_ref()).map_err(server_error)?;
    store
        .set_domjudge_config(&config)
        .await
        .map_err(server_error)?;
    tracker.trigger_refresh();
    Ok(())
}

#[cfg(feature = "server")]
fn server_error(e: impl Into<anyhow::Error>) -> ServerFnError {
    ServerFnError::new(format!("{:#}", e.into()))
}

/// What a person should read: the server's own message, without Dioxus's
/// "error running server function" wrapping around it.
pub fn error_message(error: &ServerFnError) -> String {
    match error {
        ServerFnError::ServerError { message, .. } => message.clone(),
        other => other.to_string(),
    }
}
