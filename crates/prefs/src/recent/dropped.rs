//! What entries were dropped, by why.

use super::{MAX_FAVORITES, MAX_PATH_BYTES, MAX_RECENT};

/// The name of the list's file.
pub const RECENT_FILE: &str = "recent.toml";

/// What entries were dropped, by why.
#[derive(Default)]
pub(super) struct Dropped {
    pub(super) past_caps: usize,
    pub(super) not_absolute: usize,
    pub(super) too_long: usize,
    pub(super) control: usize,
    pub(super) repeated: usize,
    pub(super) no_time: usize,
    pub(super) not_an_entry: usize,
}

impl Dropped {
    pub(super) fn sentence(&self) -> Option<String> {
        let parts: Vec<String> = [
            (self.past_caps, format!("past the {MAX_RECENT} recent drawings and {MAX_FAVORITES} favourites it keeps")),
            (self.not_absolute, "with a path that is not absolute".to_owned()),
            (self.too_long, format!("with a path longer than {MAX_PATH_BYTES} bytes")),
            (self.control, "with a control character in the path".to_owned()),
            (self.repeated, "that repeated an earlier one".to_owned()),
            (self.no_time, "with no time that can be read".to_owned()),
            (self.not_an_entry, "that were not entries".to_owned()),
        ]
        .into_iter()
        .filter(|(n, _)| *n > 0)
        .map(|(n, why)| format!("{n} {why}"))
        .collect();
        if parts.is_empty() {
            return None;
        }
        Some(format!("entries of the list of recent drawings were left out ({}): {}", RECENT_FILE, parts.join(", ")))
    }
}
