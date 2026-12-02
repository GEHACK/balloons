//! The time Bode records and prints.

/// The server's local time in `format` (strftime). The contest timezone
/// setting comes later.
pub fn now(format: &str) -> String {
    jiff::ZonedDateTime::now().strftime(format).to_string()
}
