use super::ui;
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
    let ticket = match &balloon.ticket {
        Ticket::NotPrinted => "ticket not printed".to_string(),
        Ticket::Printing => "printing ticket…".to_string(),
        Ticket::Printed(at) => format!("ticket printed {at}"),
        Ticket::Failed(_) => "ticket failed".to_string(),
    };

    rsx! {
        div {
            class: "flex items-center gap-4 px-4 py-3 {ui::PANEL}",
            class: if balloon.done { "opacity-60" },
            BalloonCircle { balloon: balloon.clone() }
            div { class: "min-w-0 flex-1",
                div { class: "flex items-center gap-2",
                    span { class: "truncate font-semibold", "{balloon.team_name}" }
                    if balloon.first_solve {
                        span { class: "rounded bg-amber-400 px-2 py-0.5 text-xs font-bold text-zinc-900",
                            "first solve"
                        }
                    }
                }
                div { class: "text-sm text-muted", "{location} · {ticket}" }
                if let Ticket::Failed(error) = &balloon.ticket {
                    div { class: "text-sm font-medium text-bad-fg", "{error}" }
                }
            }
            div { class: "flex shrink-0 items-center gap-2",
                button {
                    class: ui::BUTTON,
                    disabled: printing,
                    title: "Print this ticket (again, if the first got lost)",
                    onclick: move |_| on_print.call(()),
                    if balloon.ticket == Ticket::NotPrinted {
                        "Print"
                    } else {
                        "Reprint"
                    }
                }
                if balloon.done {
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
}

/// The problem's colour with its label.
#[component]
pub fn BalloonCircle(balloon: Balloon) -> Element {
    let text = text_color(&balloon.problem_rgb);
    rsx! {
        div {
            class: "flex size-10 shrink-0 items-center justify-center rounded-full font-bold shadow ring-1 ring-black/20",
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
