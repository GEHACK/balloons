use super::ui;
use bode_core::print_job::PrintJob;
use dioxus::prelude::*;

/// One team print to deliver. `on_set_delivered` gets the state the runner
/// asks for: `true` to deliver, `false` to undo.
#[component]
pub fn PrintJobCard(job: PrintJob, on_set_delivered: EventHandler<bool>) -> Element {
    let machine = match (&job.team_name, &job.ip) {
        (Some(_), Some(ip)) => format!("machine {ip} · "),
        _ => String::new(),
    };
    rsx! {
        div {
            class: "flex items-center gap-4 px-4 py-3 {ui::PANEL}",
            class: if job.done { "opacity-60" },
            PrintJobCircle {}
            div { class: "min-w-0 flex-1",
                div { class: "truncate font-semibold", "{job.recipient()}" }
                div { class: "text-sm text-muted",
                    "{job.code()} · {machine}received {job.received_at}"
                }
            }
            if job.done {
                button {
                    class: ui::BUTTON,
                    onclick: move |_| on_set_delivered.call(false),
                    "Undo"
                }
            } else {
                button {
                    class: ui::BUTTON_OK,
                    onclick: move |_| on_set_delivered.call(true),
                    "Deliver"
                }
            }
        }
    }
}

/// Stands in for [`super::BalloonCircle`] next to a print job.
#[component]
pub fn PrintJobCircle() -> Element {
    rsx! {
        div { class: "flex size-10 shrink-0 items-center justify-center rounded-md bg-zinc-200 text-lg text-zinc-900 shadow ring-1 ring-black/20",
            "🖨"
        }
    }
}
