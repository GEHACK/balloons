# Dioxus 0.7 in Bode

Dioxus 0.7 changed most APIs: `cx`, `Scope` and `use_state` are gone. Docs: https://dioxuslabs.com/learn/0.7. This file covers only what `crates/app` uses. The repo-wide rules are in the root `AGENTS.md`.

## Layout
- `main.rs`: the `Route` enum (`/`, `/settings`, no layout), the root `App` that loads the favicon and Tailwind CSS with `document::Link`, and the two `main` functions. Without the `server` feature `dioxus::launch(App)` runs in the browser; with it `server::run(App)` runs.
- `api.rs`: every server function. `views/` are the pages, `components/` the widgets, `live.rs` the snapshot stream, `prefs.rs` the theme.
- Server-only code (`server.rs`, `webhook.rs`, anything using `bode_backend`, `tokio`, `anyhow`) sits behind `#[cfg(feature = "server")]`.

## RSX
```rust
rsx! {
    div {
        class: "bg-panel text-fg",                 // Tailwind classes, theme tokens in tailwind.css
        width: if wide { "100%" },                 // conditional attribute
        for item in items { Row { item } }         // loops and ifs take elements directly
        if show { "shown" }
        {children}                                 // expressions in braces
        {(0..5).map(|i| rsx! { span { "{i}" } })}  // iterators in braces
    }
}
```
Pages link with `Link { to: Route::Settings {}, "text" }`. `asset!("/assets/...")` paths start with `/` and are relative to `crates/app`.

## Components and props
- A component is a function marked `#[component]` that returns `Element`. Its name starts with a capital.
- Props are owned values (`String`, `Vec<T>`, not `&str`) and implement `Clone + PartialEq`.
- A component re-renders when its props change or a signal it reads changes.

## State
- `use_signal(|| v)`: local state. `s()` clones, `s.read()` borrows, `s.write()` or `s.set(v)` change it.
- `use_memo(move || ...)`: derived value that reruns when the signals it reads change.
- `use_context_provider(|| signal)` in a parent, `use_context::<Signal<T>>()` in a child. `use_prefs_provider` (`prefs.rs`) and the toast host do this.
- Never hold a signal's `.read()` or `.write()` guard across `.await`: `clippy.toml` rejects it. Copy the value out first.

## Async
- `use_resource(move || async move { ... })` returns `None` while loading, `Some(v)` after. It reruns when a signal it reads changes. Used for the group list on the settings page.
- `use_future(move || fut)` runs a task once and never returns a value. `live.rs` uses it to follow the snapshot stream.
- `use_server_future(api::fn)?` runs on the server during rendering, serialises the result and sends it to the client. Use it, not `use_resource`, for a page's first data.
- Browser timers: `gloo_timers::future::sleep`. Client code only.

## Server functions
Defined in `api.rs` with `#[get("/api/...")]` or `#[post("/api/...")]`. Shared state arrives as axum extractors in the attribute:
```rust
#[post("/api/balloons/delivered", tracker: Extension<Arc<Tracker>>)]
pub async fn set_delivered(balloon_id: u32, delivered: bool) -> Result<(), ServerFnError> {
    tracker.set_delivered(balloon_id, delivered).await.map_err(server_error)
}
```
- Arguments and results must be serialisable. The body only runs on the server; the client gets a generated HTTP call.
- Convert backend errors with `server_error` (formats `{e:#}`). Show them with `error_message`, which strips Dioxus's wrapper.
- Streams use `ServerEvents<T>` (see `snapshots`).
- Every route passes the CSRF middleware in `server.rs`, which refuses a write whose `Origin` is another site unless the body is JSON (`crates/backend/src/csrf.rs`). Server functions and the webhook need no extra work; callers without an `Origin`, like cuproxy and curl, pass.

## Hydration
The server renders the first UI and the client must render the same. Anything that needs the browser (`localStorage`, `window`) runs in `use_effect`, which runs after hydration. `prefs.rs`, `scan_box.rs` and `settings.rs` do this.
