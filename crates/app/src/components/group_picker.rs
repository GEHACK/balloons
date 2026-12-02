use bode_core::domjudge::Group;
use dioxus::prelude::*;

/// Picks DOMjudge group ids: the chosen ones as chips, and a text field whose
/// list of `groups` unfolds on focus or click and narrows as you type. Enter
/// takes the first match, or the typed text as an id, so it also works without
/// the list. The list folds up after each pick.
#[component]
pub fn GroupPicker(
    /// Labels the text field.
    label: String,
    selected: Signal<Vec<String>>,
    /// `None` when the groups couldn't be loaded.
    groups: Option<Vec<Group>>,
) -> Element {
    let mut text = use_signal(String::new);
    let mut open = use_signal(|| false);
    let groups = groups.unwrap_or_default();

    let query = text().trim().to_lowercase();
    let matches: Vec<Group> = groups
        .iter()
        .filter(|g| !selected.read().contains(&g.id))
        .filter(|g| {
            query.is_empty()
                || g.id.to_lowercase().contains(&query)
                || g.name.to_lowercase().contains(&query)
        })
        .cloned()
        .collect();

    let mut add = move |id: String| {
        let id = id.trim().to_string();
        if !id.is_empty() && !selected.read().contains(&id) {
            selected.write().push(id);
        }
        text.set(String::new());
        // An open list covers the fields below it.
        open.set(false);
    };
    let first_match = matches.first().map(|g| g.id.clone());

    rsx! {
        div { class: "flex flex-col gap-2",
            if !selected.read().is_empty() {
                div { class: "flex flex-wrap gap-2",
                    for id in selected.read().iter().cloned() {
                        Chip {
                            key: "{id}",
                            group: groups.iter().find(|g| g.id == id).cloned(),
                            on_remove: {
                                let id = id.clone();
                                move |_| selected.retain(|s| *s != id)
                            },
                            id,
                        }
                    }
                }
            }
            div { class: "relative",
                input {
                    class: "w-full rounded border border-gray-400 px-3 py-2",
                    aria_label: "{label}",
                    placeholder: "Type a group name or id",
                    value: "{text}",
                    onfocus: move |_| open.set(true),
                    onclick: move |_| open.set(true),
                    onblur: move |_| open.set(false),
                    oninput: move |e| {
                        text.set(e.value());
                        open.set(true);
                    },
                    onkeydown: move |e| {
                        if e.key() == Key::Enter {
                            e.prevent_default();
                            let typed = text();
                            add(first_match.clone().unwrap_or(typed));
                        } else if e.key() == Key::Escape {
                            open.set(false);
                        }
                    },
                }
                if open() && !matches.is_empty() {
                    ul {
                        class: "absolute z-10 mt-1 max-h-64 w-full overflow-auto rounded border border-gray-300 bg-white shadow",
                        role: "listbox",
                        for group in matches {
                            li {
                                key: "{group.id}",
                                class: "flex cursor-pointer items-baseline gap-2 px-3 py-2 hover:bg-blue-50",
                                role: "option",
                                // Before the blur that closes the list.
                                onmousedown: {
                                    let id = group.id.clone();
                                    move |e: MouseEvent| {
                                        e.prevent_default();
                                        add(id.clone());
                                    }
                                },
                                span { "{group.name}" }
                                span { class: "text-sm text-gray-500", "{group.id}" }
                                if group.hidden {
                                    span { class: "ml-auto text-xs text-gray-500", "hidden in DOMjudge" }
                                }
                            }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn Chip(id: String, group: Option<Group>, on_remove: EventHandler) -> Element {
    let (name, unknown) = match &group {
        Some(g) => (g.name.clone(), false),
        None => (id.clone(), true),
    };
    rsx! {
        span {
            class: "flex items-center gap-1 rounded-full bg-gray-200 py-1 pr-1 pl-3 text-sm",
            class: if unknown { "bg-orange-100 text-orange-900" },
            title: if unknown { "Not a group of this contest" } else { "{id}" },
            "{name}"
            if unknown {
                span { class: "text-xs", "(unknown)" }
            }
            button {
                class: "rounded-full px-2 hover:bg-gray-300",
                r#type: "button",
                aria_label: "Remove {name}",
                onclick: move |_| on_remove.call(()),
                "✕"
            }
        }
    }
}
