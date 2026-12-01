use bode_core::scan::{Code, parse};

#[test]
fn balloon_and_print_job() {
    assert_eq!(parse("B42"), Some(Code::Balloon(42)));
    assert_eq!(parse("P7"), Some(Code::PrintJob(7)));
}

#[test]
fn prefix_is_case_insensitive_and_whitespace_ignored() {
    assert_eq!(parse(" b42\n"), Some(Code::Balloon(42)));
    assert_eq!(parse("p7"), Some(Code::PrintJob(7)));
}

#[test]
fn rejects_anything_else() {
    for input in [
        "",
        "42",
        "B",
        "B-1",
        "B+1",
        "B4 2",
        "X42",
        "B99999999999",
        "https://x/scan?id=4",
    ] {
        assert_eq!(parse(input), None, "{input:?}");
    }
}
