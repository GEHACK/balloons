//! Team print jobs, registered through a webhook. Made for cuproxy, which
//! calls it for every print, but any client that can POST JSON can use it.

use crate::clock::now;
use crate::store::Store;
use crate::tracker::Tracker;
use anyhow::Context;
use bode_core::print_job::code;
use serde::Serialize;
use serde_json::{Map, Value};

/// What the webhook's caller knows about a print.
#[derive(Debug, Default, PartialEq)]
pub struct Submission {
    pub team_name: Option<String>,
    pub ip: Option<String>,
}

impl Submission {
    /// Reads a flat JSON object: the team from `name`, the machine from
    /// `requesting_ip`, else from `forwarded_for` (an `X-Forwarded-For`
    /// header). Every field is optional and other fields are ignored.
    ///
    /// An unreadable body still gives a submission, as a print is happening
    /// either way. cuproxy escapes only `"` in its JSON, so a backslash in any
    /// of its values makes the whole body invalid.
    pub fn parse(body: &[u8], forwarded_for: Option<&str>) -> Submission {
        let fields: Map<String, Value> = serde_json::from_slice(body).unwrap_or_default();
        let field = |key: &str| fields.get(key).and_then(text);
        let forwarded = forwarded_for
            .and_then(|header| header.split(',').next())
            .and_then(non_empty);
        Submission {
            team_name: field("name"),
            ip: field("requesting_ip").or(forwarded),
        }
    }
}

/// A string, number or boolean as trimmed text; `None` if empty or anything
/// else.
fn text(value: &Value) -> Option<String> {
    match value {
        Value::String(s) => non_empty(s),
        Value::Number(n) => Some(n.to_string()),
        Value::Bool(b) => Some(b.to_string()),
        _ => None,
    }
}

fn non_empty(s: &str) -> Option<String> {
    let s = s.trim();
    (!s.is_empty()).then(|| s.to_string())
}

/// The webhook's answer. cuproxy adds every field to its cover sheet data, and
/// its template prints this one as a barcode. With print jobs turned off
/// (`None`) the code is empty rather than missing: cuproxy keeps data per
/// machine, so without it the cover would get that machine's previous code.
pub fn answer(id: Option<u32>) -> Answer {
    Answer {
        print_job_id: id.map(code).unwrap_or_default(),
    }
}

#[derive(Debug, PartialEq, Serialize)]
pub struct Answer {
    pub print_job_id: String,
}

/// Records the print job and publishes it. Returns its id, or `None` while
/// print jobs are turned off.
pub async fn register(
    store: &Store,
    tracker: &Tracker,
    job: Submission,
) -> anyhow::Result<Option<u32>> {
    if !store
        .print_jobs_enabled()
        .await
        .context("reading whether print jobs are on")?
    {
        return Ok(None);
    }
    let id = store
        .add_print_job(
            job.team_name.as_deref(),
            job.ip.as_deref(),
            &now("%Y-%m-%d %H:%M:%S"),
        )
        .await
        .context("recording the print job")?;
    tracker.publish_print_jobs().await;
    Ok(Some(id))
}

/// Turns registering print jobs on or off, and shows or hides them.
pub async fn set_enabled(store: &Store, tracker: &Tracker, enabled: bool) -> anyhow::Result<()> {
    store
        .set_print_jobs_enabled(enabled)
        .await
        .context("saving whether print jobs are on")?;
    tracker.publish_print_jobs().await;
    Ok(())
}

/// Marks the print job delivered, or undoes that.
pub async fn set_delivered(
    store: &Store,
    tracker: &Tracker,
    id: u32,
    delivered: bool,
) -> anyhow::Result<()> {
    let found = store
        .set_print_job_delivered(id, delivered)
        .await
        .with_context(|| format!("updating print job P{id}"))?;
    anyhow::ensure!(found, "there is no print job P{id}");
    tracker.publish_print_jobs().await;
    Ok(())
}
