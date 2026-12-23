//! The notice after an update: the first start of a version newer than the one the person's settings last
//! recorded says so once in the status bar, with a link to the topic What's New. Nothing opens by itself.
//!
//! The version recorded is `interface.last_seen_version` of the settings. **Settings that exist and record no version are an update from an older
//! DiaCraft**: the older one recorded none. So is a recorded value that is no version, which the settings drop. A first start, where no settings
//! existed, records its version and says nothing; in a browser's storage that record is the run's own and is written with the first setting the
//! person changes, so that opening writes nothing and the next visit is no update. A build older than the recorded version says nothing and leaves
//! the newer version recorded, so that going back and forth does not say it again.

use crate::app::DiacraftApp;

/// The longest text that is read as a version, in bytes.
const MAX_VERSION_BYTES: usize = 32;

/// What a start writes of the version it runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Record {
    /// Nothing: a build that is not newer leaves what the settings record.
    Nothing,
    /// The version, kept for the first change that is the person's: a first start.
    Unsaved,
    /// The version, written now: a start that says an update.
    Saved,
}

impl DiacraftApp {
    /// Says once that DiaCraft was updated, when it was (see the module), and records the version of this build. **A program calls this last**, after its other
    /// notices: with one already up the update is not said and not recorded, so that the next start says it. A window with no settings says nothing.
    #[must_use]
    pub fn with_update_notice(mut self) -> DiacraftApp {
        let current = env!("CARGO_PKG_VERSION");
        let Some((recorded, stored)) = self.prefs.as_ref().map(|p| (version_of(&p.get().interface.last_seen_version), p.was_stored())) else {
            return self;
        };
        let (update, record) = start_step(recorded, version_of(current), stored);
        if record == Record::Nothing {
            return self;
        }
        if update {
            if self.notice.is_some() {
                return self;
            }
            self.set_notice(&format!("DiaCraft was updated to {current}. What's new"));
            self.ui.help.update_words = self.notice().map(str::to_owned);
        }
        if let Some(profile) = self.prefs.as_mut() {
            // Said, or a first start: a first start's record waits in a browser's storage for the first change that is the person's.
            let write = |p: &mut crate::host::prefs_host::WindowPrefs| p.interface.last_seen_version = current.to_owned();
            match record {
                Record::Saved => {
                    profile.update(write);
                }
                Record::Unsaved => {
                    profile.update_unsaved(write);
                }
                Record::Nothing => {}
            }
        }
        self
    }

    /// Whether `words`, a notice of the status bar, is the one of an update, whose link a click opens.
    pub(crate) fn is_update_notice(&self, words: &str) -> bool {
        self.ui.help.update_words.as_deref() == Some(words)
    }
}

/// The three numbers of a version (`0.2.7`, and `0.2.7-rc.1` or `0.2.7+build`, whose parts after `-` or `+` are not compared), or `None` for what is no version.
pub(crate) fn version_of(text: &str) -> Option<(u32, u32, u32)> {
    version_of_bytes(text.as_bytes())
}

/// [`version_of`] over the bytes of a text, in one pass that splits and allocates nothing, which a proof can follow: three runs of digits joined by dots, then nothing, or a tail
/// that starts with `-` or `+` and holds ASCII letters, digits, dots and those two marks. A number past [`u32::MAX`] is no version.
fn version_of_bytes(text: &[u8]) -> Option<(u32, u32, u32)> {
    if text.len() > MAX_VERSION_BYTES {
        return None;
    }
    // The three numbers, none before its first digit; the place of the one being read, which a fourth run or a dot at the end takes past the last.
    let mut numbers: [Option<u32>; 3] = [None; 3];
    let (mut place, mut in_tail) = (0_usize, false);
    for &b in text {
        match b {
            b'-' | b'+' => in_tail = true,
            b'.' | b'0'..=b'9' | b'a'..=b'z' | b'A'..=b'Z' if in_tail => {}
            b'.' => place += 1,
            b'0'..=b'9' => {
                let number = numbers.get_mut(place)?;
                *number = Some(number.unwrap_or(0).checked_mul(10)?.checked_add(u32::from(b - b'0'))?);
            }
            _ => return None,
        }
    }
    match (place, numbers) {
        (2, [Some(major), Some(minor), Some(patch)]) => Some((major, minor, patch)),
        _ => None,
    }
}

/// What a start does about an update (see the module), from the version the settings record (`None` for none, or none that reads), the version of the build (`None` if it
/// does not read) and whether the settings were stored before this start: whether it says an update, and what it records. A notice already up is the caller's to weigh.
pub(crate) fn start_step(recorded: Option<(u32, u32, u32)>, running: Option<(u32, u32, u32)>, stored: bool) -> (bool, Record) {
    let update = match (recorded, running) {
        (Some(recorded), Some(running)) => running > recorded,
        (Some(_), None) => false,
        (None, _) => stored,
    };
    let record = if update {
        Record::Saved
    } else if recorded.is_some() {
        Record::Nothing
    } else {
        Record::Unsaved
    };
    (update, record)
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/ui-egui/src/help/update/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../kani-tests/crates/ui-egui/src/help/update/kani_proofs.rs"]
mod kani_proofs;
