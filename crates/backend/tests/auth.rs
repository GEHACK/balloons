use bode_backend::auth::{Passwords, Role, required_role};

fn passwords() -> Passwords {
    Passwords::new("a".into(), "r".into()).unwrap()
}

#[test]
fn refuses_empty_and_equal_passwords() {
    assert!(Passwords::new("".into(), "r".into()).is_err());
    assert!(Passwords::new("a".into(), "".into()).is_err());
    assert!(Passwords::new("same".into(), "same".into()).is_err());
}

#[test]
fn a_password_gives_its_role() {
    let p = passwords();
    assert_eq!(p.role_for_password("a"), Some(Role::Admin));
    assert_eq!(p.role_for_password("r"), Some(Role::Runner));
    for wrong in ["x", "", "a "] {
        assert_eq!(p.role_for_password(wrong), None);
    }
}

#[test]
fn an_admin_outranks_a_runner() {
    assert!(Role::Admin > Role::Runner);
}

#[test]
fn paths_need_the_right_role() {
    for public in [
        "/login",
        "/logout",
        "/api/print-jobs",
        "/assets/tailwind-abc.css",
    ] {
        assert_eq!(required_role(public), None, "{public}");
    }
    for admin in [
        "/settings",
        "/settings/",
        "/%73ettings",
        "/settings%2F",
        "/api/settings/printer",
        "/api/domjudge/groups",
    ] {
        assert_eq!(required_role(admin), Some(Role::Admin), "{admin}");
    }
    for runner in [
        "/",
        "/api/snapshots",
        "/api/balloons/delivered",
        "/api/print-jobs/delivered",
        "/settingsx",
        "/assetsx",
        "/wasm/bode_bg.wasm",
    ] {
        assert_eq!(required_role(runner), Some(Role::Runner), "{runner}");
    }
}
