//! What a print job did, and the words that tell how it ended.

use diacraft_engine::shown;
use serde_json::Value;

use super::sentence;

/// What a job did.
#[derive(Debug, Default)]
pub(super) struct Sent {
    pub(super) sheets: usize,
    pub(super) jobs: usize,
    pub(super) receipts: Vec<String>,
    /// How many kinds of thing the pages left out or drew approximately.
    pub(super) approximated: usize,
}

/// A job that ended before its last sheet: why, and what had gone to the printer before it did.
#[derive(Debug)]
pub(super) struct Stopped {
    pub(super) why: Why,
    pub(super) sent: Sent,
}

/// Why a job ended before its last sheet.
#[derive(Debug)]
pub(super) enum Why {
    Cancelled,
    Failed(String),
}

/// "Sent plan.vsdx to Office: 6 sheets." and, when pages left something out, how many kinds.
pub(super) fn sent_text(name: &str, to: &str, sent: &Sent) -> String {
    let jobs = if sent.jobs > 1 { format!(" in {}", plural(sent.jobs, "job", "jobs")) } else { String::new() };
    let verb = if to.to_ascii_lowercase().ends_with(".pdf") { "Saved" } else { "Sent" };
    let what = if verb == "Saved" { format!("Saved the print of {name} as {to}") } else { format!("Sent {name} to {to}") };
    let mut text = format!("{what}: {}{jobs}.", plural(sent.sheets, "sheet", "sheets"));
    let receipts: Vec<&str> = sent.receipts.iter().map(String::as_str).filter(|r| !r.trim().is_empty()).collect();
    if !receipts.is_empty() {
        text.push_str(&format!(" ({})", shown(&receipts.join("; "), 160)));
    }
    match sent.approximated {
        0 => {}
        1 => text.push_str(" One kind of thing on the pages was left out or drawn approximately."),
        n => text.push_str(&format!(" {n} kinds of things on the pages were left out or drawn approximately.")),
    }
    text
}

/// The words of a job that ended before its last sheet. A job that had gone to the printer when the rest stopped says so, with how many sheets are with it: a person told that
/// nothing went would print it again.
pub(super) fn stopped_text(name: &str, to: &str, stopped: &Stopped) -> String {
    let Stopped { why, sent } = stopped;
    let gone = sent.receipts.len();
    let why = match why {
        Why::Cancelled if gone == 0 => "the print was cancelled before anything was sent to the printer".to_owned(),
        Why::Cancelled => "the print was cancelled".to_owned(),
        Why::Failed(why) => why.clone(),
    };
    let why = sentence(&shown(&why, 300));
    if gone == 0 {
        return format!("{name} was not printed to {to}. {why}");
    }
    format!(
        "Only part of {name} was printed to {to}: {gone} of {} ({}) went to the printer. {why}",
        plural(sent.jobs, "job", "jobs"),
        plural(sent.sheets, "sheet", "sheets")
    )
}

/// What `file.print` answered, as what a job did.
pub(super) fn sent_from_command(done: &Value) -> Sent {
    let kinds = done
        .get("skipped")
        .and_then(Value::as_array)
        .map_or(0, |list| list.iter().filter(|s| s.get("kind").and_then(Value::as_str).is_some_and(|k| k != "Guide")).count());
    Sent {
        sheets: done.get("sheet_count").and_then(Value::as_u64).and_then(|n| usize::try_from(n).ok()).unwrap_or(0),
        jobs: 1,
        receipts: Vec::new(),
        approximated: kinds,
    }
}

fn plural(n: usize, one: &str, many: &str) -> String {
    if n == 1 { format!("1 {one}") } else { format!("{n} {many}") }
}
