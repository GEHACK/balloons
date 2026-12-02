use crate::components::{BalloonCard, ScanBox, use_toasts};
use crate::{Route, api, live::use_live_snapshot};
use bode_core::{
    balloon::{Balloon, Ticket},
    snapshot::DomjudgeStatus,
};
use dioxus::prelude::*;
use std::collections::HashSet;

/// All balloons, still to deliver first. Stays live.
#[component]
pub fn Balloons() -> Element {
    let snapshot = use_live_snapshot()?;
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

    let Some(snapshot) = snapshot() else {
        return rsx! {};
    };
    let mut balloons = snapshot.balloons;
    let scannable = balloons.clone();
    balloons.sort_by_key(|b| (b.done, b.id));

    rsx! {
        main { class: "mx-auto flex max-w-xl flex-col gap-3 p-4",
            header { class: "flex items-baseline justify-between",
                h1 { class: "text-2xl font-bold", "Balloons" }
                Link { class: "text-blue-700 hover:underline", to: Route::Settings {}, "Settings" }
            }
            ScanBox { balloons: scannable }
            match snapshot.status {
                DomjudgeStatus::Unconfigured => rsx! {
                    Banner {
                        "No DOMjudge connection configured. "
                        Link { class: "font-semibold underline", to: Route::Settings {}, "Set it up" }
                    }
                },
                DomjudgeStatus::Error(e) => rsx! { Banner { "DOMjudge: {e}" } },
                DomjudgeStatus::Ok => rsx! {},
            }
            for balloon in balloons {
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

/// DOMjudge's state: shown for as long as it lasts, unlike a toast.
#[component]
fn Banner(children: Element) -> Element {
    rsx! {
        div { class: "rounded border border-red-300 bg-red-50 p-3 text-red-800", {children} }
    }
}
