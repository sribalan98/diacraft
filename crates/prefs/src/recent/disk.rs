//! Where the desktop keeps the list of recent drawings, and how it reads, locks and writes `recent.toml`.
//!
//! The list goes in the platform's folder for state ([`recent_dir`], `state_dir`), apart from `config.toml`, and beside it when craft-settings'
//! rules put the settings somewhere of the person's choosing: portable mode, `DIACRAFT_CONFIG_DIR` set to a folder, a folder the program names.
//! There is no list at all under `DIACRAFT_NO_PREFS`, an empty `DIACRAFT_CONFIG_DIR` or a profile in memory. The rule reads the environment
//! through a [`Probe`], so a test gives its own and never touches the person's folders.
//!
//! [`read`] and [`write_merged`] treat the file as hostile input and share it with other windows under the lock `recent.toml.lock`.

mod lock;
mod os;
mod recent_options;
mod recent_rule;

pub use os::Os;
pub use recent_options::RecentOptions;
pub use recent_rule::RecentRule;

use lock::Lock;
use std::ffi::OsString;
use std::fs;
use std::io::Read as _;
use std::path::{Path, PathBuf};

use craft_atomic::{NewFilePermissions, WriteOptions};
use craft_settings::paths::Rule;
use craft_settings::{Location, Probe, Settings, recovery};

use super::{Backend, MAX_RECENT_FILE_BYTES, RECENT_FILE, RECENT_LOCK, RECENT_VERSION, RecentChange, RecentList, RecentStore, Unreadable, parse};
use crate::disk::settings_place;
use crate::sections::EnginePrefs;

/// Where the list goes: a folder, or none, and why.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RecentPlace {
    /// The folder of `recent.toml`; `None`: no file.
    pub dir: Option<PathBuf>,
    pub rule: RecentRule,
}

/// What opening the store found, for the person and the log: where the list is, and what was wrong (no note names a path of the list).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RecentReport {
    /// The folder of `recent.toml`, when there is one.
    pub dir: Option<PathBuf>,
    /// Why it is there, or why there is none, in words.
    pub rule: String,
    /// What was wrong and what was done about it, each a sentence.
    pub notes: Vec<String>,
}

/// What reading the file gave.
pub(crate) struct ReadList {
    /// The list; `None` when the file is there and could neither be read nor moved aside (the list then lives for the run, and the file is never written).
    pub list: Option<RecentList>,
    pub newer: bool,
    pub note: Option<String>,
    /// The file is damaged and another window holds the lock: it was left as it is, and the list is not read from it this time.
    pub busy: bool,
}

/// What a write gave.
pub(crate) struct Written {
    /// The list as written: the file's, with the window's changes merged in.
    pub list: RecentList,
    /// The file now there was written by a newer build: it was left as it is.
    pub newer: bool,
    pub note: Option<String>,
    /// How many favourites asked for were not made, the list as it is now being full of them.
    pub refused: usize,
}

enum Bounded {
    TooBig(usize),
    Bytes(Vec<u8>),
}

impl RecentStore {
    /// Opens the list on the desktop. Never fails: a file that cannot be read is said in the report, and the list starts empty.
    pub fn open(options: RecentOptions) -> (RecentStore, RecentReport) {
        let place = recent_dir(&options.location, &options.probe, options.os);
        let home = home_of(&options.probe, options.os);
        let rule = place.rule.to_string();
        let Some(dir) = place.dir else {
            let store = if place.rule == RecentRule::NoStateFolder { RecentStore::in_memory() } else { RecentStore::off() };
            return (store.with_home(home), RecentReport { dir: None, rule, notes: Vec::new() });
        };
        let read = read(&dir);
        let mut notes: Vec<String> = read.note.into_iter().collect();
        // A damaged file another window holds the lock on: the list is kept all the same, empty until the next write reads it.
        let list = read.list.or_else(|| read.busy.then(RecentList::default));
        let mut store = match (list, read.newer) {
            (Some(list), false) => {
                let mut store = RecentStore::with_backend(Backend::Disk(dir.clone()));
                store.list = list;
                store
            }
            (Some(list), true) => {
                let mut store = RecentStore::with_backend(Backend::Disk(dir.clone()));
                store.list = list;
                store.newer = true;
                notes.push(newer_note());
                store
            }
            // A file that could not be read or moved aside: the list lives for the run, and the file is left as it is.
            (None, _) => RecentStore::in_memory(),
        };
        store.home = home;
        (store, RecentReport { dir: Some(dir), rule, notes })
    }

    /// Opens the list this process's environment names: none under `DIACRAFT_NO_PREFS` or an empty `DIACRAFT_CONFIG_DIR`, the folder `DIACRAFT_CONFIG_DIR`
    /// names, a portable one, else the platform's folder for state.
    pub fn open_from_env() -> (RecentStore, RecentReport) {
        let location = crate::disk::location_for(&|key| std::env::var_os(key));
        RecentStore::open(RecentOptions::new(location))
    }
}

/// An absolute path from a variable, or nothing: a relative or empty value is ignored (the XDG rule, used for every variable here).
fn absolute(value: Option<OsString>) -> Option<PathBuf> {
    value.filter(|v| !v.is_empty()).map(PathBuf::from).filter(|p| p.is_absolute())
}

/// Where the list of recent drawings is kept, for settings opened at `location` with `probe` on `os`. Reads only what `probe` gives.
pub fn recent_dir(location: &Location, probe: &Probe, os: Os) -> RecentPlace {
    let Some(resolved) = settings_place(location, probe) else { return RecentPlace { dir: None, rule: RecentRule::NoPrefs } };
    match resolved.rule {
        Rule::Memory | Rule::Isolated(_) => RecentPlace { dir: None, rule: RecentRule::Isolated },
        Rule::Override | Rule::EnvVar(_) | Rule::Portable => RecentPlace { dir: resolved.dir, rule: RecentRule::BesideConfig },
        Rule::Platform | Rule::Fallback => match state_dir(probe, os) {
            Some(base) => RecentPlace { dir: Some(base.join(<EnginePrefs as Settings>::APP_ID)), rule: RecentRule::StateFolder },
            None => RecentPlace { dir: None, rule: RecentRule::NoStateFolder },
        },
    }
}

/// The platform's folder for state, before the app's own folder is added: on Linux and every system that is not Windows or macOS,
/// `$XDG_STATE_HOME` when it is an absolute path, else `~/.local/state` (a relative or empty one is ignored, as the XDG Base Directory
/// Specification says); on Windows `%LOCALAPPDATA%`, which a roaming profile does not carry (not `%APPDATA%`, where `config.toml` is); on
/// macOS `~/Library/Application Support`, the folder of `config.toml`.
fn state_dir(probe: &Probe, os: Os) -> Option<PathBuf> {
    match os {
        Os::Linux => absolute((probe.env)("XDG_STATE_HOME")).or_else(|| home_of(probe, os).map(|home| home.join(".local").join("state"))),
        Os::Windows => absolute((probe.env)("LOCALAPPDATA")),
        // Application Support, where `config.toml` is: the platform has no folder of its own for state.
        Os::MacOs => probe.platform_config_dir.clone().filter(|p| p.is_absolute()),
    }
}

/// The person's home folder, from the environment the probe reads: `HOME`, and `USERPROFILE` on Windows.
fn home_of(probe: &Probe, os: Os) -> Option<PathBuf> {
    match os {
        Os::Windows => absolute((probe.env)("USERPROFILE")),
        Os::Linux | Os::MacOs => absolute((probe.env)("HOME")),
    }
}

/// What to tell the person about a file of a newer build.
pub(crate) fn newer_note() -> String {
    format!(
        "{RECENT_FILE} was written by a newer DiaCraft (list version newer than {RECENT_VERSION}); it is read as far as this one understands it and left as it is, so the recent drawings of this run are not kept"
    )
}

/// Reads `dir/recent.toml`: by size first, only a regular file, never past [`MAX_RECENT_FILE_BYTES`]. A file that is too big, is not text or
/// is not TOML is moved aside unread (`recent.broken-<time>.toml`) and the list starts empty; one that cannot be moved aside is left alone,
/// and the list lives for the run. It is moved only under the lock, and only if it is still damaged when read again under it, since another
/// window may be writing a good one; while another window holds the lock it is left as it is, and the next write reads it again.
pub(crate) fn read(dir: &Path) -> ReadList {
    read_file(dir, false)
}

/// [`read`], by a caller that holds the lock (`locked`), under which a damaged file is moved aside.
fn read_file(dir: &Path, locked: bool) -> ReadList {
    let path = dir.join(RECENT_FILE);
    let meta = match metadata(&path) {
        Ok(meta) => meta,
        Err(list) => return list,
    };
    let unreadable = match read_bounded(&path, meta.len()) {
        Ok(Bounded::Bytes(bytes)) => match parse(&bytes) {
            Ok(parsed) => return ReadList { list: Some(parsed.list), newer: parsed.newer.is_some(), note: parsed.note, busy: false },
            Err(why) => why,
        },
        Ok(Bounded::TooBig(n)) => Unreadable::TooBig(n),
        Err(e) => {
            return ReadList {
                list: None,
                newer: false,
                note: Some(format!("{RECENT_FILE} could not be read ({}); the list of recent drawings lives for this run only", e.kind())),
                busy: false,
            };
        }
    };
    if !locked {
        return reread(dir, &unreadable);
    }
    set_aside(&path, unreadable)
}

fn metadata(path: &Path) -> Result<fs::Metadata, ReadList> {
    let meta = match fs::metadata(path) {
        Ok(meta) => meta,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            return Err(ReadList { list: Some(RecentList::default()), newer: false, note: None, busy: false });
        }
        Err(e) => {
            return Err(ReadList {
                list: None,
                newer: false,
                note: Some(format!("{RECENT_FILE} could not be read ({}); the list of recent drawings lives for this run only", e.kind())),
                busy: false,
            });
        }
    };
    // A folder, a device or a pipe (a link to `/dev/zero`) would be read without end, or waited for: it is never read.
    if !meta.is_file() {
        return Err(ReadList {
            list: None,
            newer: false,
            note: Some(format!("{RECENT_FILE} is not a regular file, and it was not read; the list of recent drawings lives for this run only")),
            busy: false,
        });
    }
    Ok(meta)
}

fn read_bounded(path: &Path, len: u64) -> std::io::Result<Bounded> {
    if len > MAX_RECENT_FILE_BYTES as u64 {
        return Ok(Bounded::TooBig(usize::try_from(len).unwrap_or(usize::MAX)));
    }
    Ok(Bounded::Bytes(read_capped(path)?))
}

fn reread(dir: &Path, unreadable: &Unreadable) -> ReadList {
    // Another window may be writing a good file: it is read again under the lock, and moved only if it is still damaged then.
    match Lock::take(&dir.join(RECENT_LOCK)) {
        Ok(lock) => {
            let again = read_file(dir, true);
            drop(lock);
            again
        }
        Err(_) => ReadList {
            list: None,
            newer: false,
            note: Some(format!("{}; another DiaCraft window is changing the list, so it is left as it is for now", unreadable.words())),
            busy: true,
        },
    }
}

fn set_aside(path: &Path, unreadable: Unreadable) -> ReadList {
    match recovery::move_aside(path) {
        Ok(moved) => {
            let name = moved.file_name().map_or_else(String::new, |n| n.to_string_lossy().into_owned());
            ReadList {
                list: Some(RecentList::default()),
                newer: false,
                note: Some(format!(
                    "{}; it was moved aside, unread, as {} beside it, and the list of recent drawings starts empty",
                    unreadable.words(),
                    crate::shown(&name, 80)
                )),
                busy: false,
            }
        }
        Err(e) => ReadList {
            list: None,
            newer: false,
            note: Some(format!(
                "{}, and it could not be moved aside ({}); the list of recent drawings lives for this run only",
                unreadable.words(),
                e.kind()
            )),
            busy: false,
        },
    }
}

/// The file's bytes, never more than one past the cap.
fn read_capped(path: &Path) -> std::io::Result<Vec<u8>> {
    let file = fs::File::open(path)?;
    let mut bytes = Vec::new();
    file.take(MAX_RECENT_FILE_BYTES as u64 + 1).read_to_end(&mut bytes)?;
    Ok(bytes)
}

/// Makes the folder with the person's own rights only.
fn make_dir(dir: &Path) -> std::io::Result<()> {
    let mut builder = fs::DirBuilder::new();
    builder.recursive(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::DirBuilderExt;
        builder.mode(0o700);
    }
    builder.create(dir)
}

/// Merges `changes` into `dir/recent.toml` as it is now, under the lock, and writes the result whole. An error is in words with no path of the list.
/// The folder is made with the person's own rights only (`0700` on Linux and macOS), the file is merged by path and written through
/// `craft-atomic` (`0600`), and a result past [`MAX_RECENT_FILE_BYTES`] is refused before the file is touched, so the old file stays. A lock
/// another window holds is waited for a moment (a write runs on the window's thread) and then left for the next tick; a platform with no
/// locks writes without one.
pub(crate) fn write_merged(dir: &Path, changes: &[RecentChange]) -> Result<Written, String> {
    make_dir(dir).map_err(|e| format!("the folder of the list of recent drawings could not be made ({})", e.kind()))?;
    let lock = Lock::take(&dir.join(RECENT_LOCK))?;
    let read = read_file(dir, true);
    let Some(mut list) = read.list else {
        return Err(read.note.unwrap_or_else(|| format!("{RECENT_FILE} could not be read")));
    };
    if read.newer {
        drop(lock);
        return Ok(Written { list, newer: true, note: read.note, refused: 0 });
    }
    let mut refused = 0_usize;
    for change in changes {
        // The cap is held for the list as another window has made it, not only as this window saw it.
        if matches!(change, RecentChange::Favorite { path, on: true, .. } if list.favorites_full(path)) {
            refused = refused.saturating_add(1);
        }
        list.apply(change);
    }
    let text = super::render(&list);
    if text.len() > MAX_RECENT_FILE_BYTES {
        drop(lock);
        return Err(Unreadable::TooBig(text.len()).words());
    }
    crate::written(
        WriteOptions::default().with_new_file_permissions(NewFilePermissions::Private).atomic_write(&dir.join(RECENT_FILE), text.as_bytes()),
    )
    .map_err(|e| format!("the list of recent drawings could not be written ({})", e.kind()))?;
    drop(lock);
    Ok(Written { list, newer: false, note: read.note, refused })
}
