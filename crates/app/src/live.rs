//! Keeps the page's snapshot in sync with the server's.

use crate::api;
use crate::components::{Toasts, use_toasts};
use bode_core::snapshot::Snapshot;
use dioxus::prelude::*;
use gloo_timers::future::sleep;
use std::time::Duration;

const RECONNECT_DELAY: Duration = Duration::from_secs(2);

/// The latest snapshot: rendered on the server first, then live. `None` only
/// when neither has arrived yet.
pub fn use_live_snapshot() -> Result<Memo<Option<Snapshot>>, RenderError> {
    let live = use_signal(|| None);
    let toasts = use_toasts();
    use_future(move || follow(live, toasts));
    let initial = use_server_future(api::snapshot)?;
    Ok(use_memo(move || {
        live().or_else(|| initial().and_then(Result::ok))
    }))
}

/// Never returns: reconnects whenever the stream drops.
async fn follow(mut live: Signal<Option<Snapshot>>, toasts: Toasts) {
    let mut lost_toast = None;
    loop {
        if let Ok(mut events) = api::snapshots().await {
            while let Some(Ok(snapshot)) = events.recv().await {
                if let Some(id) = lost_toast.take() {
                    toasts.dismiss(id);
                    toasts.info("Reconnected.");
                }
                live.set(Some(snapshot));
            }
        }
        if lost_toast.is_none() {
            lost_toast = Some(toasts.error("Lost connection to Bode, reconnecting…"));
        }
        sleep(RECONNECT_DELAY).await;
    }
}
