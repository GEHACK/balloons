//! What the scan box reads: `B<id>` from a balloon ticket, `P<id>` from a
//! print job's cover sheet, and what a scanned code finds.

use crate::balloon::Balloon;
use crate::print_job::PrintJob;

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

/// What a code can deliver.
#[derive(Debug, Clone, PartialEq)]
pub enum Item {
    Balloon(Balloon),
    PrintJob(PrintJob),
}

impl Item {
    pub fn code(&self) -> Code {
        match self {
            Item::Balloon(b) => Code::Balloon(b.id),
            Item::PrintJob(j) => Code::PrintJob(j.id),
        }
    }

    /// "A for Team" or "print job P3 for Team".
    pub fn name(&self) -> String {
        match self {
            Item::Balloon(b) => format!("{} for {}", b.problem_label, b.team_name),
            Item::PrintJob(j) => format!("print job {} for {}", j.code(), j.recipient()),
        }
    }

    /// Where it goes, or when it came in.
    pub fn detail(&self) -> String {
        match self {
            Item::Balloon(b) => b.location.clone().unwrap_or("no location".into()),
            Item::PrintJob(j) => match &j.ip {
                Some(ip) if j.team_name.is_some() => format!("machine {ip}"),
                _ => format!("received {}", j.received_at),
            },
        }
    }
}

/// What scanning a text finds. `Problem` holds the message for the operator.
#[derive(Debug, Clone, PartialEq)]
pub enum Lookup {
    Problem(String),
    AlreadyDelivered(Item),
    Deliver(Item),
}

/// Looks `text` up in `balloons` and `print_jobs`; `print_jobs` is `None`
/// while print jobs are turned off.
pub fn lookup(text: &str, balloons: &[Balloon], print_jobs: Option<&[PrintJob]>) -> Lookup {
    let found = match parse(text) {
        None => {
            return Lookup::Problem(format!("\"{text}\" is not a Bode code. Scan it again."));
        }
        Some(Code::Balloon(id)) => balloons
            .iter()
            .find(|b| b.id == id)
            .map(|b| (Item::Balloon(b.clone()), b.done))
            .ok_or(format!(
                "There's no balloon B{id}. Scan the ticket again, or deliver it from the list."
            )),
        Some(Code::PrintJob(id)) => {
            let Some(print_jobs) = print_jobs else {
                return Lookup::Problem(format!(
                    "P{id} is a print job, and print jobs are turned off in the settings."
                ));
            };
            print_jobs
                .iter()
                .find(|j| j.id == id)
                .map(|j| (Item::PrintJob(j.clone()), j.done))
                .ok_or(format!(
                    "There's no print job P{id}. Scan the cover sheet again, or deliver it from the list."
                ))
        }
    };
    match found {
        Err(message) => Lookup::Problem(message),
        Ok((item, true)) => Lookup::AlreadyDelivered(item),
        Ok((item, false)) => Lookup::Deliver(item),
    }
}
