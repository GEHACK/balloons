//! Server entry point: starts the tracker, the event feed and the print
//! queue, then serves the app.

use crate::{login, webhook};
use anyhow::Context;
use bode_backend::auth::{self, Passwords, Role};
use bode_backend::{
    csrf, event_feed,
    printing::Printing,
    store::{SqliteStore, Store},
    tracker::Tracker,
};
use dioxus::prelude::*;
use dioxus::server::axum::{
    Extension,
    extract::Request,
    http::{HeaderMap, StatusCode, header},
    middleware::{Next, from_fn},
    response::{IntoResponse, Redirect, Response},
    routing::{get, post},
};
use std::sync::Arc;
use tower_sessions::{
    ExpiredDeletion, Expiry, Session, SessionManagerLayer,
    cookie::{SameSite, time::Duration},
};

fn env_password(name: &str) -> anyhow::Result<String> {
    std::env::var(name).with_context(|| format!("{name} is not set"))
}

pub fn run(app: fn() -> Element) -> anyhow::Result<()> {
    let passwords = Arc::new(Passwords::new(
        env_password("ADMIN_PASSWORD")?,
        env_password("RUNNER_PASSWORD")?,
    )?);
    let runtime = tokio::runtime::Runtime::new()?;
    let (store, tracker, printing, sessions) = runtime.block_on(start())?;

    // `serve` calls this again on every hot reload, so it must stay cheap: the
    // tracker is started once, above, and only shared here.
    let _guard = runtime.enter();
    dioxus::serve(move || {
        let (store, tracker, printing) =
            (store.clone(), Arc::clone(&tracker), Arc::clone(&printing));
        let (passwords, sessions) = (Arc::clone(&passwords), sessions.clone());
        async move {
            Ok(dioxus::server::router(app)
                .route(webhook::PATH, post(webhook::register))
                .route("/login", get(login::page).post(login::log_in))
                .route("/logout", post(login::log_out))
                .layer(Extension(store))
                .layer(Extension(tracker))
                .layer(Extension(printing))
                .layer(Extension(passwords))
                .layer(from_fn(require_login))
                // Wraps `require_login`: it provides the `Session`.
                .layer(sessions)
                .layer(from_fn(refuse_cross_site)))
        }
    })
}

/// Sends visitors without the role a path needs to the login page, or answers
/// 401 on `/api/`.
async fn require_login(session: Session, request: Request, next: Next) -> Response {
    let path = request.uri().path();
    let (need, api) = (auth::required_role(path), path.starts_with("/api/"));
    let Some(need) = need else {
        return next.run(request).await;
    };
    match session.get::<Role>(auth::SESSION_ROLE).await {
        Ok(Some(role)) if role >= need => next.run(request).await,
        // A runner asking for admin pages gets what a missing page gets.
        Ok(Some(_)) => StatusCode::NOT_FOUND.into_response(),
        Ok(_) if api => StatusCode::UNAUTHORIZED.into_response(),
        Ok(_) => Redirect::to(if need == Role::Admin {
            "/login?next=/settings"
        } else {
            "/login"
        })
        .into_response(),
        Err(e) => {
            eprintln!("reading the session: {e}");
            StatusCode::INTERNAL_SERVER_ERROR.into_response()
        }
    }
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

type Started = (
    Store,
    Arc<Tracker>,
    Arc<Printing>,
    SessionManagerLayer<SqliteStore>,
);

async fn start() -> anyhow::Result<Started> {
    let path = std::env::var("STATE_DB").unwrap_or_else(|_| "bode.db".to_string());
    let store = Store::open(&path)
        .await
        .with_context(|| format!("opening {path}"))?;
    let sessions = store
        .sessions()
        .await
        .context("opening the session store")?;
    sessions
        .delete_expired()
        .await
        .context("deleting expired sessions")?;
    let sessions = SessionManagerLayer::new(sessions)
        .with_name("bode_session")
        .with_secure(false) // Bode is served over plain HTTP on the contest network
        .with_same_site(SameSite::Lax)
        .with_expiry(Expiry::OnInactivity(Duration::days(7)));
    let tracker = Arc::new(Tracker::new(store.clone()));

    let runner = Arc::clone(&tracker);
    tokio::spawn(async move { runner.run().await });
    let (follower, feed_store) = (Arc::clone(&tracker), store.clone());
    tokio::spawn(async move { event_feed::follow(&feed_store, &follower).await });

    let (printing, queue) = Printing::new(store.clone(), Arc::clone(&tracker));
    let printing = Arc::new(printing);
    tokio::spawn(Arc::clone(&printing).run(queue));

    Ok((store, tracker, printing, sessions))
}
