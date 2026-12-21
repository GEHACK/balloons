use crate::Route;
use crate::prefs::{View, use_prefs};
use bode_core::snapshot::DomjudgeStatus;
use dioxus::prelude::*;

/// The bar on every page. `children` go before the theme and log out buttons.
#[component]
pub fn Header(children: Element) -> Element {
    rsx! {
        header { class: "border-b border-line",
            div { class: "mx-auto flex h-16 max-w-5xl items-center justify-between gap-4 px-6",
                Link {
                    class: "flex items-center gap-2 text-lg font-bold",
                    to: Route::Balloons {},
                    span { "🎈" }
                    span { "Bode" }
                }
                div { class: "flex items-center gap-4",
                    {children}
                    ThemeToggle {}
                    form { method: "post", action: "/logout",
                        button { class: "text-sm text-muted hover:text-fg", r#type: "submit", "Log out" }
                    }
                }
            }
        }
    }
}

#[component]
fn ThemeToggle() -> Element {
    let prefs = use_prefs();
    let (icon, title) = if (prefs.light)() {
        ("🌙", "Switch to dark mode")
    } else {
        ("☀️", "Switch to light mode")
    };
    rsx! {
        button {
            class: "rounded-md border border-edge bg-raised/60 px-2 py-1 text-sm hover:bg-raised",
            r#type: "button",
            title,
            aria_label: title,
            onclick: move |_| prefs.toggle_theme(),
            "{icon}"
        }
    }
}

/// Which lists this station shows, and which comes first.
#[component]
pub fn StationToggles() -> Element {
    let prefs = use_prefs();
    let view = (prefs.view)();
    rsx! {
        div {
            class: "flex items-center gap-0.5 rounded-md border border-edge bg-panel/60 p-0.5",
            role: "group",
            aria_label: "Which lists this station shows",
            ToggleButton {
                pressed: view.prints,
                // One list always stays.
                disabled: view.prints && !view.balloons,
                title: "Show print jobs",
                onclick: move |_| {
                    prefs
                        .set_view(View {
                            prints: !view.prints,
                            ..view
                        })
                },
                "🖨 Prints"
            }
            ToggleButton {
                pressed: view.balloons,
                disabled: view.balloons && !view.prints,
                title: "Show balloons",
                onclick: move |_| {
                    prefs
                        .set_view(View {
                            balloons: !view.balloons,
                            ..view
                        })
                },
                "🎈 Balloons"
            }
            button {
                class: "rounded px-2 py-1 text-sm text-muted hover:text-fg disabled:cursor-default disabled:opacity-30",
                r#type: "button",
                disabled: !(view.prints && view.balloons),
                title: "Swap which list comes first",
                aria_label: "Swap which list comes first",
                onclick: move |_| {
                    prefs
                        .set_view(View {
                            prints_first: !view.prints_first,
                            ..view
                        })
                },
                "⇅"
            }
        }
    }
}

#[component]
fn ToggleButton(
    pressed: bool,
    disabled: bool,
    title: String,
    onclick: EventHandler,
    children: Element,
) -> Element {
    rsx! {
        button {
            class: "rounded px-2 py-1 text-sm text-subtle hover:text-fg disabled:cursor-default aria-pressed:bg-raised aria-pressed:text-fg",
            r#type: "button",
            aria_pressed: pressed,
            disabled,
            title,
            onclick: move |_| onclick.call(()),
            {children}
        }
    }
}

/// How fresh the lists are: live, or why not.
#[component]
pub fn StatusDot(connected: bool, status: DomjudgeStatus) -> Element {
    let (dot, text) = match (connected, status) {
        (false, _) => ("bg-red-500 animate-pulse", "Reconnecting…"),
        (true, DomjudgeStatus::Unconfigured) => ("bg-amber-500", "Not configured"),
        (true, DomjudgeStatus::Error(_)) => ("bg-red-500", "DOMjudge error"),
        (true, DomjudgeStatus::Ok) => ("bg-emerald-500", "Live"),
    };
    rsx! {
        div { class: "flex items-center gap-2 text-sm text-muted",
            span { class: "size-2 rounded-full {dot}" }
            span { "{text}" }
        }
    }
}
