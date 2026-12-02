use crate::{Route, api, components::use_toasts};
use bode_core::settings::{DomjudgeConnection, PrinterSettings};
use dioxus::prelude::*;

#[component]
pub fn Settings() -> Element {
    let current = use_server_future(api::domjudge_connection)?;
    let printer = use_server_future(api::printer_settings)?;
    let print_jobs = use_server_future(api::print_jobs_enabled)?;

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
            match printer() {
                Some(Ok(current)) => rsx! { PrinterForm { current } },
                Some(Err(e)) => {
                    let message = api::error_message(&e);
                    rsx! { p { class: "text-red-800", "Can't load the printer settings: {message}" } }
                }
                None => rsx! {},
            }
            match print_jobs() {
                Some(Ok(enabled)) => rsx! { PrintJobsForm { enabled } },
                Some(Err(e)) => {
                    let message = api::error_message(&e);
                    rsx! { p { class: "text-red-800", "Can't load the print job settings: {message}" } }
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

#[component]
fn PrinterForm(current: PrinterSettings) -> Element {
    let toasts = use_toasts();
    let mut address = use_signal(|| current.address.clone());
    let mut width_dots = use_signal(|| current.width_dots);
    let mut auto_print = use_signal(|| current.auto_print);
    let mut saving = use_signal(|| false);

    let save = move |event: FormEvent| async move {
        event.prevent_default();
        let settings = PrinterSettings {
            address: address(),
            width_dots: width_dots(),
            auto_print: auto_print(),
        }
        .normalized();
        if let Err(problem) = settings.validate() {
            toasts.error(problem);
            return;
        }
        saving.set(true);
        match api::set_printer_settings(settings).await {
            Ok(()) => toasts.info("Printer settings saved."),
            Err(e) => toasts.error(api::error_message(&e)),
        };
        saving.set(false);
    };

    rsx! {
        form { class: "flex flex-col gap-3 rounded-lg border border-gray-200 bg-white p-4 shadow-sm",
            onsubmit: save,
            h2 { class: "text-lg font-semibold", "Printer" }
            Field { label: "Address", hint: "An ESC/POS network printer, host or host:port (port 9100 if left out)",
                input { class: INPUT, value: "{address}", placeholder: "printer.local:9100",
                    oninput: move |e| address.set(e.value()),
                }
            }
            Field { label: "Paper width",
                select { class: INPUT,
                    onchange: move |e| {
                        if let Ok(dots) = e.value().parse() {
                            width_dots.set(dots);
                        }
                    },
                    for (dots, name) in [(576_u16, "80 mm (576 dots)"), (384, "58 mm (384 dots)")] {
                        option { value: "{dots}", selected: width_dots() == dots, "{name}" }
                    }
                }
            }
            label { class: "flex items-center gap-2",
                input { r#type: "checkbox", checked: auto_print(),
                    onchange: move |e| auto_print.set(e.checked()),
                }
                span { class: "font-medium", "Print a ticket for every new balloon" }
            }
            p { class: "text-sm text-gray-600",
                "Balloons already in the list when you turn this on are not printed; use Print on their card."
            }
            button { class: "self-start rounded bg-blue-700 px-4 py-2 font-semibold text-white disabled:opacity-50",
                r#type: "submit",
                disabled: saving(),
                if saving() { "Saving…" } else { "Save" }
            }
        }
    }
}

/// Whether Bode registers team prints from its webhook (cuproxy).
#[component]
fn PrintJobsForm(enabled: bool) -> Element {
    let toasts = use_toasts();
    let mut enabled = use_signal(|| enabled);
    let mut saving = use_signal(|| false);

    let save = move |event: FormEvent| async move {
        event.prevent_default();
        saving.set(true);
        match api::set_print_jobs_enabled(enabled()).await {
            Ok(()) => toasts.info("Print job settings saved."),
            Err(e) => toasts.error(api::error_message(&e)),
        };
        saving.set(false);
    };

    rsx! {
        form { class: "flex flex-col gap-3 rounded-lg border border-gray-200 bg-white p-4 shadow-sm",
            onsubmit: save,
            h2 { class: "text-lg font-semibold", "Print jobs" }
            label { class: "flex items-center gap-2",
                input { r#type: "checkbox", checked: enabled(),
                    onchange: move |e| enabled.set(e.checked()),
                }
                span { class: "font-medium", "Register team print jobs" }
            }
            p { class: "text-sm text-gray-600",
                "Print jobs come in through cuproxy's webhook, POST /api/print-jobs. When this is off, "
                "their cover sheets get no barcode, and the print job list is hidden. Jobs registered "
                "earlier come back when you turn it on again."
            }
            button { class: "self-start rounded bg-blue-700 px-4 py-2 font-semibold text-white disabled:opacity-50",
                r#type: "submit",
                disabled: saving(),
                if saving() { "Saving…" } else { "Save" }
            }
        }
    }
}
