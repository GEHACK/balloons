use bode_core::settings::DomjudgeConnection;

fn connection(base_url: &str, user: &str, contest_id: &str) -> DomjudgeConnection {
    DomjudgeConnection {
        base_url: base_url.to_string(),
        user: user.to_string(),
        contest_id: contest_id.to_string(),
    }
}

#[test]
fn normalized_trims_fields_and_trailing_slash() {
    let out = connection(" https://judge.example.com/ ", " balloon ", " demo ").normalized();
    assert_eq!(
        out,
        connection("https://judge.example.com", "balloon", "demo")
    );
}

#[test]
fn complete_connection_is_valid() {
    assert_eq!(
        connection("http://localhost:12345", "admin", "demo").validate(),
        Ok(())
    );
}

#[test]
fn empty_field_is_named() {
    let cases = [
        (connection("", "admin", "demo"), "URL"),
        (connection("http://dj", " ", "demo"), "username"),
        (connection("http://dj", "admin", ""), "contest id"),
    ];
    for (conn, field) in cases {
        let err = conn.validate().unwrap_err();
        assert!(err.contains(field), "{err:?} should name the {field}");
    }
}

#[test]
fn url_needs_http_scheme() {
    let err = connection("judge.example.com", "admin", "demo")
        .validate()
        .unwrap_err();
    assert!(err.contains("http://"), "unexpected error: {err}");
}
