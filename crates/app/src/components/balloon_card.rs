use bode_core::balloon::{Balloon, Ticket};
use dioxus::prelude::*;

/// One balloon to deliver. `on_set_delivered` gets the state the runner asks
/// for: `true` to deliver, `false` to undo. `on_print` prints its ticket.
#[component]
pub fn BalloonCard(
    balloon: Balloon,
    on_set_delivered: EventHandler<bool>,
    on_print: EventHandler,
) -> Element {
    let printing = balloon.ticket == Ticket::Printing;
    let location = balloon.location.as_deref().unwrap_or("no location");

    rsx! {
        div { class: "flex items-center gap-4 rounded-lg border border-gray-200 bg-white p-4 shadow-sm",
            class: if balloon.done { "opacity-60" },
            BalloonCircle { balloon: balloon.clone() }
            div { class: "min-w-0 flex-1",
                div { class: "flex items-center gap-2",
                    span { class: "truncate font-semibold", "{balloon.team_name}" }
                    if balloon.first_solve {
                        span { class: "rounded bg-yellow-300 px-2 py-0.5 text-xs font-bold", "first solve" }
                    }
                }
                div { class: "text-sm text-gray-600", "{location}" }
                TicketLine { ticket: balloon.ticket.clone() }
            }
            button {
                class: "rounded border border-gray-400 px-3 py-2 text-sm disabled:opacity-50",
                disabled: printing,
                onclick: move |_| on_print.call(()),
                if balloon.ticket == Ticket::NotPrinted { "Print" } else { "Reprint" }
            }
            if balloon.done {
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

#[component]
fn TicketLine(ticket: Ticket) -> Element {
    match ticket {
        Ticket::NotPrinted => rsx! { div { class: "text-sm text-gray-600", "ticket not printed" } },
        Ticket::Printing => rsx! { div { class: "text-sm text-gray-600", "printing ticket…" } },
        Ticket::Printed(at) => {
            rsx! { div { class: "text-sm text-gray-600", "ticket printed {at}" } }
        }
        Ticket::Failed(error) => rsx! {
            div { class: "text-sm font-semibold text-red-700", "ticket not printed: {error}" }
        },
    }
}

/// The problem's colour with its label.
#[component]
pub fn BalloonCircle(balloon: Balloon) -> Element {
    let text = text_color(&balloon.problem_rgb);
    rsx! {
        div {
            class: "flex size-14 shrink-0 items-center justify-center rounded-full text-2xl font-bold",
            style: "background-color: {balloon.problem_rgb}; color: {text}",
            "{balloon.problem_label}"
        }
    }
}

/// Black or white, whichever reads better on the `#rrggbb` background.
fn text_color(rgb: &str) -> &'static str {
    let channel = |i: usize| {
        rgb.get(i..i + 2)
            .and_then(|hex| u8::from_str_radix(hex, 16).ok())
            .map_or(0.0, f32::from)
    };
    let luminance = 0.299 * channel(1) + 0.587 * channel(3) + 0.114 * channel(5);
    if luminance > 150.0 { "black" } else { "white" }
}
