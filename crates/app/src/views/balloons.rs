use crate::components::{BalloonCard, use_toasts};
use crate::{api, live::use_live_snapshot};
use bode_core::{balloon::Balloon, snapshot::DomjudgeStatus};
use dioxus::prelude::*;

/// All balloons, still to deliver first. Stays live.
#[component]
pub fn Balloons() -> Element {
    let snapshot = use_live_snapshot()?;
    let toasts = use_toasts();

    let set_delivered = move |balloon: Balloon, delivered: bool| {
        let request = async move {
            if let Err(e) = api::set_delivered(balloon.id, delivered).await {
                toasts.error(e.to_string());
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

    let Some(snapshot) = snapshot() else {
        return rsx! {};
    };
    let mut balloons = snapshot.balloons;
    balloons.sort_by_key(|b| (b.done, b.id));

    rsx! {
        main { class: "mx-auto flex max-w-xl flex-col gap-3 p-4 pb-24",
            h1 { class: "text-2xl font-bold", "Balloons" }
            match snapshot.status {
                DomjudgeStatus::Unconfigured => rsx! { Banner { "No DOMjudge connection configured." } },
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
