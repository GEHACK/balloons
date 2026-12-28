//! Who may open what: runners the balloons page, admins also the settings.

use serde::{Deserialize, Serialize};

/// The session key holding the logged-in [`Role`].
pub const SESSION_ROLE: &str = "role";

/// Ordered: an admin may do everything a runner may.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum Role {
    Runner,
    Admin,
}

pub struct Passwords {
    admin: String,
    runner: String,
}

impl Passwords {
    /// Refuses empty passwords and equal ones (runners would be admins).
    pub fn new(admin: String, runner: String) -> anyhow::Result<Passwords> {
        anyhow::ensure!(
            !admin.is_empty() && !runner.is_empty(),
            "ADMIN_PASSWORD and RUNNER_PASSWORD must not be empty"
        );
        anyhow::ensure!(
            admin != runner,
            "ADMIN_PASSWORD and RUNNER_PASSWORD must differ"
        );
        Ok(Passwords { admin, runner })
    }

    pub fn role_for_password(&self, password: &str) -> Option<Role> {
        let password = password.as_bytes();
        if same(self.admin.as_bytes(), password) {
            Some(Role::Admin)
        } else if same(self.runner.as_bytes(), password) {
            Some(Role::Runner)
        } else {
            None
        }
    }
}

fn same(a: &[u8], b: &[u8]) -> bool {
    a.len() == b.len() && a.iter().zip(b).fold(0, |d, (x, y)| d | (x ^ y)) == 0
}

/// The role a request path needs; `None` for public paths.
pub fn required_role(path: &str) -> Option<Role> {
    // Dioxus decodes `/%73ettings` to `/settings`; no path of Bode's own needs an escape.
    if path.contains('%') {
        return Some(Role::Admin);
    }
    let under = |prefix: &str| {
        path.strip_prefix(prefix)
            .is_some_and(|rest| rest.is_empty() || rest.starts_with('/'))
    };
    // `/api/print-jobs` is `webhook::PATH`: cuproxy sends no credentials.
    // `/assets` holds the css and favicon of the login page.
    if matches!(path, "/login" | "/logout" | "/api/print-jobs") || under("/assets") {
        None
    } else if under("/settings") || under("/api/settings") || under("/api/domjudge") {
        Some(Role::Admin)
    } else {
        Some(Role::Runner)
    }
}
