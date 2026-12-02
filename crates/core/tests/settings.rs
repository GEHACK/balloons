use bode_core::settings::{DomjudgeConnection, GroupFilters, PrinterSettings};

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

fn printer(address: &str, width_dots: u16, auto_print: bool) -> PrinterSettings {
    PrinterSettings {
        address: address.to_string(),
        width_dots,
        auto_print,
    }
}

#[test]
fn printer_address_gets_the_default_port() {
    let settings = printer(" printer.local ", 576, true).normalized();
    assert_eq!(settings.validate(), Ok(()));
    assert_eq!(
        settings.host_port(),
        Ok(("printer.local".to_string(), 9100))
    );
    assert_eq!(
        printer("10.0.0.5:9101", 576, false).host_port(),
        Ok(("10.0.0.5".to_string(), 9101))
    );
}

#[test]
fn printer_without_address_is_fine_until_auto_print() {
    assert_eq!(printer("", 576, false).validate(), Ok(()));
    assert!(printer("", 576, true).validate().is_err());
}

#[test]
fn printer_rejects_bad_port_and_width() {
    assert!(printer("host:abc", 576, false).validate().is_err());
    assert!(printer(":9100", 576, false).validate().is_err());
    assert!(printer("host", 500, false).validate().is_err());
    assert!(printer("host", 2048, false).validate().is_err());
    assert_eq!(printer("host", 384, false).validate(), Ok(()));
}

#[test]
fn group_filters_trim_and_drop_empty_ids() {
    let ids = |list: &[&str]| list.iter().map(|s| s.to_string()).collect();
    let filters = GroupFilters {
        hidden: ids(&[" jury ", "", "system"]),
        no_first_solve: ids(&["  "]),
    };

    let filters = filters.normalized();

    assert_eq!(filters.hidden, ids(&["jury", "system"]));
    assert!(filters.no_first_solve.is_empty());
}
