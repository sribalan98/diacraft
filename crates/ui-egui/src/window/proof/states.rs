//! The proofing state of a language as the engine's `language.list` answers it, in the words a row shows.
//!
//! An entry holds `proofing` (`ready`, `loading`, `missing` or `unreadable`) and, when ready, `source`, once the engine checks spelling. An entry without them has
//! no state to show.

use diacraft_i18n::nc_;
use serde_json::Value;

/// The words of the state of the entry, `None` for an entry that says nothing of proofing.
pub(super) fn state_words(entry: &Value) -> Option<&'static str> {
    Some(match entry.get("proofing")?.as_str()? {
        "ready" => match entry.get("source").and_then(Value::as_str) {
            Some("built-in" | "builtin" | "shipped") => nc_!("ribbon", "Proofing ready: built in"),
            Some("system") => nc_!("ribbon", "Proofing ready: from the system"),
            Some("added" | "user") => nc_!("ribbon", "Proofing ready: added by you"),
            _ => nc_!("ribbon", "Proofing ready"),
        },
        "loading" => nc_!("ribbon", "Proofing is loading"),
        "missing" => nc_!("ribbon", "Proofing not installed"),
        "unreadable" => nc_!("ribbon", "Proofing dictionary cannot be read"),
        _ => return None,
    })
}

/// Whether the entry says its language has no dictionary.
pub(super) fn is_missing(entry: &Value) -> bool {
    entry.get("proofing").and_then(Value::as_str) == Some("missing")
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/window/proof/states/tests.rs"]
mod tests;
