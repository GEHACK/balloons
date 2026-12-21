//! `GET`/`POST /login` and `POST /logout`: a small server-rendered login page
//! and the session behind it. The balloons and settings pages stay client
//! rendered; `server::require_login` sends visitors here.

use crate::components::ui::{BUTTON_SAVE, INPUT, PANEL};
use crate::prefs::THEME_SCRIPT;
use crate::{FAVICON, TAILWIND_CSS};
use bode_backend::auth::{Passwords, Role, SESSION_ROLE};
use dioxus::server::axum::{
    Extension, Form,
    extract::Query,
    http::StatusCode,
    response::{Html, IntoResponse, Redirect, Response},
};
use std::{collections::HashMap, sync::Arc};
use tower_sessions::Session;

const SETTINGS: &str = "/settings";

/// Where to go after logging in. Never echoes user input: no open redirect.
fn next(value: Option<&String>) -> &'static str {
    if value.is_some_and(|v| v == SETTINGS) {
        SETTINGS
    } else {
        "/"
    }
}

pub async fn page(Query(query): Query<HashMap<String, String>>) -> Html<String> {
    render(next(query.get("next")), None)
}

pub async fn log_in(
    session: Session,
    Extension(passwords): Extension<Arc<Passwords>>,
    Form(form): Form<HashMap<String, String>>,
) -> Response {
    let next = next(form.get("next"));
    let need = if next == SETTINGS {
        Role::Admin
    } else {
        Role::Runner
    };
    match passwords.role_for_password(form.get("password").map_or("", String::as_str)) {
        Some(role) if role >= need => {
            // A new id at login: no session fixation.
            let saved = match session.cycle_id().await {
                Ok(()) => session.insert(SESSION_ROLE, role).await,
                Err(e) => Err(e),
            };
            match saved {
                Ok(()) => Redirect::to(next).into_response(),
                Err(e) => {
                    eprintln!("logging in: {e}");
                    StatusCode::INTERNAL_SERVER_ERROR.into_response()
                }
            }
        }
        Some(_) => (
            StatusCode::UNAUTHORIZED,
            render(next, Some("Settings need the admin password.")),
        )
            .into_response(),
        None => (
            StatusCode::UNAUTHORIZED,
            render(next, Some("Wrong password.")),
        )
            .into_response(),
    }
}

pub async fn log_out(session: Session) -> Response {
    match session.flush().await {
        Ok(()) => Redirect::to("/login").into_response(),
        Err(e) => {
            eprintln!("logging out: {e}");
            StatusCode::INTERNAL_SERVER_ERROR.into_response()
        }
    }
}

/// Only static strings are interpolated.
fn render(next: &'static str, problem: Option<&'static str>) -> Html<String> {
    let label = if next == SETTINGS {
        "Admin password"
    } else {
        "Password"
    };
    let problem = problem
        .map(|p| format!(r#"<p class="text-sm text-bad-fg" role="alert">{p}</p>"#))
        .unwrap_or_default();
    Html(format!(
        r#"<!DOCTYPE html>
<html lang="en"><head>
<meta charset="utf-8"><meta name="viewport" content="width=device-width, initial-scale=1">
<title>Log in · Bode</title>
<script>{THEME_SCRIPT}</script>
<link rel="icon" href="{FAVICON}"><link rel="stylesheet" href="{TAILWIND_CSS}">
</head><body>
<main class="mx-auto flex max-w-xl flex-col gap-4 px-6 py-8">
<h1 class="text-xl font-bold">🎈 Bode</h1>
<form method="post" action="/login" class="flex flex-col gap-3 p-4 {PANEL}">
<input type="hidden" name="next" value="{next}">
<label class="flex flex-col gap-1 text-sm">{label}
<input class="{INPUT}" type="password" name="password" autocomplete="current-password" autofocus required></label>
{problem}
<button class="{BUTTON_SAVE}" type="submit">Log in</button>
</form></main></body></html>"#
    ))
}
