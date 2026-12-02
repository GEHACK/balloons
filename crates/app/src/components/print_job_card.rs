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
            class: "flex items-center gap-4 rounded-lg border border-gray-200 bg-white p-4 shadow-sm",
            class: if job.done { "opacity-60" },
            PrintJobCircle {}
            div { class: "min-w-0 flex-1",
                div { class: "truncate font-semibold", "{job.recipient()}" }
                div { class: "text-sm text-gray-600",
                    "{job.code()} · {machine}received {job.received_at}"
                }
            }
            if job.done {
                button {
                    class: "rounded border border-gray-400 px-3 py-2 text-sm",
                    onclick: move |_| on_set_delivered.call(false),
                    "Undo"
                }
            } else {
                button {
                    class: "rounded bg-green-600 px-3 py-2 font-semibold text-white",
                    onclick: move |_| on_set_delivered.call(true),
                    "Delivered"
                }
            }
        }
    }
}

/// Stands in for [`super::BalloonCircle`] next to a print job.
#[component]
pub fn PrintJobCircle() -> Element {
    rsx! {
        div { class: "flex size-14 shrink-0 items-center justify-center rounded-full bg-gray-700 text-2xl font-bold text-white",
            "P"
        }
    }
}
