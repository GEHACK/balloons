use bode_backend::csrf::is_cross_site_write;

const HOST: Option<&str> = Some("bode.lan:8080");
const HERE: Option<&str> = Some("http://bode.lan:8080");
const EVIL: Option<&str> = Some("http://evil.example");

#[test]
fn another_site_cannot_post_without_a_preflight() {
    assert!(is_cross_site_write(false, EVIL, HOST, Some("text/plain")));
    assert!(is_cross_site_write(false, EVIL, HOST, None));
    assert!(is_cross_site_write(
        false,
        Some("null"),
        HOST,
        Some("text/plain")
    ));
    // The same host on another port is another site.
    assert!(is_cross_site_write(
        false,
        Some("http://bode.lan:9"),
        HOST,
        None
    ));
}

#[test]
fn bodes_own_pages_cuproxy_and_reads_pass() {
    assert!(!is_cross_site_write(false, HERE, HOST, Some("text/plain")));
    assert!(!is_cross_site_write(false, HERE, HOST, None));
    // No Origin: not a browser, e.g. cuproxy or curl.
    assert!(!is_cross_site_write(false, None, HOST, Some("text/plain")));
    // JSON from another site needs a preflight, which a browser won't get.
    assert!(!is_cross_site_write(
        false,
        EVIL,
        HOST,
        Some("application/json")
    ));
    assert!(!is_cross_site_write(true, EVIL, HOST, None));
}
