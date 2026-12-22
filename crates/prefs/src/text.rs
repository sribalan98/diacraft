//! The store over a [`PrefsHost`]: `config.toml` as text in a place that is not a folder, for the browser and for tests.
//!
//! It does what craft-settings' store does for a file, on the TOML helpers craft-settings offers on every target: the text is parsed with its comments, read section by section so that
//! one that does not fit resets alone, and brought up to the current schema. A save merges what this run changed into the text as it is then, three ways, against the document last read
//! or written, so that comments, keys this build does not know and what another tab changed stay; an option both changed takes this run's value. A text that is not read (too big,
//! too many top-level keys, not TOML) is kept aside before anything is written over it and the defaults are used; a text from a newer build is shown and never written over.
//! **There is no quiet period before a save**: storage in a browser is written at once and is atomic, so a change is written at the next tick. A write that fails is tried again after
//! a wait that doubles.

use std::sync::Arc;
use std::time::Duration;

use craft_settings::SectionError;
use craft_settings::document::{self, deserialize_sections, merge_changes, merge_into, set_schema_version};
use craft_settings::migrate::{self, Upgrade};
use toml_edit::DocumentMut;
use web_time::Instant;

use super::files::PrefsError;
use super::host::PrefsHost;
use super::sections::Prefs;
use super::{MAX_CONFIG_BYTES, many_keys_note, newer_note, too_many_keys};
use crate::shown;

/// The first wait before a failed write is tried again; each failure doubles it.
const FIRST_RETRY: Duration = Duration::from_secs(1);

/// The longest wait between tries.
const MAX_RETRY: Duration = Duration::from_secs(30);

/// What a tick did.
pub(super) enum Saved {
    /// Nothing was waiting.
    Idle,
    /// A write is waiting for its time.
    Waiting(Duration),
    /// Written.
    Done,
    /// The write failed; the next try is after the duration.
    Failed(PrefsError, Duration),
}

pub(super) struct HostStore<T: Prefs> {
    host: Arc<dyn PrefsHost>,
    /// The document of the text as last read or written, brought up to the current schema: a save writes the values into it.
    doc: DocumentMut,
    /// The document this run's changes are counted from: the text as last read or written, before any migration run here, or, when opening wrote nothing, what opening made of it.
    base: DocumentMut,
    value: T,
    /// The text as last read or written: compared by content, so another program's change is seen.
    seen: Option<String>,
    /// The text that was kept aside and is not yet written over, so that it is kept once.
    kept: Option<String>,
    read_only: Option<String>,
    dirty: bool,
    /// The host held text when the store was opened.
    stored: bool,
    failures: u32,
    retry_at: Option<Instant>,
}

impl<T: Prefs> HostStore<T> {
    /// Reads the host's text. Never fails: what is wrong comes back as sentences for the person.
    pub(super) fn open(host: Arc<dyn PrefsHost>) -> (HostStore<T>, Vec<String>) {
        let new = document::new_document(T::SCHEMA_VERSION);
        let mut store = HostStore {
            host,
            // Defaults that do not serialize leave the base empty, which makes every key this run's, as craft-settings does.
            base: written_into(&new, &T::default()).unwrap_or_default(),
            doc: new,
            value: T::default(),
            seen: None,
            kept: None,
            read_only: None,
            dirty: false,
            stored: false,
            failures: 0,
            retry_at: None,
        };
        let mut notes = Vec::new();
        match store.host.read_config() {
            Err(e) => {
                notes.push(format!("the settings could not be read ({e}); the settings of this run are not saved"));
                store.read_only = Some(e.to_string());
            }
            Ok(None) => {}
            Ok(Some(text)) => {
                store.stored = true;
                match unread(&text) {
                    Some(why) => notes.push(match store.keep(&format!("{why}; they were not read"), &text) {
                        Ok(kept) => format!("{why}; they were not read, {kept}, and the defaults are in use"),
                        Err(said) => said,
                    }),
                    None => store.load(text, &mut notes),
                }
            }
        }
        (store, notes)
    }

    fn load(&mut self, text: String, notes: &mut Vec<String>) {
        let mut doc = match document::parse(&text) {
            Ok(doc) => doc,
            Err(_) => {
                let what = "the settings are not valid TOML";
                notes.push(match self.keep(what, &text) {
                    Ok(kept) => format!("{what}; {kept}, and the defaults are in use"),
                    Err(said) => said,
                });
                return;
            }
        };
        let base = doc.clone();
        match migrate::upgrade::<T>(&mut doc) {
            Ok(Upgrade::Current) => {}
            Ok(Upgrade::Migrated { .. }) => self.dirty = true,
            Ok(Upgrade::Newer { file }) => self.newer(file, notes),
            Err(e) => {
                notes.push(format!("the settings could not be brought up to date ({e}); they are left as they are"));
                self.read_only = Some(e.to_string());
                return;
            }
        }
        let (value, errors) = deserialize_sections::<T>(&doc);
        if let Some(reset) = recover_sections(&value, &errors, "the settings", notes) {
            self.value = reset;
            self.dirty = true;
        } else {
            self.value = value;
        }
        self.doc = doc;
        self.base = base;
        self.seen = Some(text);
    }

    /// Keeps `text`, which is not read, where a person can find it, before a save writes over it: where it is kept, in words. When it cannot be kept at all the store is read-only for
    /// the run, so that no save writes over the only copy, and the error is the sentence that says so, `what` being why the text is not read.
    fn keep(&mut self, what: &str, text: &str) -> Result<String, String> {
        match self.host.keep_broken(text) {
            Ok(place) => {
                self.kept = Some(text.to_owned());
                Ok(format!("a copy is kept in {place}"))
            }
            Err(e) => {
                let why = format!("{what}, and a copy could not be kept ({e}); the settings of this run are kept in memory only");
                self.read_only = Some(why.clone());
                Err(why)
            }
        }
    }

    fn newer(&mut self, file: u32, notes: &mut Vec<String>) {
        notes.push(newer_note(file, T::SCHEMA_VERSION));
        self.read_only = Some(format!("the settings have version {file}, newer than this build's {}", T::SCHEMA_VERSION));
    }

    pub(super) fn get(&self) -> &T {
        &self.value
    }

    /// Whether the host held text when the store was opened (a text that could not be read too).
    pub(super) fn stored(&self) -> bool {
        self.stored
    }

    /// Replaces the value as [`HostStore::set`] does, but leaves it to be written with the next change that is somebody's: a change a tick would not write.
    pub(super) fn set_unsaved(&mut self, value: T) -> bool {
        let waiting = self.dirty;
        let changed = self.set(value);
        self.dirty = waiting;
        changed
    }

    /// What opening changed (the editing language a profile took from the system, values brought into range) waits to be saved with the first change that is somebody's: a
    /// host that is a browser's storage holds nothing of a person who has set nothing.
    pub(super) fn settle(&mut self) {
        self.dirty = false;
        // What opening changed is nobody's change: a save merges what is changed after it. A value that cannot be written as TOML keeps the base, and the save says why.
        if let Ok(base) = written_into(&self.doc, &self.value) {
            self.base = base;
        }
    }

    pub(super) fn read_only(&self) -> Option<&str> {
        self.read_only.as_deref()
    }

    /// Replaces the value; whether it differs. A change is written at the next tick.
    pub(super) fn set(&mut self, value: T) -> bool {
        if value == self.value {
            return false;
        }
        self.value = value;
        self.dirty = true;
        true
    }

    pub(super) fn tick(&mut self, now: Instant) -> Saved {
        if !self.dirty || self.read_only.is_some() {
            return Saved::Idle;
        }
        if let Some(at) = self.retry_at
            && now < at
        {
            return Saved::Waiting(at.saturating_duration_since(now));
        }
        match self.save() {
            Ok(()) => Saved::Done,
            Err(e) => {
                self.failures = self.failures.saturating_add(1);
                let wait = retry_delay(self.failures);
                self.retry_at = Some(now + wait);
                Saved::Failed(e, wait)
            }
        }
    }

    /// Writes now, whatever the waiting says. Writes the text once even when nothing changed, as craft-settings writes its file.
    pub(super) fn flush(&mut self) -> Result<(), PrefsError> {
        if let Some(why) = &self.read_only {
            return Err(PrefsError::ReadOnly(why.clone()));
        }
        if !self.dirty && self.seen.is_some() {
            return Ok(());
        }
        self.save()
    }

    fn save(&mut self) -> Result<(), PrefsError> {
        if let Some(why) = &self.read_only {
            return Err(PrefsError::ReadOnly(why.clone()));
        }
        let theirs = self.what_another_program_wrote()?;
        let ours = written_into(&self.doc, &self.value)?;
        let merged = theirs.map(|mut theirs| {
            merge_changes::<T>(&self.base, &ours, &mut theirs);
            theirs
        });
        let text = document::render(merged.as_ref().unwrap_or(&ours));
        if text.len() > MAX_CONFIG_BYTES {
            return Err(PrefsError::Refused(format!(
                "the settings would be more than {MAX_CONFIG_BYTES} bytes, which is more than settings may take"
            )));
        }
        self.host.write_config(&text)?;
        match merged {
            Some(merged) => {
                // As craft-settings does on the desktop: the value is what was written, so that the next save does not write this run's old values over the other's keys. A
                // value that does not fit reads as its default.
                self.value = deserialize_sections::<T>(&merged).0;
                self.doc = merged;
            }
            None => self.doc = ours,
        }
        self.base = self.doc.clone();
        self.seen = Some(text);
        self.kept = None;
        self.dirty = false;
        self.failures = 0;
        self.retry_at = None;
        Ok(())
    }

    /// The document of the text when another program (another tab) wrote it since this store last read or wrote it, for a save to merge this run's changes into; `None` when there is
    /// nothing to merge. A text that is not read is kept aside first. A text of a newer build, one that cannot be brought up to date, or one that is not read and cannot be kept is
    /// left as it is and the store is read-only.
    fn what_another_program_wrote(&mut self) -> Result<Option<DocumentMut>, PrefsError> {
        let Some(text) = self.host.read_config()? else { return Ok(None) };
        if self.seen.as_deref() == Some(text.as_str()) || text.trim().is_empty() {
            return Ok(None);
        }
        let parsed = if unread(&text).is_some() { None } else { document::parse(&text).ok() };
        let Some(mut doc) = parsed else {
            if self.kept.as_deref() != Some(text.as_str())
                && let Err(said) = self.keep("the settings another program wrote are not read", &text)
            {
                return Err(PrefsError::ReadOnly(said));
            }
            return Ok(None);
        };
        match migrate::upgrade::<T>(&mut doc) {
            Ok(Upgrade::Newer { file }) => {
                let mut ignored = Vec::new();
                self.newer(file, &mut ignored);
                Err(PrefsError::ReadOnly(self.read_only.clone().unwrap_or_default()))
            }
            Err(e) => {
                self.read_only = Some(e.to_string());
                Err(PrefsError::ReadOnly(e.to_string()))
            }
            Ok(_) => Ok(Some(doc)),
        }
    }
}

/// `doc` with `value` written into it, at the current schema.
fn written_into<T: Prefs>(doc: &DocumentMut, value: &T) -> Result<DocumentMut, PrefsError> {
    let mut doc = doc.clone();
    merge_into(&mut doc, value).map_err(|e| PrefsError::Io(format!("the settings cannot be written as TOML: {e}")))?;
    set_schema_version(&mut doc, T::SCHEMA_VERSION);
    Ok(doc)
}

/// Why `text` is not read, when it is not: it is too big, or has too many top-level keys.
fn unread(text: &str) -> Option<String> {
    if text.len() > MAX_CONFIG_BYTES {
        Some(format!("the settings are {} bytes, more than the {MAX_CONFIG_BYTES} bytes settings may take", text.len()))
    } else {
        too_many_keys(text).map(|keys| many_keys_note("the settings have", keys))
    }
}

/// The wait after `failures` failed writes in a row: 1 s, 2 s, 4 s, up to 30 s.
pub(super) fn retry_delay(failures: u32) -> Duration {
    let doublings = failures.saturating_sub(1).min(16);
    FIRST_RETRY.saturating_mul(2_u32.saturating_pow(doublings)).min(MAX_RETRY)
}

/// craft-settings recovers individual values. DiaCraft resets the top-level section that owns each bad value.
/// Omit those sections from the typed settings so serde supplies their defaults, leaving the stored TOML and its unknown keys alone.
pub(super) fn recover_sections<T: Prefs>(value: &T, errors: &[SectionError], source: &str, notes: &mut Vec<String>) -> Option<T> {
    if errors.is_empty() {
        return None;
    }
    let reset = toml_edit::ser::to_document(value).map_err(|e| e.to_string()).and_then(|mut typed| {
        for error in errors {
            // SectionError holds a dotted path. DiaCraft's top-level section names are bare identifiers.
            let section = error.section.split('.').next().unwrap_or(&error.section);
            typed.remove(section);
        }
        toml_edit::de::from_document(typed).map_err(|e| e.to_string())
    });
    let (value, defaults) = match reset {
        Ok(value) => (Some(value), "the section's defaults are in use"),
        Err(e) => {
            notes.push(format!("the settings sections could not be reset ({})", shown(&e, 160)));
            (None, "only invalid values use defaults")
        }
    };
    for error in errors {
        let target = match error.section.split_once('.') {
            Some((section, key)) => format!("the setting {} in [{}]", shown(key, 80), shown(section, 40)),
            None => format!("the [{}] section", shown(&error.section, 40)),
        };
        notes.push(format!("{target} of {source} does not fit ({}); {defaults}", shown(&error.message, 160)));
    }
    value
}
