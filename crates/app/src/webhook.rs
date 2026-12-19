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
use std::sync::Arc;

pub const PATH: &str = "/api/print-jobs";

/// Answers `{"print_job_id": "P<id>"}`, see [`print_jobs::answer`].
pub async fn register(
    Extension(store): Extension<Store>,
    Extension(tracker): Extension<Arc<Tracker>>,
    headers: HeaderMap,
    body: Bytes,
) -> Result<Json<print_jobs::Answer>, (StatusCode, String)> {
    let forwarded_for = headers.get("x-forwarded-for").and_then(|v| v.to_str().ok());
    let job = Submission::parse(&body, forwarded_for);
    match print_jobs::register(&store, &tracker, job).await {
        Ok(id) => Ok(Json(print_jobs::answer(id))),
        Err(e) => {
            eprintln!("registering a print job: {e:#}");
            Err((StatusCode::INTERNAL_SERVER_ERROR, format!("{e:#}")))
        }
    }
}
