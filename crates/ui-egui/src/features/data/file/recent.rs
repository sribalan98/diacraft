//! The files imported before, newest first, offered by the arrow of a path box.

use super::{PATH_MAX, Wanted};

/// The most files kept to offer again.
pub(crate) const MOST_RECENT: usize = 10;

/// The most entries of a list read from the settings that are looked at: the list is brought to [`MOST_RECENT`], so a file that holds more costs no more.
const MOST_SCANNED: usize = 64;

/// The files imported before, newest first, offered by the arrow of a path box. **On the desktop they are kept with the person's settings** (`[interface] data_files`, `prefs_host.rs`): the
/// list is read when the window gets its settings and written when a file is remembered, so that a new run offers the files of the one before. A file that no longer exists stays in the list.
/// A window with no settings, and the browser, keep it for this run only, and a file of the browser is never kept, since its bytes go when the dialog does. This is the one place that decides
/// the order, the cap and which files are kept.
#[derive(Default)]
pub(crate) struct Recent(Vec<String>);

impl Recent {
    /// The list the settings hold, brought to what the window keeps.
    pub(crate) fn from_stored(list: &[String]) -> Recent {
        Recent(tidy_files(list))
    }

    /// The files kept, newest first.
    pub(crate) fn paths(&self) -> &[String] {
        &self.0
    }

    pub(super) fn remember(&mut self, path: &str) {
        if path.is_empty() {
            return;
        }
        self.0.retain(|known| known != path);
        self.0.insert(0, path.to_owned());
        self.0.truncate(MOST_RECENT);
    }

    /// The files a box that takes `wanted` offers.
    pub(crate) fn offered(&self, wanted: Wanted) -> Vec<String> {
        self.0.iter().filter(|path| wanted.takes(path)).cloned().collect()
    }
}

/// The files of `list` a box can offer again, as the settings may hold them: trimmed, none empty, none with a control character, none longer than a box takes, each once (its first place, the
/// newest, stands) and at most [`MOST_RECENT`].
pub(crate) fn tidy_files(list: &[String]) -> Vec<String> {
    let mut kept: Vec<String> = Vec::new();
    for path in list.iter().take(MOST_SCANNED) {
        let path = path.trim();
        let too_long = path.chars().nth(PATH_MAX).is_some();
        if path.is_empty() || too_long || path.chars().any(char::is_control) || kept.iter().any(|known| known == path) {
            continue;
        }
        kept.push(path.to_owned());
        if kept.len() >= MOST_RECENT {
            break;
        }
    }
    kept
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/ui-egui/src/features/data/file/recent/tests.rs"]
mod tests;
