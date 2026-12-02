//! `POST /api/print-jobs`: registers a team print. A plain HTTP route rather
//! than a server function, so callers get a stable JSON contract. See
//! [`Submission::parse`] for what the body may hold.
//!
//! Unauthenticated, like the rest of Bode: it only runs on the admin network.

use bode_backend::print_jobs::{self, Submission};
use bode_backend::{store::Store, tracker::Tracker};
use dioxus::server::axum::{
    Extension, Json,
    body::Bytes,
    http::{HeaderMap, StatusCode},
};
use serde_json::{Value, json};
use std::sync::Arc;

pub const PATH: &str = "/api/print-jobs";

/// Answers `{"print_job_id": "P<id>"}`. cuproxy adds every field of the answer
/// to its cover sheet data, and its template prints this one as a barcode.
///
/// While print jobs are turned off the code is empty, rather than missing:
/// cuproxy keeps data per machine, so without it the cover would get that
/// machine's previous code.
pub async fn register(
    Extension(store): Extension<Store>,
    Extension(tracker): Extension<Arc<Tracker>>,
    headers: HeaderMap,
    body: Bytes,
) -> Result<Json<Value>, (StatusCode, String)> {
    let forwarded_for = headers.get("x-forwarded-for").and_then(|v| v.to_str().ok());
    let job = Submission::parse(&body, forwarded_for);
    match print_jobs::register(&store, &tracker, job).await {
        Ok(id) => {
            let code = id.map(|id| format!("P{id}")).unwrap_or_default();
            Ok(Json(json!({ "print_job_id": code })))
        }
        Err(e) => {
            eprintln!("registering a print job: {e:#}");
            Err((StatusCode::INTERNAL_SERVER_ERROR, format!("{e:#}")))
        }
    }
}
