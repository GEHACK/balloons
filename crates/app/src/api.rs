//! Server functions: the UI's only way to the backend. The browser never talks
//! to DOMjudge itself.

use bode_core::{
    domjudge::Group,
    map::MapUrl,
    settings::{DomjudgeConnection, GroupFilters, PrinterSettings},
    snapshot::Snapshot,
};
use dioxus::fullstack::ServerEvents;
use dioxus::prelude::*;
#[cfg(feature = "server")]
use {
    base64::prelude::{BASE64_STANDARD, Engine as _},
    bode_backend::{
        auth::{Role, SESSION_ROLE},
        domjudge::Config,
        printing::Printing,
        store::Store,
        ticket::DEFAULT_TEMPLATE,
        tracker::Tracker,
    },
    dioxus::server::axum::{BoxError, Extension},
    std::sync::Arc,
    tokio_stream::StreamExt,
    tower_sessions::Session,
};

/// Whether this login may open the settings; runners never see a link to them.
#[get("/api/is-admin", session: Session)]
pub async fn is_admin() -> Result<bool, ServerFnError> {
    let role = session.get::<Role>(SESSION_ROLE).await;
    Ok(role.map_err(server_error)? == Some(Role::Admin))
}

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

#[post("/api/print-jobs/delivered", store: Extension<Store>, tracker: Extension<Arc<Tracker>>)]
pub async fn set_print_job_delivered(id: u32, delivered: bool) -> Result<(), ServerFnError> {
    bode_backend::print_jobs::set_delivered(&store, &tracker, id, delivered)
        .await
        .map_err(server_error)
}

#[get("/api/settings/print-jobs", store: Extension<Store>)]
pub async fn print_jobs_enabled() -> Result<bool, ServerFnError> {
    store.print_jobs_enabled().await.map_err(server_error)
}

#[post("/api/settings/print-jobs", store: Extension<Store>, tracker: Extension<Arc<Tracker>>)]
pub async fn set_print_jobs_enabled(enabled: bool) -> Result<(), ServerFnError> {
    bode_backend::print_jobs::set_enabled(&store, &tracker, enabled)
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

#[get("/api/settings/group-filters", store: Extension<Store>)]
pub async fn group_filters() -> Result<GroupFilters, ServerFnError> {
    store.group_filters().await.map_err(server_error)
}

/// Balloons of groups that become visible aren't printed automatically: the
/// tracker has recorded them as seen while they were hidden.
#[post("/api/settings/group-filters", store: Extension<Store>, tracker: Extension<Arc<Tracker>>)]
pub async fn set_group_filters(filters: GroupFilters) -> Result<(), ServerFnError> {
    store
        .set_group_filters(&filters.normalized())
        .await
        .map_err(server_error)?;
    tracker.trigger_refresh();
    Ok(())
}

/// The contest's groups to pick filters from; `None` without a DOMjudge
/// connection.
#[get("/api/domjudge/groups", store: Extension<Store>)]
pub async fn domjudge_groups() -> Result<Option<Vec<Group>>, ServerFnError> {
    bode_backend::tracker::groups(&store)
        .await
        .map_err(server_error)
}

#[get("/api/settings/printer", store: Extension<Store>)]
pub async fn printer_settings() -> Result<PrinterSettings, ServerFnError> {
    store.printer_settings().await.map_err(server_error)
}

/// Turning automatic printing on doesn't print the balloons that are already
/// there: only new ones.
#[post("/api/settings/printer", store: Extension<Store>, tracker: Extension<Arc<Tracker>>)]
pub async fn set_printer_settings(settings: PrinterSettings) -> Result<(), ServerFnError> {
    let settings = settings.normalized();
    settings.validate().map_err(ServerFnError::new)?;
    let ids: Vec<u32> = tracker.snapshot().balloons.iter().map(|b| b.id).collect();
    store
        .set_printer_settings(&settings, &ids)
        .await
        .map_err(server_error)
}

/// Whether tickets get a map, and its URL.
#[get("/api/settings/map", store: Extension<Store>)]
pub async fn map_settings() -> Result<(bool, MapUrl), ServerFnError> {
    store.map_settings().await.map_err(server_error)
}

#[post("/api/settings/map", store: Extension<Store>)]
pub async fn set_map_settings(enabled: bool, url: MapUrl) -> Result<(), ServerFnError> {
    let url = url.normalized();
    url.validate().map_err(ServerFnError::new)?;
    store
        .set_map_settings(enabled, &url)
        .await
        .map_err(server_error)
}

/// The ticket template in use, and the built-in one (for Restore default).
#[get("/api/settings/ticket-template", store: Extension<Store>)]
pub async fn ticket_template() -> Result<(String, String), ServerFnError> {
    let current = store.ticket_template().await.map_err(server_error)?;
    Ok((
        current.unwrap_or_else(|| DEFAULT_TEMPLATE.to_string()),
        DEFAULT_TEMPLATE.to_string(),
    ))
}

/// Refuses a template that doesn't compile. The built-in text is stored as no
/// custom template, so a newer Bode's template applies.
#[post("/api/settings/ticket-template", store: Extension<Store>, printing: Extension<Arc<Printing>>)]
pub async fn set_ticket_template(template: String) -> Result<(), ServerFnError> {
    if template.trim().is_empty() {
        return Err(ServerFnError::new(
            "The template is empty. Use Restore default to start over.",
        ));
    }
    printing
        .check_template(template.clone())
        .await
        .map_err(server_error)?;
    store
        .set_ticket_template((template != DEFAULT_TEMPLATE).then_some(template.as_str()))
        .await
        .map_err(server_error)
}

/// The sample ticket with `template`, as a PNG data URL.
#[post("/api/settings/ticket-template/preview", printing: Extension<Arc<Printing>>)]
pub async fn preview_ticket(template: String) -> Result<String, ServerFnError> {
    let png = printing
        .check_template(template)
        .await
        .map_err(server_error)?;
    Ok(format!(
        "data:image/png;base64,{}",
        BASE64_STANDARD.encode(png)
    ))
}

#[post("/api/settings/ticket-template/test-print", printing: Extension<Arc<Printing>>)]
pub async fn test_print_ticket(template: String) -> Result<(), ServerFnError> {
    printing.test_print(template).await.map_err(server_error)
}

/// Empties the ticket and print job records, for a new contest.
#[post("/api/settings/new-contest", tracker: Extension<Arc<Tracker>>)]
pub async fn start_new_contest() -> Result<(), ServerFnError> {
    tracker.start_new_contest().await.map_err(server_error)
}

/// Queues the balloon's ticket: a first print or a reprint.
#[post("/api/balloons/print", printing: Extension<Arc<Printing>>)]
pub async fn print_ticket(balloon_id: u32) -> Result<(), ServerFnError> {
    printing.print(balloon_id);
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
