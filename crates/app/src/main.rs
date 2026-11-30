mod api;
mod components;
mod live;
#[cfg(feature = "server")]
mod server;
mod views;

use components::ToastHost;
use dioxus::prelude::*;
use views::Balloons;

#[derive(Debug, Clone, Routable, PartialEq)]
enum Route {
    #[route("/")]
    Balloons {},
}

const FAVICON: Asset = asset!("/assets/favicon.ico");
const TAILWIND_CSS: Asset = asset!("/assets/tailwind.css");

#[cfg(not(feature = "server"))]
fn main() {
    dioxus::launch(App);
}

#[cfg(feature = "server")]
fn main() -> anyhow::Result<()> {
    server::run(App)
}

#[component]
fn App() -> Element {
    rsx! {
        document::Link { rel: "icon", href: FAVICON }
        document::Link { rel: "stylesheet", href: TAILWIND_CSS }
        ToastHost { Router::<Route> {} }
    }
}
