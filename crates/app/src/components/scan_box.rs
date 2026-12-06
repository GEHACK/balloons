//! The scan box: a barcode scanner types a code and Enter. Every scan opens a
//! panel below the box; a delivery waits a few seconds so a mistaken scan can
//! be cancelled before anything is recorded.

use super::{BalloonCircle, PrintJobCircle, ui};
use crate::api;
use bode_core::balloon::Balloon;
use bode_core::print_job::PrintJob;
use bode_core::scan::{self, Code};
use dioxus::core::spawn_forever;
use dioxus::logger::tracing::warn;
use dioxus::prelude::*;
use gloo_timers::future::sleep;
use std::cell::RefCell;
use std::collections::HashMap;
use std::rc::Rc;
use std::time::Duration;

/// Seconds a scanned item waits before it's marked delivered.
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

/// What a code can deliver.
#[derive(Clone, PartialEq)]
enum Item {
    Balloon(Balloon),
    PrintJob(PrintJob),
}

impl Item {
    fn code(&self) -> Code {
        match self {
            Item::Balloon(b) => Code::Balloon(b.id),
            Item::PrintJob(j) => Code::PrintJob(j.id),
        }
    }

    /// "A for Team" or "print job P3 for Team".
    fn name(&self) -> String {
        match self {
            Item::Balloon(b) => format!("{} for {}", b.problem_label, b.team_name),
            Item::PrintJob(j) => format!("print job {} for {}", j.code(), j.recipient()),
        }
    }

    /// Where it goes, or when it came in.
    fn detail(&self) -> String {
        match self {
            Item::Balloon(b) => b.location.clone().unwrap_or("no location".into()),
            Item::PrintJob(j) => match &j.ip {
                Some(ip) if j.team_name.is_some() => format!("machine {ip}"),
                _ => format!("received {}", j.received_at),
            },
        }
    }
}

#[derive(Clone, PartialEq)]
enum Outcome {
    Delivery { item: Item, state: Delivery },
    AlreadyDelivered(Item),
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

/// Panel ids of deliveries still counting down, with what they deliver.
type Pending = Rc<RefCell<HashMap<u64, Code>>>;

/// `balloons` and `print_jobs` are what a scanned code is looked up in;
/// `print_jobs` is `None` while they are turned off.
#[component]
pub fn ScanBox(balloons: Vec<Balloon>, print_jobs: Option<Vec<PrintJob>>) -> Element {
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
            for (_, code) in pending.borrow_mut().drain() {
                spawn_forever(async move {
                    if let Err(e) = send(code).await {
                        warn!("delivering {code:?}: {}", api::error_message(&e));
                    }
                });
            }
        }
    });

    let countdown = {
        let pending = pending.clone();
        move |id: u64, code: Code| {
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
                    deliver(scans, id, code).await;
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
            let outcome = outcome(text, &balloons, print_jobs.as_deref());
            let scanned = match &outcome {
                Outcome::Delivery { item, .. } => Some(item.code()),
                _ => None,
            };
            if let Some(scanned) = scanned
                && in_progress(&scans.read(), scanned)
            {
                return; // the scanner read the same code twice
            }
            // A new scan replaces warnings and errors, including a failed
            // delivery of the item scanned again.
            scans.retain(|s| match &s.outcome {
                Outcome::Delivery { item, .. } => Some(item.code()) != scanned,
                _ => false,
            });
            let id = next_id();
            next_id += 1;
            if let Some(scanned) = scanned {
                pending.borrow_mut().insert(id, scanned);
                spawn(countdown(id, scanned));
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
            form {
                class: "flex items-center gap-3 px-4 py-3 {ui::PANEL}",
                onsubmit: submit,
                label { r#for: "scan-input", class: "shrink-0 {ui::HEADING}", "SCAN" }
                input {
                    id: "scan-input",
                    class: "flex-1 text-sm {ui::INPUT}",
                    placeholder: "Scan a balloon ticket or print cover sheet (or type its code and press Enter)",
                    spellcheck: "false",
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
                        if let Outcome::Delivery { item, .. } = &scan.outcome {
                            spawn(deliver(scans, scan.id, item.code()));
                        }
                    },
                }
            }
        }
    }
}

/// Sends the delivery; the panel goes on success and offers a retry on failure.
async fn deliver(mut scans: Signal<Vec<Scan>>, id: u64, code: Code) {
    set_state(scans, id, Delivery::Sending);
    match send(code).await {
        Ok(()) => scans.retain(|s| s.id != id),
        Err(e) => set_state(scans, id, Delivery::Failed(api::error_message(&e))),
    }
}

async fn send(code: Code) -> Result<(), ServerFnError> {
    match code {
        Code::Balloon(id) => api::set_delivered(id, true).await,
        Code::PrintJob(id) => api::set_print_job_delivered(id, true).await,
    }
}

fn set_state(mut scans: Signal<Vec<Scan>>, id: u64, new: Delivery) {
    for scan in scans.write().iter_mut().filter(|s| s.id == id) {
        if let Outcome::Delivery { state, .. } = &mut scan.outcome {
            *state = new.clone();
        }
    }
}

/// Whether the item is already counting down or being sent.
fn in_progress(scans: &[Scan], code: Code) -> bool {
    scans.iter().any(|s| {
        matches!(&s.outcome, Outcome::Delivery { item, state }
            if item.code() == code && !matches!(state, Delivery::Failed(_)))
    })
}

fn outcome(text: &str, balloons: &[Balloon], print_jobs: Option<&[PrintJob]>) -> Outcome {
    let found = match scan::parse(text) {
        None => {
            return Outcome::Problem(format!("\"{text}\" is not a Bode code. Scan it again."));
        }
        Some(Code::Balloon(id)) => balloons
            .iter()
            .find(|b| b.id == id)
            .map(|b| (Item::Balloon(b.clone()), b.done))
            .ok_or(format!(
                "There's no balloon B{id}. Scan the ticket again, or deliver it from the list."
            )),
        Some(Code::PrintJob(id)) => {
            let Some(print_jobs) = print_jobs else {
                return Outcome::Problem(format!(
                    "P{id} is a print job, and print jobs are turned off in the settings."
                ));
            };
            print_jobs
            .iter()
            .find(|j| j.id == id)
            .map(|j| (Item::PrintJob(j.clone()), j.done))
            .ok_or(format!(
                "There's no print job P{id}. Scan the cover sheet again, or deliver it from the list."
            ))
        }
    };
    match found {
        Err(message) => Outcome::Problem(message),
        Ok((item, true)) => Outcome::AlreadyDelivered(item),
        Ok((item, false)) => Outcome::Delivery {
            item,
            state: Delivery::Countdown(COUNTDOWN),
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
        | Outcome::Problem(_) => ("border-bad-line bg-bad-bg text-bad-fg", "alert"),
        Outcome::Delivery { .. } => ("border-ok-line bg-ok-bg text-ok-fg", "status"),
        Outcome::AlreadyDelivered(_) => ("border-warn-line bg-warn-bg text-warn-fg", "alert"),
    };

    rsx! {
        div {
            class: "flex items-center gap-4 rounded-lg border px-4 py-3 {colors}",
            role,
            match outcome {
                Outcome::Delivery { item, state } => {
                    let (title, detail) = match &state {
                        Delivery::Failed(message) => ("Not delivered", message.clone()),
                        _ => ("Delivering", item.detail()),
                    };
                    rsx! {
                        ItemCircle { item: item.clone() }
                        ItemText { title, item, detail }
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
                Outcome::AlreadyDelivered(item) => rsx! {
                    ItemCircle { item: item.clone() }
                    ItemText { title: "Already delivered", detail: item.detail(), item }
                    PanelButton { onclick: on_close, "✕" }
                },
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
            class: "shrink-0 rounded-md border border-current px-3 py-1.5 text-sm font-semibold hover:bg-current/10 disabled:opacity-60",
            disabled,
            onclick: move |_| onclick.call(()),
            {children}
        }
    }
}

#[component]
fn ItemCircle(item: Item) -> Element {
    match item {
        Item::Balloon(balloon) => rsx! {
            BalloonCircle { balloon }
        },
        Item::PrintJob(_) => rsx! {
            PrintJobCircle {}
        },
    }
}

#[component]
fn ItemText(title: String, item: Item, detail: String) -> Element {
    rsx! {
        div { class: "min-w-0 flex-1",
            div { class: "font-semibold", "{title}: {item.name()}" }
            div { class: "text-sm opacity-80", "{detail}" }
        }
    }
}
