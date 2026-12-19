//! The time Bode records and prints.

/// The server's local time in `format` (strftime).
pub fn now(format: &str) -> String {
    jiff::ZonedDateTime::now().strftime(format).to_string()
}
