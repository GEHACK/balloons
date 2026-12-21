use bode_backend::domjudge::Config;
use bode_core::settings::DomjudgeConnection;

fn connection() -> DomjudgeConnection {
    DomjudgeConnection {
        base_url: "http://localhost:12345/".to_string(),
        user: "admin".to_string(),
        contest_id: "demo".to_string(),
    }
}

fn current() -> Config {
    Config {
        base_url: "http://old".to_string(),
        user: "old".to_string(),
        password: "old secret".to_string(),
        contest_id: "old".to_string(),
    }
}

#[test]
fn debug_output_hides_the_password() {
    let shown = format!("{:?}", current());
    assert!(shown.contains("***"));
    assert!(!shown.contains("old secret"));
}

#[test]
fn new_password_replaces_the_current_one() {
    let config =
        Config::from_settings(connection(), Some("new".to_string()), Some(&current())).unwrap();
    assert_eq!(config.password, "new");
    assert_eq!(config.connection(), connection().parse().unwrap());
}

#[test]
fn missing_or_empty_password_keeps_the_current_one() {
    let same_server = DomjudgeConnection {
        base_url: "http://old/".to_string(),
        user: "old".to_string(),
        contest_id: "other".to_string(),
    };
    for password in [None, Some(String::new())] {
        let config =
            Config::from_settings(same_server.clone(), password, Some(&current())).unwrap();
        assert_eq!(config.password, "old secret");
    }
}

#[test]
fn changing_url_or_user_needs_the_password_again() {
    // connection() has another URL and user than current().
    let err = Config::from_settings(connection(), None, Some(&current())).unwrap_err();
    assert!(
        err.to_string().contains("password"),
        "unexpected error: {err}"
    );
}

#[test]
fn first_save_needs_a_password() {
    let err = Config::from_settings(connection(), None, None).unwrap_err();
    assert!(
        err.to_string().contains("password"),
        "unexpected error: {err}"
    );
}

#[test]
fn invalid_connection_is_rejected() {
    let mut invalid = connection();
    invalid.base_url = "localhost".to_string();
    let err = Config::from_settings(invalid, Some("pw".to_string()), None).unwrap_err();
    assert!(
        err.to_string().contains("http://"),
        "unexpected error: {err}"
    );
}
