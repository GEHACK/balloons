use crate::components::{GroupPicker, Header, ui, use_toasts};
use crate::{Route, api};
use bode_core::map::{MapSettings, MapUrl};
use bode_core::settings::{DomjudgeConnection, GroupFilters, PrinterSettings, TicketTemplate};
use dioxus::prelude::*;

#[component]
pub fn Settings() -> Element {
    let current = use_server_future(api::domjudge_connection)?;
    let printer = use_server_future(api::printer_settings)?;
    let filters = use_server_future(api::group_filters)?;
    let print_jobs = use_server_future(api::print_jobs_enabled)?;
    let map = use_server_future(api::map_settings)?;
    let ticket_template = use_server_future(api::ticket_template)?;
    // Bumped when the connection is saved, so the group list loads from the new one.
    let connection_saved = use_signal(|| 0u32);

    rsx! {
        Header {
            Link {
                class: "text-sm text-muted hover:text-fg",
                to: Route::Balloons {},
                "Back to balloons"
            }
        }
        main { class: "mx-auto flex max-w-xl flex-col gap-4 px-6 py-8",
            h1 { class: "text-xl font-bold", "Settings" }
            match current() {
                Some(Ok(current)) => rsx! {
                    DomjudgeForm { current, connection_saved }
                },
                Some(Err(e)) => load_error("settings", &e),
                None => rsx! {},
            }
            match filters() {
                Some(Ok(current)) => rsx! {
                    GroupFiltersForm { current, connection_saved }
                },
                Some(Err(e)) => load_error("group filters", &e),
                None => rsx! {},
            }
            match printer() {
                Some(Ok(current)) => rsx! {
                    PrinterForm { current }
                },
                Some(Err(e)) => load_error("printer settings", &e),
                None => rsx! {},
            }
            match map() {
                Some(Ok(current)) => rsx! {
                    MapForm { current }
                },
                Some(Err(e)) => load_error("map setting", &e),
                None => rsx! {},
            }
            match ticket_template() {
                Some(Ok(TicketTemplate { current, default })) => rsx! {
                    TicketTemplateForm { current, default }
                },
                Some(Err(e)) => load_error("ticket template", &e),
                None => rsx! {},
            }
            NewContest {}
            match print_jobs() {
                Some(Ok(enabled)) => rsx! {
                    PrintJobsForm { enabled }
                },
                Some(Err(e)) => load_error("print job settings", &e),
                None => rsx! {},
            }
        }
    }
}

fn load_error(what: &str, e: &ServerFnError) -> Element {
    let message = api::error_message(e);
    rsx! {
        p { class: "text-bad-fg", "Can't load the {what}: {message}" }
    }
}

/// The Save button of a settings form.
#[component]
fn SaveButton(saving: bool) -> Element {
    rsx! {
        button {
            class: ui::BUTTON_SAVE,
            r#type: "submit",
            disabled: saving,
            if saving {
                "Saving…"
            } else {
                "Save"
            }
        }
    }
}

/// `current` is `None` before the first save; then a password is required.
#[component]
fn DomjudgeForm(current: Option<DomjudgeConnection>, mut connection_saved: Signal<u32>) -> Element {
    let toasts = use_toasts();
    let mut configured = use_signal(|| current.is_some());
    let initial = current.unwrap_or_default();
    let mut base_url = use_signal(|| initial.base_url.clone());
    let mut user = use_signal(|| initial.user.clone());
    let mut contest_id = use_signal(|| initial.contest_id.clone());
    let mut password = use_signal(String::new);
    let mut saving = use_signal(|| false);

    let save = move |event: FormEvent| async move {
        event.prevent_default();
        let connection = match (DomjudgeConnection {
            base_url: base_url(),
            user: user(),
            contest_id: contest_id(),
        })
        .parse()
        {
            Ok(connection) => connection,
            Err(problem) => {
                toasts.error(problem);
                return;
            }
        };
        saving.set(true);
        let new_password = Some(password()).filter(|p| !p.is_empty());
        match api::set_domjudge_connection(connection, new_password).await {
            Ok(()) => {
                password.set(String::new());
                connection_saved += 1;
                configured.set(true);
                toasts.info("DOMjudge connection saved.");
            }
            Err(e) => {
                toasts.error(api::error_message(&e));
            }
        }
        saving.set(false);
    };

    rsx! {
        form { class: "flex flex-col gap-3 p-4 {ui::PANEL}", onsubmit: save,
            h2 { class: "text-lg font-semibold", "DOMjudge connection" }
            Field {
                label: "URL",
                hint: "Without /api, e.g. https://judge.example.com",
                input {
                    class: ui::INPUT,
                    r#type: "url",
                    value: "{base_url}",
                    oninput: move |e| base_url.set(e.value()),
                }
            }
            Field { label: "Username",
                input {
                    class: ui::INPUT,
                    value: "{user}",
                    autocomplete: "username",
                    oninput: move |e| user.set(e.value()),
                }
            }
            Field {
                label: "Password",
                hint: if configured() { "Leave empty to keep the current password." },
                input {
                    class: ui::INPUT,
                    r#type: "password",
                    value: "{password}",
                    autocomplete: "new-password",
                    placeholder: if configured() { "unchanged" } else { "required" },
                    oninput: move |e| password.set(e.value()),
                }
            }
            Field {
                label: "Contest id",
                hint: "The contest's external id, e.g. demo",
                input {
                    class: ui::INPUT,
                    value: "{contest_id}",
                    oninput: move |e| contest_id.set(e.value()),
                }
            }
            SaveButton { saving: saving() }
        }
    }
}

#[component]
fn Field(label: String, hint: Option<String>, children: Element) -> Element {
    rsx! {
        label { class: "flex flex-col gap-1",
            span { class: "font-medium", "{label}" }
            {children}
            if let Some(hint) = hint {
                span { class: "text-sm text-muted", "{hint}" }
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
        let settings = match (PrinterSettings {
            address: address(),
            width_dots: width_dots(),
            auto_print: auto_print(),
        })
        .parse()
        {
            Ok(settings) => settings,
            Err(problem) => {
                toasts.error(problem);
                return;
            }
        };
        saving.set(true);
        match api::set_printer_settings(settings).await {
            Ok(()) => toasts.info("Printer settings saved."),
            Err(e) => toasts.error(api::error_message(&e)),
        };
        saving.set(false);
    };

    rsx! {
        form { class: "flex flex-col gap-3 p-4 {ui::PANEL}", onsubmit: save,
            h2 { class: "text-lg font-semibold", "Printer" }
            Field {
                label: "Address",
                hint: "An ESC/POS network printer, host or host:port (port 9100 if left out)",
                input {
                    class: ui::INPUT,
                    value: "{address}",
                    placeholder: "printer.local:9100",
                    oninput: move |e| address.set(e.value()),
                }
            }
            Field { label: "Paper width",
                select {
                    class: ui::INPUT,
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
                input {
                    r#type: "checkbox",
                    checked: auto_print(),
                    onchange: move |e| auto_print.set(e.checked()),
                }
                span { class: "font-medium", "Print a ticket for every new balloon" }
            }
            p { class: "text-sm text-muted",
                "Balloons already in the list when you turn this on are not printed; use Print on their card."
            }
            SaveButton { saving: saving() }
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
        form { class: "flex flex-col gap-3 p-4 {ui::PANEL}", onsubmit: save,
            h2 { class: "text-lg font-semibold", "Print jobs" }
            label { class: "flex items-center gap-2",
                input {
                    r#type: "checkbox",
                    checked: enabled(),
                    onchange: move |e| enabled.set(e.checked()),
                }
                span { class: "font-medium", "Register team print jobs" }
            }
            p { class: "text-sm text-muted",
                "Print jobs come in through cuproxy's webhook, POST /api/print-jobs. When this is off, "
                "their cover sheets get no barcode, and the print job list is hidden. Jobs registered "
                "earlier come back when you turn it on again."
            }
            SaveButton { saving: saving() }
        }
    }
}

/// Forgets tickets and print jobs. Asks twice, because it can't be undone.
#[component]
fn NewContest() -> Element {
    let toasts = use_toasts();
    let mut confirming = use_signal(|| false);
    let mut working = use_signal(|| false);

    let reset = move |_| async move {
        if !confirming() {
            confirming.set(true);
            return;
        }
        working.set(true);
        match api::start_new_contest().await {
            Ok(()) => toasts.info("Ready for a new contest."),
            Err(e) => toasts.error(api::error_message(&e)),
        };
        confirming.set(false);
        working.set(false);
    };

    rsx! {
        div { class: "flex flex-col gap-3 p-4 {ui::PANEL}",
            h2 { class: "text-lg font-semibold", "New contest" }
            p { class: "text-sm text-muted",
                "Bode remembers which balloons it has seen and printed, and every print job. A DOMjudge that is "
                "reset or replaced reuses balloon ids, so start a new contest first: otherwise its balloons "
                "count as seen and don't print automatically. This empties both lists; balloons submitted in "
                "the last five minutes print again if automatic printing is on."
            }
            button {
                class: ui::BUTTON,
                r#type: "button",
                disabled: working(),
                onclick: reset,
                if confirming() {
                    "Click again to forget everything"
                } else {
                    "Start a new contest"
                }
            }
        }
    }
}

/// Which DOMjudge groups' balloons Bode hides, and which never count as first
/// solve. Groups load from DOMjudge separately, so the form works without them.
#[component]
fn GroupFiltersForm(current: GroupFilters, connection_saved: Signal<u32>) -> Element {
    let toasts = use_toasts();
    let sorted = |ids: &std::collections::HashSet<String>| {
        let mut ids: Vec<String> = ids.iter().cloned().collect();
        ids.sort();
        ids
    };
    let hidden = use_signal(|| sorted(&current.hidden));
    let no_first_solve = use_signal(|| sorted(&current.no_first_solve));
    let groups = use_resource(move || {
        connection_saved();
        api::domjudge_groups()
    });
    let mut saving = use_signal(|| false);

    let save = move |event: FormEvent| async move {
        event.prevent_default();
        let filters = GroupFilters {
            hidden: hidden().into_iter().collect(),
            no_first_solve: no_first_solve().into_iter().collect(),
        };
        saving.set(true);
        match api::set_group_filters(filters).await {
            Ok(()) => toasts.info("Group filters saved."),
            Err(e) => toasts.error(api::error_message(&e)),
        };
        saving.set(false);
    };

    let (list, problem) = match &*groups.read() {
        Some(Ok(Some(list))) => (Some(list.clone()), None),
        Some(Ok(None)) => (
            None,
            Some("Set up the DOMjudge connection to pick from its groups.".to_string()),
        ),
        Some(Err(e)) => (
            None,
            Some(format!(
                "Can't load the groups from DOMjudge: {}",
                api::error_message(e)
            )),
        ),
        None => (None, None),
    };

    rsx! {
        form { class: "flex flex-col gap-3 p-4 {ui::PANEL}", onsubmit: save,
            h2 { class: "text-lg font-semibold", "Group filters" }
            if let Some(problem) = problem {
                p { class: "text-sm text-warn-fg", "{problem} You can still type group ids." }
            }
            PickerField {
                label: "Hidden groups",
                hint: "Their balloons aren't shown or printed, e.g. jury and system. Showing a group again doesn't print its existing balloons.",
                GroupPicker {
                    label: "Hidden groups",
                    selected: hidden,
                    groups: list.clone(),
                }
            }
            PickerField {
                label: "No first solve",
                hint: "Their solves never count as first solve, e.g. observers.",
                GroupPicker {
                    label: "No first solve",
                    selected: no_first_solve,
                    groups: list,
                }
            }
            SaveButton { saving: saving() }
        }
    }
}

/// Like [`Field`], but not a `<label>`: clicking a label presses the first
/// button inside it, which would remove a chip.
#[component]
fn PickerField(label: String, hint: String, children: Element) -> Element {
    rsx! {
        div { class: "flex flex-col gap-1",
            span { class: "font-medium", "{label}" }
            {children}
            span { class: "text-sm text-muted", "{hint}" }
        }
    }
}

/// Where the map on a ticket comes from.
#[component]
fn MapForm(current: MapSettings) -> Element {
    let toasts = use_toasts();
    let mut enabled = use_signal(|| current.enabled);
    let mut url = use_signal(|| current.url.0.clone());
    let mut saving = use_signal(|| false);

    let save = move |event: FormEvent| async move {
        event.prevent_default();
        let map = match MapUrl(url()).parse() {
            Ok(map) => map,
            Err(problem) => {
                toasts.error(problem);
                return;
            }
        };
        saving.set(true);
        match api::set_map_settings(enabled(), map).await {
            Ok(()) => toasts.info("Map setting saved."),
            Err(e) => toasts.error(api::error_message(&e)),
        };
        saving.set(false);
    };

    rsx! {
        form { class: "flex flex-col gap-3 p-4 {ui::PANEL}", onsubmit: save,
            h2 { class: "text-lg font-semibold", "Ticket map" }
            label { class: "flex items-center gap-2",
                input {
                    r#type: "checkbox",
                    checked: enabled(),
                    onchange: move |e| enabled.set(e.checked()),
                }
                span { class: "font-medium", "Print a map on tickets" }
            }
            Field {
                label: "Map image URL",
                hint: "Bode fills in {{team_id}} (DOMjudge's team id) and {{location}}, and prints the image it gets back on the ticket: PNG, JPEG or SVG. Off, or with an empty URL, tickets have no map; the URL is kept while off. If the URL fails or takes over 3 seconds, the ticket prints without a map.",
                input {
                    class: ui::INPUT,
                    r#type: "url",
                    value: "{url}",
                    placeholder: "https://loom.gehack.nl/api/map-image?team_id={{team_id}}",
                    oninput: move |e| url.set(e.value()),
                }
            }
            SaveButton { saving: saving() }
        }
    }
}

const TEMPLATE_HINT: &str = "Typst. Bode passes each ticket's data in sys.inputs: datetime, ticket_id, problem, team_name, location, balloons, delivered, in_delivery, first_solve, map and page_width_mm. Liberation Sans and tiaoma/lib.typ (barcodes) are available. Save refuses a template that doesn't compile; if a saved one still fails on a ticket, that ticket prints with the built-in template. Restore default puts the built-in template in the box; Save to use it.";

/// The Typst template tickets print with. Preview and Test print use the text
/// as typed; Save makes it live.
#[component]
fn TicketTemplateForm(current: String, default: String) -> Element {
    let toasts = use_toasts();
    let mut text = use_signal(|| current.clone());
    let mut preview = use_signal(|| None::<String>);
    let mut problem = use_signal(|| None::<String>);
    let mut busy = use_signal(|| false);
    let mut saving = use_signal(|| false);
    let mut client = use_signal(|| false);
    use_effect(move || client.set(true));

    // Ends one server call: an error shows inline, not as a toast, because
    // compile errors are long and have line numbers.
    let mut finish = move |result: Result<(), ServerFnError>, done: &str| {
        match result {
            Ok(()) => {
                problem.set(None);
                if !done.is_empty() {
                    toasts.info(done);
                }
            }
            Err(e) => problem.set(Some(api::error_message(&e))),
        }
        busy.set(false);
        saving.set(false);
    };
    let save = move |event: FormEvent| async move {
        event.prevent_default();
        busy.set(true);
        saving.set(true);
        finish(
            api::set_ticket_template(text()).await,
            "Ticket template saved.",
        );
    };
    let show_preview = move |_| async move {
        busy.set(true);
        let result = api::preview_ticket(text())
            .await
            .map(|url| preview.set(Some(url)));
        finish(result, "");
    };
    let test_print = move |_| async move {
        busy.set(true);
        finish(
            api::test_print_ticket(text()).await,
            "Test ticket sent to the printer.",
        );
    };

    rsx! {
        form { class: "flex flex-col gap-3 p-4 {ui::PANEL}", onsubmit: save,
            h2 { class: "text-lg font-semibold", "Ticket template" }
            Field { label: "Typst template", hint: TEMPLATE_HINT,
                // Not server-rendered: a textarea takes its text from children, which hydration
                // fills with comment markers, and ignores `value` until the client sets it.
                if client() {
                    textarea {
                        class: "{ui::INPUT} font-mono text-sm",
                        rows: 20,
                        spellcheck: "false",
                        value: "{text}",
                        oninput: move |e| text.set(e.value()),
                    }
                }
            }
            if let Some(p) = problem() {
                pre { class: "whitespace-pre-wrap text-sm text-bad-fg", "{p}" }
            }
            if let Some(url) = preview() {
                img {
                    class: "w-full max-w-xs self-center bg-white",
                    src: "{url}",
                    alt: "Sample ticket",
                }
            }
            div { class: "flex flex-wrap gap-2",
                SaveButton { saving: saving() }
                button {
                    class: ui::BUTTON,
                    r#type: "button",
                    disabled: busy(),
                    onclick: show_preview,
                    "Preview"
                }
                button {
                    class: ui::BUTTON,
                    r#type: "button",
                    disabled: busy(),
                    onclick: test_print,
                    "Test print"
                }
                button {
                    class: ui::BUTTON,
                    r#type: "button",
                    disabled: busy(),
                    onclick: move |_| {
                        text.set(default.clone());
                        preview.set(None);
                        problem.set(None);
                    },
                    "Restore default"
                }
            }
        }
    }
}
