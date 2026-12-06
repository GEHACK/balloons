//! Per-browser preferences, kept in localStorage: the theme, and which lists
//! this station shows, so a print desk and a balloon desk can each keep their
//! own view. The server renders the defaults; the stored ones load after.

use dioxus::prelude::*;

#[derive(Clone, Copy, PartialEq)]
pub struct View {
    pub prints: bool,
    pub balloons: bool,
    /// Prints come first by default: a team waits on them to keep debugging.
    pub prints_first: bool,
}

impl Default for View {
    fn default() -> Self {
        View {
            prints: true,
            balloons: true,
            prints_first: true,
        }
    }
}

#[derive(Clone, Copy, PartialEq)]
pub struct Prefs {
    pub view: Signal<View>,
    pub light: Signal<bool>,
}

/// Applies the stored theme before the page first paints. Dark is the default.
pub const THEME_SCRIPT: &str = r#"try { if (localStorage.getItem("theme") === "light") document.documentElement.classList.add("light"); } catch (_) {}"#;

const LOAD: &str = r#"
let view = {};
try { view = JSON.parse(localStorage.getItem("view")) || {}; } catch (_) {}
let light = false;
try { light = localStorage.getItem("theme") === "light"; } catch (_) {}
return [view.prints !== false, view.balloons !== false, view.printsFirst !== false, light];
"#;

/// Provides [`Prefs`] below; call once, in the root component.
pub fn use_prefs_provider() {
    let prefs = use_context_provider(|| Prefs {
        view: Signal::new(View::default()),
        light: Signal::new(false),
    });
    use_effect(move || {
        let (mut view, mut light) = (prefs.view, prefs.light);
        spawn(async move {
            let loaded: Result<(bool, bool, bool, bool), _> = document::eval(LOAD).join().await;
            if let Ok((prints, balloons, prints_first, is_light)) = loaded {
                // Never come back to a blank page.
                let both = !prints && !balloons;
                view.set(View {
                    prints: prints || both,
                    balloons: balloons || both,
                    prints_first,
                });
                light.set(is_light);
            }
        });
    });
}

pub fn use_prefs() -> Prefs {
    use_context()
}

impl Prefs {
    pub fn set_view(mut self, view: View) {
        self.view.set(view);
        document::eval(&format!(
            r#"try {{ localStorage.setItem("view", JSON.stringify({{prints: {}, balloons: {}, printsFirst: {}}})); }} catch (_) {{}}"#,
            view.prints, view.balloons, view.prints_first
        ));
    }

    pub fn toggle_theme(mut self) {
        let light = !(self.light)();
        self.light.set(light);
        document::eval(&format!(
            r#"document.documentElement.classList.toggle("light", {light});
            try {{ localStorage.setItem("theme", "{}"); }} catch (_) {{}}"#,
            if light { "light" } else { "dark" }
        ));
    }
}
