use crate::components::{
    BalloonCard, Header, PrintJobCard, ScanBox, StationToggles, StatusDot, ui, use_toasts,
};
use crate::prefs::use_prefs;
use crate::{api, live::use_live_snapshot};
use bode_core::{
    balloon::{Balloon, Ticket},
    print_job::PrintJob,
    snapshot::DomjudgeStatus,
};
use dioxus::prelude::*;
use std::collections::HashSet;

#[derive(Clone, Copy, PartialEq)]
enum Kind {
    Prints,
    Balloons,
}

/// Balloons and print jobs: still to deliver, then delivered. Stays live.
#[component]
pub fn Balloons() -> Element {
    let live = use_live_snapshot()?;
    let snapshot = live.snapshot;
    let admin = use_server_future(api::is_admin)?;
    let admin = matches!(admin(), Some(Ok(true)));
    let view = (use_prefs().view)();
    let toasts = use_toasts();

    let set_delivered = move |balloon: Balloon, delivered: bool| {
        let request = async move {
            if let Err(e) = api::set_delivered(balloon.id, delivered).await {
                toasts.error(api::error_message(&e));
            }
        };
        if delivered {
            spawn(request);
        } else {
            let message = format!(
                "Undoing balloon {} for {}.",
                balloon.problem_label, balloon.team_name
            );
            toasts.cancelable(message, request);
        }
    };

    let print = move |balloon_id: u32| {
        spawn(async move {
            if let Err(e) = api::print_ticket(balloon_id).await {
                toasts.error(api::error_message(&e));
            }
        });
    };

    // One after another, so they queue in balloon order.
    let print_all = move |ids: Vec<u32>| {
        spawn(async move {
            for id in ids {
                if let Err(e) = api::print_ticket(id).await {
                    toasts.error(api::error_message(&e));
                    break;
                }
            }
        });
    };

    // A ticket that just failed gets a toast; the card keeps showing it.
    // `None` until the first snapshot, so old failures don't pop up.
    let mut failed = use_signal(|| None::<HashSet<u32>>);
    use_effect(move || {
        let Some(snapshot) = snapshot() else {
            return;
        };
        let now: HashSet<u32> = snapshot
            .balloons
            .iter()
            .filter(|b| matches!(b.ticket, Ticket::Failed(_)))
            .map(|b| b.id)
            .collect();
        if let Some(before) = failed.peek().as_ref() {
            for balloon in snapshot.balloons.iter().filter(|b| !before.contains(&b.id)) {
                if let Ticket::Failed(error) = &balloon.ticket {
                    toasts.error(format!(
                        "Ticket {} for {} not printed: {error}",
                        balloon.problem_label, balloon.team_name
                    ));
                }
            }
        }
        failed.set(Some(now));
    });

    let set_print_job_delivered = move |job: PrintJob, delivered: bool| {
        let request = async move {
            if let Err(e) = api::set_print_job_delivered(job.id, delivered).await {
                toasts.error(api::error_message(&e));
            }
        };
        if delivered {
            spawn(request);
        } else {
            let message = format!("Undoing print job {} for {}.", job.code(), job.recipient());
            toasts.cancelable(message, request);
        }
    };

    let Some(snapshot) = snapshot() else {
        return rsx! {};
    };
    let connected = (live.connected)();
    let prints_on = snapshot.print_jobs.is_some();

    // With print jobs turned off, the balloons are all there is.
    let kinds: Vec<Kind> = match (prints_on, view.prints_first) {
        (false, _) => vec![Kind::Balloons],
        (true, true) => vec![Kind::Prints, Kind::Balloons],
        (true, false) => vec![Kind::Balloons, Kind::Prints],
    }
    .into_iter()
    .filter(|kind| match kind {
        Kind::Prints => view.prints,
        Kind::Balloons => view.balloons || !prints_on,
    })
    .collect();

    let mut balloons = snapshot.balloons.clone();
    balloons.sort_by_key(|b| b.id);
    // A delivered balloon needs no ticket.
    let failed_tickets: Vec<u32> = balloons
        .iter()
        .filter(|b| !b.done && matches!(b.ticket, Ticket::Failed(_)))
        .map(|b| b.id)
        .collect();
    let mut jobs = snapshot.print_jobs.clone().unwrap_or_default();
    jobs.sort_by_key(|j| j.id);

    let section = |kind: Kind, done: bool| -> Element {
        match kind {
            Kind::Balloons => {
                let list: Vec<Balloon> = balloons
                    .iter()
                    .filter(|b| b.done == done)
                    .cloned()
                    .collect();
                let (title, empty) = if done {
                    ("DELIVERED BALLOONS", "No delivered balloons yet")
                } else {
                    ("BALLOONS", "No balloons to deliver")
                };
                rsx! {
                    ListSection { title, count: list.len(), empty,
                        for balloon in list {
                            BalloonCard {
                                key: "{balloon.id}",
                                on_set_delivered: {
                                    let balloon = balloon.clone();
                                    move |delivered| set_delivered(balloon.clone(), delivered)
                                },
                                on_print: {
                                    let id = balloon.id;
                                    move |_| print(id)
                                },
                                balloon,
                            }
                        }
                    }
                }
            }
            Kind::Prints => {
                let list: Vec<PrintJob> = jobs.iter().filter(|j| j.done == done).cloned().collect();
                let (title, empty) = if done {
                    ("DELIVERED PRINTS", "No delivered prints yet")
                } else {
                    ("PRINTS", "No prints to deliver")
                };
                rsx! {
                    ListSection { title, count: list.len(), empty,
                        for job in list {
                            PrintJobCard {
                                key: "{job.id}",
                                on_set_delivered: {
                                    let job = job.clone();
                                    move |delivered| set_print_job_delivered(job.clone(), delivered)
                                },
                                job,
                            }
                        }
                    }
                }
            }
        }
    };

    rsx! {
        Header {
            if prints_on {
                StationToggles {}
            }
            StatusDot { connected, status: snapshot.status.clone() }
            if admin {
                // A plain link: the browser must ask the server, which sends a lapsed login to the login page.
                a { class: "text-sm text-muted hover:text-fg", href: "/settings", "Settings" }
            }
        }
        main { class: "mx-auto flex max-w-5xl flex-col gap-6 px-6 py-8",
            Banners {
                admin,
                connected,
                status: snapshot.status.clone(),
                frozen: snapshot.frozen,
                held: snapshot.held_problems.clone(),
            }
            if kinds.contains(&Kind::Balloons) && !failed_tickets.is_empty() {
                Banner { tone: Tone::Bad,
                    div { class: "flex items-center justify-between gap-4",
                        "Tickets that failed to print: {failed_tickets.len()}"
                        button {
                            class: ui::BUTTON,
                            r#type: "button",
                            onclick: move |_| print_all(failed_tickets.clone()),
                            "Reprint all failed"
                        }
                    }
                }
            }
            ScanBox {
                balloons: snapshot.balloons.clone(),
                print_jobs: snapshot.print_jobs.clone(),
            }
            div { class: "flex flex-col gap-10",
                for done in [false, true] {
                    for kind in kinds.iter().copied() {
                        {section(kind, done)}
                    }
                }
            }
        }
    }
}

#[component]
fn ListSection(title: String, count: usize, empty: String, children: Element) -> Element {
    rsx! {
        section {
            h2 { class: "mb-3 {ui::HEADING}",
                "{title} "
                span { class: "text-subtle", "({count})" }
            }
            if count == 0 {
                p { class: "text-sm text-subtle italic", "{empty}" }
            } else {
                div { class: "flex flex-col gap-3", {children} }
            }
        }
    }
}

/// What's wrong with the lists, for as long as it lasts, unlike a toast.
#[component]
fn Banners(
    admin: bool,
    connected: bool,
    status: DomjudgeStatus,
    frozen: bool,
    held: Vec<String>,
) -> Element {
    let held = held.join(", ");
    rsx! {
        if !connected {
            Banner { tone: Tone::Bad,
                "Lost the connection to Bode, reconnecting… The lists may be out of date."
            }
        }
        match status {
            DomjudgeStatus::Unconfigured => rsx! {
                Banner { tone: Tone::Warn,
                    "No DOMjudge connection configured. "
                    if admin {
                        a { class: "font-semibold underline", href: "/settings", "Set it up" }
                    } else {
                        "Ask an admin to set it up."
                    }
                }
            },
            DomjudgeStatus::Error(e) => rsx! {
                Banner { tone: Tone::Bad, "DOMjudge: {e}. The balloons shown are the last ones Bode got." }
            },
            DomjudgeStatus::Ok => rsx! {},
        }
        if !held.is_empty() {
            Banner { tone: Tone::Info,
                "Balloons of problem {held} are held back until their first solve is certain: an earlier submission has no verdict yet."
            }
        }
        if frozen {
            Banner { tone: Tone::Info,
                "🧊 The scoreboard is frozen. Keep delivering balloons: new results are published at the end of the contest."
            }
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
enum Tone {
    Bad,
    Warn,
    Info,
}

#[component]
fn Banner(tone: Tone, children: Element) -> Element {
    let colors = match tone {
        Tone::Bad => "border-bad-line bg-bad-bg text-bad-fg",
        Tone::Warn => "border-warn-line bg-warn-bg text-warn-fg",
        Tone::Info => "border-info-line bg-info-bg text-info-fg",
    };
    rsx! {
        div { class: "rounded-lg border px-4 py-3 text-sm font-medium {colors}", {children} }
    }
}
