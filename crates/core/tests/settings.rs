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
        (connection("", "admin", "demo"), "The URL is empty."),
        (
            connection("http://dj", " ", "demo"),
            "The username is empty.",
        ),
        (
            connection("http://dj", "admin", ""),
            "The contest id is empty.",
        ),
    ];
    for (conn, message) in cases {
        assert_eq!(conn.validate(), Err(message.to_string()));
    }
}

#[test]
fn url_needs_http_scheme() {
    assert_eq!(
        connection("judge.example.com", "admin", "demo").validate(),
        Err("The URL must start with http:// or https://.".to_string())
    );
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
    assert_eq!(
        printer("", 576, true).validate(),
        Err("Set the printer address before turning on automatic printing.".to_string())
    );
}

#[test]
fn printer_rejects_bad_port_and_width() {
    let bad_address = |address: &str| {
        Err(format!(
            "The printer address \"{address}\" must be host or host:port."
        ))
    };
    let bad_width = Err("The paper width must be a multiple of 8 dots, at most 1024.".to_string());
    assert_eq!(
        printer("host:abc", 576, false).validate(),
        bad_address("host:abc")
    );
    assert_eq!(
        printer(":9100", 576, false).validate(),
        bad_address(":9100")
    );
    assert_eq!(printer("host", 500, false).validate(), bad_width);
    assert_eq!(printer("host", 2048, false).validate(), bad_width);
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
