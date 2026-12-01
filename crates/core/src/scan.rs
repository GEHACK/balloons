//! What the scan box reads: `B<id>` from a balloon ticket, `P<id>` from a
//! print job's cover sheet.

/// A recognised barcode.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Code {
    Balloon(u32),
    PrintJob(u32),
}

/// `None` for anything else. The prefix is case-insensitive (caps lock on the
/// scan station); surrounding whitespace is ignored.
pub fn parse(input: &str) -> Option<Code> {
    let input = input.trim();
    let mut chars = input.chars();
    let prefix = chars.next()?.to_ascii_uppercase();
    let digits = chars.as_str();
    if digits.is_empty() || !digits.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let id = digits.parse().ok()?;
    match prefix {
        'B' => Some(Code::Balloon(id)),
        'P' => Some(Code::PrintJob(id)),
        _ => None,
    }
}
