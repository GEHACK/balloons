use crate::{Route, api, components::use_toasts};
use bode_core::settings::DomjudgeConnection;
use dioxus::prelude::*;

#[component]
pub fn Settings() -> Element {
    let current = use_server_future(api::domjudge_connection)?;

    rsx! {
        main { class: "mx-auto flex max-w-xl flex-col gap-4 p-4",
            header { class: "flex items-baseline justify-between",
                h1 { class: "text-2xl font-bold", "Settings" }
                Link { class: "text-blue-700 hover:underline", to: Route::Balloons {}, "Back to balloons" }
            }
            match current() {
                Some(Ok(current)) => rsx! { DomjudgeForm { current } },
                Some(Err(e)) => {
                    let message = api::error_message(&e);
                    rsx! { p { class: "text-red-800", "Can't load the settings: {message}" } }
                }
                None => rsx! {},
            }
        }
    }
}

/// `current` is `None` before the first save; then a password is required.
#[component]
fn DomjudgeForm(current: Option<DomjudgeConnection>) -> Element {
    let toasts = use_toasts();
    let configured = current.is_some();
    let initial = current.unwrap_or_default();
    let mut base_url = use_signal(|| initial.base_url.clone());
    let mut user = use_signal(|| initial.user.clone());
    let mut contest_id = use_signal(|| initial.contest_id.clone());
    let mut password = use_signal(String::new);
    let mut saving = use_signal(|| false);

    let save = move |event: FormEvent| async move {
        event.prevent_default();
        let connection = DomjudgeConnection {
            base_url: base_url(),
            user: user(),
            contest_id: contest_id(),
        }
        .normalized();
        if let Err(problem) = connection.validate() {
            toasts.error(problem);
            return;
        }
        saving.set(true);
        let new_password = Some(password()).filter(|p| !p.is_empty());
        match api::set_domjudge_connection(connection, new_password).await {
            Ok(()) => {
                password.set(String::new());
                toasts.info("DOMjudge connection saved.");
            }
            Err(e) => {
                toasts.error(api::error_message(&e));
            }
        }
        saving.set(false);
    };

    rsx! {
        form { class: "flex flex-col gap-3 rounded-lg border border-gray-200 bg-white p-4 shadow-sm",
            onsubmit: save,
            h2 { class: "text-lg font-semibold", "DOMjudge connection" }
            Field { label: "URL", hint: "Without /api, e.g. https://judge.example.com",
                input { class: INPUT, r#type: "url", value: "{base_url}",
                    oninput: move |e| base_url.set(e.value()),
                }
            }
            Field { label: "Username",
                input { class: INPUT, value: "{user}", autocomplete: "username",
                    oninput: move |e| user.set(e.value()),
                }
            }
            Field { label: "Password",
                hint: if configured { "Leave empty to keep the current password." },
                input { class: INPUT, r#type: "password", value: "{password}",
                    autocomplete: "new-password",
                    placeholder: if configured { "unchanged" } else { "required" },
                    oninput: move |e| password.set(e.value()),
                }
            }
            Field { label: "Contest id", hint: "The contest's external id, e.g. demo",
                input { class: INPUT, value: "{contest_id}",
                    oninput: move |e| contest_id.set(e.value()),
                }
            }
            button { class: "self-start rounded bg-blue-700 px-4 py-2 font-semibold text-white disabled:opacity-50",
                r#type: "submit",
                disabled: saving(),
                if saving() { "Saving…" } else { "Save" }
            }
        }
    }
}

const INPUT: &str = "rounded border border-gray-300 px-3 py-2";

#[component]
fn Field(label: String, hint: Option<String>, children: Element) -> Element {
    rsx! {
        label { class: "flex flex-col gap-1",
            span { class: "font-medium", "{label}" }
            {children}
            if let Some(hint) = hint {
                span { class: "text-sm text-gray-600", "{hint}" }
            }
        }
    }
}
