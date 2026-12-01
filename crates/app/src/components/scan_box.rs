//! The scan box: a barcode scanner types a code and Enter. Every scan opens a
//! panel below the box; a delivery waits a few seconds so a mistaken scan can
//! be cancelled before anything reaches DOMjudge.

use super::BalloonCircle;
use crate::api;
use bode_core::balloon::Balloon;
use bode_core::scan::{self, Code};
use dioxus::core::spawn_forever;
use dioxus::logger::tracing::warn;
use dioxus::prelude::*;
use gloo_timers::future::sleep;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use std::time::Duration;

/// Seconds a scanned balloon waits before it's marked delivered.
const COUNTDOWN: u32 = 5;
/// How long a warning or error panel stays.
const SHOW_FOR: Duration = Duration::from_secs(5);

/// Keeps the scanner typing into the box without stealing focus from buttons
/// or fields: focus returns to the box when nothing else has it, and a
/// character typed outside a text field is moved into the box. Installed once;
/// does nothing on pages without the box.
const KEEP_FOCUS: &str = r#"
if (!window.bodeScanFocus) {
    window.bodeScanFocus = true;
    const box = () => document.getElementById("scan-input");
    const isText = (el) => el instanceof HTMLInputElement || el instanceof HTMLTextAreaElement
        || el instanceof HTMLSelectElement || (el instanceof HTMLElement && el.isContentEditable);
    const focus = () => {
        const b = box(), active = document.activeElement;
        if (b && (!active || active === document.body)) b.focus();
    };
    document.addEventListener("focusout", () => setTimeout(focus, 0));
    document.addEventListener("click", () => setTimeout(focus, 0));
    window.addEventListener("focus", focus);
    document.addEventListener("keydown", (e) => {
        const b = box();
        if (!b || e.ctrlKey || e.metaKey || e.altKey || e.key.length !== 1 || e.key === " " || isText(e.target)) return;
        e.preventDefault();
        b.focus();
        b.value += e.key;
        b.dispatchEvent(new Event("input", { bubbles: true }));
    });
}
"#;

#[derive(Clone, PartialEq)]
enum Outcome {
    Delivery { balloon: Balloon, state: Delivery },
    AlreadyDelivered(Balloon),
    Problem(String),
}

#[derive(Clone, PartialEq)]
enum Delivery {
    Countdown(u32),
    Sending,
    Failed(String),
}

#[derive(Clone, PartialEq)]
struct Scan {
    id: u64,
    outcome: Outcome,
}

/// Panel ids of deliveries still counting down, with their balloon id.
type Pending = Rc<RefCell<HashMap<u64, u32>>>;

/// `balloons` is what a scanned code is looked up in.
#[component]
pub fn ScanBox(balloons: Vec<Balloon>) -> Element {
    let mut code = use_signal(String::new);
    let mut scans = use_signal(Vec::<Scan>::new);
    let mut next_id = use_signal(|| 0_u64);
    let pending: Pending = use_hook(Pending::default);

    use_effect(|| {
        document::eval(KEEP_FOCUS);
    });

    // Leaving the page mid-countdown delivers at once rather than dropping it.
    use_drop({
        let pending = pending.clone();
        move || {
            for (_, balloon_id) in pending.borrow_mut().drain() {
                spawn_forever(async move {
                    if let Err(e) = api::set_delivered(balloon_id, true).await {
                        warn!(
                            "delivering balloon {balloon_id}: {}",
                            api::error_message(&e)
                        );
                    }
                });
            }
        }
    });

    let countdown = {
        let pending = pending.clone();
        move |id: u64, balloon_id: u32| {
            let pending = pending.clone();
            async move {
                for left in (0..COUNTDOWN).rev() {
                    sleep(Duration::from_secs(1)).await;
                    if !pending.borrow().contains_key(&id) {
                        return; // cancelled
                    }
                    set_state(scans, id, Delivery::Countdown(left));
                }
                if pending.borrow_mut().remove(&id).is_some() {
                    deliver(scans, id, balloon_id).await;
                }
            }
        }
    };

    let submit = {
        let pending = pending.clone();
        move |event: FormEvent| {
            event.prevent_default();
            let text = code.replace(String::new());
            let text = text.trim();
            if text.is_empty() {
                return;
            }
            let outcome = outcome(text, &balloons);
            if let Outcome::Delivery { balloon, .. } = &outcome
                && in_progress(&scans.read(), balloon.id)
            {
                return; // the scanner read the same ticket twice
            }
            // A new scan replaces warnings and errors, including a failed
            // delivery of the balloon scanned again.
            let rescanned = match &outcome {
                Outcome::Delivery { balloon, .. } => Some(balloon.id),
                _ => None,
            };
            scans.retain(|s| match &s.outcome {
                Outcome::Delivery { balloon, .. } => Some(balloon.id) != rescanned,
                _ => false,
            });
            let id = next_id();
            next_id += 1;
            if let Outcome::Delivery { balloon, .. } = &outcome {
                pending.borrow_mut().insert(id, balloon.id);
                spawn(countdown(id, balloon.id));
            } else {
                spawn(async move {
                    sleep(SHOW_FOR).await;
                    scans.retain(|s| s.id != id);
                });
            }
            scans.push(Scan { id, outcome });
        }
    };

    let close = move |id: u64| {
        pending.borrow_mut().remove(&id);
        scans.retain(|s| s.id != id);
    };

    rsx! {
        div { class: "flex flex-col gap-2",
            form { onsubmit: submit,
                input {
                    id: "scan-input",
                    class: "w-full rounded border-2 border-blue-700 px-3 py-2 text-lg",
                    placeholder: "Scan a ticket",
                    aria_label: "Scanned code",
                    autocomplete: "off",
                    autofocus: true,
                    value: "{code}",
                    oninput: move |e| code.set(e.value()),
                }
            }
            for scan in scans.read().iter().rev().cloned() {
                ScanPanel {
                    key: "{scan.id}",
                    outcome: scan.outcome.clone(),
                    on_close: {
                        let mut close = close.clone();
                        move |_| close(scan.id)
                    },
                    on_retry: move |_| {
                        if let Outcome::Delivery { balloon, .. } = &scan.outcome {
                            spawn(deliver(scans, scan.id, balloon.id));
                        }
                    },
                }
            }
        }
    }
}

/// Sends the delivery; the panel goes on success and offers a retry on failure.
async fn deliver(mut scans: Signal<Vec<Scan>>, id: u64, balloon_id: u32) {
    set_state(scans, id, Delivery::Sending);
    match api::set_delivered(balloon_id, true).await {
        Ok(()) => scans.retain(|s| s.id != id),
        Err(e) => set_state(scans, id, Delivery::Failed(api::error_message(&e))),
    }
}

fn set_state(mut scans: Signal<Vec<Scan>>, id: u64, new: Delivery) {
    for scan in scans.write().iter_mut().filter(|s| s.id == id) {
        if let Outcome::Delivery { state, .. } = &mut scan.outcome {
            *state = new.clone();
        }
    }
}

/// Whether the balloon is already counting down or being sent.
fn in_progress(scans: &[Scan], balloon_id: u32) -> bool {
    scans.iter().any(|s| {
        matches!(&s.outcome, Outcome::Delivery { balloon, state }
            if balloon.id == balloon_id && !matches!(state, Delivery::Failed(_)))
    })
}

fn outcome(text: &str, balloons: &[Balloon]) -> Outcome {
    match scan::parse(text) {
        None => Outcome::Problem(format!(
            "\"{text}\" is not a Bode code. Scan the ticket again."
        )),
        Some(Code::PrintJob(id)) => Outcome::Problem(format!(
            "P{id} is a print job; Bode can't deliver those yet."
        )),
        Some(Code::Balloon(id)) => match balloons.iter().find(|b| b.id == id) {
            None => Outcome::Problem(format!(
                "There's no balloon B{id}. Scan the ticket again, or deliver it from the list."
            )),
            Some(balloon) if balloon.done => Outcome::AlreadyDelivered(balloon.clone()),
            Some(balloon) => Outcome::Delivery {
                balloon: balloon.clone(),
                state: Delivery::Countdown(COUNTDOWN),
            },
        },
    }
}

#[component]
fn ScanPanel(outcome: Outcome, on_close: EventHandler, on_retry: EventHandler) -> Element {
    let (colors, role) = match &outcome {
        Outcome::Delivery {
            state: Delivery::Failed(_),
            ..
        }
        | Outcome::Problem(_) => ("border-red-400 bg-red-50 text-red-900", "alert"),
        Outcome::Delivery { .. } => ("border-green-400 bg-green-50 text-green-900", "status"),
        Outcome::AlreadyDelivered(_) => ("border-orange-400 bg-orange-50 text-orange-900", "alert"),
    };

    rsx! {
        div { class: "flex items-center gap-4 rounded-lg border-2 p-4 text-lg shadow {colors}", role,
            match outcome {
                Outcome::Delivery { balloon, state } => {
                    let (title, detail) = match &state {
                        Delivery::Failed(message) => ("Not delivered", message.clone()),
                        _ => ("Delivering", balloon.location.clone().unwrap_or("no location".into())),
                    };
                    rsx! {
                        BalloonCircle { balloon: balloon.clone() }
                        BalloonText { title, balloon, detail }
                        match state {
                            Delivery::Countdown(left) => rsx! {
                                PanelButton { onclick: on_close, "Cancel ({left}s)" }
                            },
                            Delivery::Sending => rsx! {
                                PanelButton { disabled: true, onclick: on_close, "Delivering…" }
                            },
                            Delivery::Failed(_) => rsx! {
                                PanelButton { onclick: on_retry, "Retry" }
                                PanelButton { onclick: on_close, "✕" }
                            },
                        }
                    }
                }
                Outcome::AlreadyDelivered(balloon) => {
                    let detail = balloon.location.clone().unwrap_or("no location".into());
                    rsx! {
                        BalloonCircle { balloon: balloon.clone() }
                        BalloonText { title: "Already delivered", balloon, detail }
                        PanelButton { onclick: on_close, "✕" }
                    }
                }
                Outcome::Problem(message) => rsx! {
                    div { class: "flex-1 font-semibold", "{message}" }
                    PanelButton { onclick: on_close, "✕" }
                },
            }
        }
    }
}

#[component]
fn PanelButton(
    onclick: EventHandler,
    #[props(default)] disabled: bool,
    children: Element,
) -> Element {
    rsx! {
        button {
            class: "shrink-0 rounded border border-current px-3 py-2 font-semibold disabled:opacity-60",
            disabled,
            onclick: move |_| onclick.call(()),
            {children}
        }
    }
}

#[component]
fn BalloonText(title: String, balloon: Balloon, detail: String) -> Element {
    rsx! {
        div { class: "min-w-0 flex-1",
            div { class: "font-semibold", "{title}: {balloon.problem_label} for {balloon.team_name}" }
            div { class: "text-base", "{detail}" }
        }
    }
}
