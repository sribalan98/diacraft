//! The platform's bin.

use std::collections::HashSet;
use std::ffi::OsString;
use std::fs::File;
use std::io::Read;
use std::path::{Path, PathBuf};

use diacraft_engine::shown;
use diacraft_ui_egui::system_bin::{SystemBin, Taken, not_movable, platform_bin_name};

#[cfg(windows)]
use super::Listed;
#[cfg(any(windows, test))]
use super::Listing;
use super::{SHOWN_ERROR, SafetyNet};

/// How many times the index's lock is tried for before a window does without it: a second in all, with [`LOCK_WAIT`] between two tries.
#[cfg(any(windows, test))] // Only Windows has a safety net, and the tests.
const LOCK_TRIES: u32 = 100;

/// How many bytes of a file and of its copy are compared at a time.
const COMPARED_AT_ONCE: usize = 64 << 10;

/// Where the current user's settings of each volume's Recycle Bin are, under `HKEY_CURRENT_USER`: a subkey for each volume, named by its GUID in braces.
#[cfg(windows)]
const BIN_VOLUMES: &str = r"Software\Microsoft\Windows\CurrentVersion\Explorer\BitBucket\Volume"; // brand-ok: a registry path the system defines

/// Where the policy that turns the Recycle Bin off is (`NoRecycleFiles`), under `HKEY_CURRENT_USER` and `HKEY_LOCAL_MACHINE`.
#[cfg(windows)]
const EXPLORER_POLICIES: &str = r"Software\Microsoft\Windows\CurrentVersion\Policies\Explorer"; // brand-ok: a registry path the system defines

/// The longest path the check lets through, in UTF-16 units and written as the shell is given it (`C:\...`): Windows' old limit of 260, less the end of the text.
#[cfg(any(windows, test))]
const LONGEST_PATH: usize = 259;

#[cfg(any(windows, test))]
const ON_A_NETWORK: &str = "it is on a network path";

#[cfg(any(windows, test))]
const ON_NO_DRIVE: &str = "its path does not lead to a drive letter";

/// A megabyte as the Recycle Bin's settings count it.
#[cfg(any(windows, test))]
const MB: u64 = 1 << 20;

/// What a file may lack of the bin's whole limit and still be too large for it.
#[cfg(any(windows, test))]
const LIMIT_SLACK: u64 = 64 << 10;

/// The most volume subkeys of the settings that are looked at.
#[cfg(any(windows, test))]
const MOST_VOLUMES: usize = 64;

/// What the check says of a file the bin must not be asked to take.
#[derive(Clone, Debug, PartialEq, Eq)]
#[cfg_attr(not(any(windows, test)), expect(dead_code, reason = "only Windows' check, and the tests, make one"))]
pub(super) enum Verdict {
    /// The bin cannot be shown to take it: why. The person may delete it permanently, after they have said so a second time.
    NoBin(String),
    /// It cannot be reached, or its path is no file's: it is refused, and no permanent delete is offered.
    Refused(String),
}

/// The platform's bin.
pub struct DesktopBin {
    name: &'static str,
    mover: Mover,
    check: Check,
    pub(super) net: Option<SafetyNet>,
}

/// What the current user's settings say of one volume's Recycle Bin, as far as they could be read.
#[cfg(any(windows, test))]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct BinSettings {
    /// `NukeOnDelete`: not 0 when files are removed at once and not recycled.
    nuke: Option<u32>,
    /// `MaxCapacity`: the most the bin holds, in MB.
    capacity_mb: Option<u32>,
}

/// What moves a file to the bin: the crate's call, or a test's.
type Mover = Box<dyn Fn(&Path) -> Result<(), trash::Error> + Send + Sync>;

/// A look at a path before the mover is asked: why it must not be asked, or `None` when it may be.
type Check = Box<dyn Fn(&Path) -> Option<Verdict> + Send + Sync>;

impl DesktopBin {
    /// The bin of this machine. On Windows `copies` is the folder its safety copies go to ([`COPIES_FOLDER`](crate::system_bin::COPIES_FOLDER) in DiaCraft's folder for state), and with `None` no copy
    /// can be made, so nothing is moved to the Recycle Bin; elsewhere no copy is made.
    pub fn system(copies: Option<PathBuf>) -> DesktopBin {
        let bin = DesktopBin::with_mover(platform_bin_name(), Box::new(|path| trash::delete(path))).checked_by(Box::new(platform_check));
        with_platform_net(bin, copies)
    }

    /// A bin named `name` whose moves are `mover`'s: for the tests of what the adapter makes of an answer. It has no check of its own and keeps no copy.
    pub fn with_mover(name: &'static str, mover: Mover) -> DesktopBin {
        DesktopBin { name, mover, check: Box::new(|_| None), net: None }
    }

    /// This bin, which keeps a copy of a file in `folder` while it is moved, and looks for it in `listing` afterwards.
    #[cfg(any(windows, test))]
    pub(super) fn with_safety_net(mut self, folder: Option<PathBuf>, listing: Listing) -> DesktopBin {
        self.net = Some(SafetyNet { folder, listing, lock_tries: LOCK_TRIES });
        self
    }

    /// This bin, which looks at a path with `check` before its mover is asked.
    pub(super) fn checked_by(mut self, check: Check) -> DesktopBin {
        self.check = check;
        self
    }

    /// Asks the mover to take the file at `path`; an error of its, or a panic, in words.
    fn move_it(&self, path: &Path) -> Result<(), String> {
        match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| (self.mover)(path))) {
            Ok(Ok(())) => Ok(()),
            Ok(Err(e)) => Err(words(&e, self.name)),
            Err(_) => Err(format!("the {} stopped with an internal error, and the file was left where it is", self.name)),
        }
    }
}

impl SystemBin for DesktopBin {
    fn name(&self) -> &str {
        self.name
    }

    fn cannot_take(&self, path: &Path) -> Option<String> {
        // What is nothing to act on is `take`'s to refuse, and is never offered for a permanent delete.
        if unfit(path).is_some() {
            return None;
        }
        match (self.check)(path)? {
            Verdict::NoBin(why) => Some(why),
            Verdict::Refused(_) => None,
        }
    }

    fn take(&self, path: &Path, copied: &dyn Fn(&Path)) -> Result<Taken, String> {
        if let Some(reason) = unfit(path) {
            return Err(reason);
        }
        // Whether this file may be given to the bin at all, decided before the mover is asked, whoever calls.
        match (self.check)(path) {
            Some(Verdict::NoBin(why)) => return Err(format!("it cannot be moved to the {}: {why}", self.name)),
            Some(Verdict::Refused(reason)) => return Err(reason),
            None => {}
        }
        // A link is moved with no copy: what it leads to stays.
        let link = std::fs::symlink_metadata(path).is_ok_and(|found| found.file_type().is_symlink());
        let Some(net) = self.net.as_ref().filter(|_| !link) else { return self.move_it(path).map(|()| Taken::InBin) };
        // No copy, no move.
        let copy = net.keep(path).map_err(|why| format!("no safety copy could be made: {why}"))?;
        copied(&copy);
        // What the bin holds before the move, so that an older drawing of the same name is not taken for this one.
        let before: Option<HashSet<OsString>> = net.listed().map(|items| items.into_iter().map(|item| item.id).collect());
        let folder = path.parent().and_then(|folder| std::fs::canonicalize(folder).ok());
        let since = jiff::Timestamp::now().as_second();
        let moved = self.move_it(path);
        // A move that failed with something at the path deleted nothing. One that said all was well may have been followed by a program that made a file there again (a
        // sync client), so only the copy's own bytes there show that nothing is lost; otherwise the bin's list below decides what becomes of the copy.
        if std::fs::symlink_metadata(path).is_ok() && (moved.is_err() || holds_the_bytes_of(path, &copy)) {
            net.forget(&copy);
            return Err(moved.err().unwrap_or_else(|| format!("the {} did not take it: it is still in its folder", self.name)));
        }
        let found = moved.is_ok()
            && match (&before, &folder, path.file_name()) {
                (Some(before), Some(folder), Some(name)) => net.shows(name, folder, before, since),
                _ => false,
            };
        if found {
            net.forget(&copy);
            Ok(Taken::InBin)
        } else {
            Ok(Taken::NotShown { copy })
        }
    }

    fn delete_copy(&self, copy: &Path) -> Result<(), String> {
        self.net.as_ref().ok_or_else(|| "no copy is kept here".to_owned())?.delete(copy)
    }

    fn kept_copies(&self) -> Option<(usize, PathBuf)> {
        self.net.as_ref()?.kept()
    }

    /// Deletes one file, or one link and not what it leads to, with the standard library: only where the check says, now, that the bin cannot take it.
    fn delete_permanently(&self, path: &Path) -> Result<(), String> {
        if let Some(reason) = unfit(path) {
            return Err(reason);
        }
        match (self.check)(path) {
            Some(Verdict::NoBin(_)) => {
                std::fs::remove_file(path).map_err(|e| format!("it could not be deleted ({})", shown(&e.to_string(), SHOWN_ERROR)))
            }
            Some(Verdict::Refused(reason)) => Err(reason),
            None => Err(format!("the {} can take it now, so it was not deleted permanently", self.name)),
        }
    }
}

#[cfg(windows)]
fn with_platform_net(bin: DesktopBin, copies: Option<PathBuf>) -> DesktopBin {
    bin.with_safety_net(copies, Box::new(recycle_bin_listing))
}

#[cfg(not(windows))]
fn with_platform_net(bin: DesktopBin, _copies: Option<PathBuf>) -> DesktopBin {
    bin
}

/// The Recycle Bin's items, as the crate lists them.
#[cfg(windows)]
fn recycle_bin_listing() -> Result<Vec<Listed>, String> {
    let items = trash::os_limited::list().map_err(|e| e.to_string())?;
    Ok(items.into_iter().map(|item| Listed { id: item.id, name: item.name, folder: item.original_parent, deleted: item.time_deleted }).collect())
}

/// Whether `path` is a plain file, not a link, that holds the bytes of `copy`. What cannot be read is not shown to hold them.
fn holds_the_bytes_of(path: &Path, copy: &Path) -> bool {
    let length = |at: &Path| std::fs::symlink_metadata(at).ok().filter(std::fs::Metadata::is_file).map(|found| found.len());
    let (Some(there), Some(kept)) = (length(path), length(copy)) else { return false };
    there == kept && same_start(path, copy, kept).unwrap_or(false)
}

/// Whether the first `length` bytes of the two files are the same, read a piece at a time.
fn same_start(a: &Path, b: &Path, length: u64) -> std::io::Result<bool> {
    let (mut a, mut b) = (File::open(a)?, File::open(b)?);
    let (mut of_a, mut of_b) = (vec![0_u8; COMPARED_AT_ONCE], vec![0_u8; COMPARED_AT_ONCE]);
    let mut left = length;
    while left > 0 {
        let take = usize::try_from(left).unwrap_or(COMPARED_AT_ONCE).min(COMPARED_AT_ONCE);
        let (Some(of_a), Some(of_b)) = (of_a.get_mut(..take), of_b.get_mut(..take)) else { return Ok(false) };
        a.read_exact(of_a)?;
        b.read_exact(of_b)?;
        if of_a != of_b {
            return Ok(false);
        }
        left = left.saturating_sub(take as u64);
    }
    Ok(true)
}

/// What Windows says of a file its bin must not be asked to take, or `None` when it may be asked. Only Windows has a check of its own (the module's words say why): here it
/// asks the file system what [`no_recycle_bin`] decides from.
#[cfg(windows)]
fn platform_check(path: &Path) -> Option<Verdict> {
    no_recycle_bin(
        &path.to_string_lossy(),
        || {
            // The folder is made whole and the file's name is kept, as the crate does it before it asks the shell: a link moves from the folder it is in.
            let folder = std::fs::canonicalize(path.parent()?).ok()?;
            Some(folder.join(path.file_name()?).to_string_lossy().into_owned())
        },
        |root| std::fs::symlink_metadata(format!("{root}$Recycle.Bin")).is_ok_and(|found| found.is_dir()),
        // A volume mounted in a folder is what `canonicalize` leaves as a link.
        |folder| std::fs::symlink_metadata(folder).is_ok_and(|found| !found.file_type().is_symlink()),
        |letter| recycle_bin_settings(letter, path),
    )
}

/// Why the settings of drive `letter`'s Recycle Bin say that it will not take the file at `path` ([`over_the_settings`]), read from the registry; `None` when they do not
/// say so, or cannot be read.
#[cfg(windows)]
fn recycle_bin_settings(letter: char, path: &Path) -> Option<String> {
    use windows_registry::{CURRENT_USER, LOCAL_MACHINE};
    let policy_off = [CURRENT_USER, LOCAL_MACHINE]
        .into_iter()
        .any(|hive| hive.open(EXPLORER_POLICIES).and_then(|key| key.get_u32("NoRecycleFiles")).is_ok_and(|value| value == 1));
    // A size that cannot be read is no size: only the policy and `NukeOnDelete` then decide.
    let len = std::fs::symlink_metadata(path).map_or(0, |found| found.len());
    let settings = CURRENT_USER.open(BIN_VOLUMES).ok().and_then(|volumes| {
        let name = volume_of_drive(letter, volumes.keys().ok()?, |volume| {
            std::fs::canonicalize(volume).ok().map(|root| root.to_string_lossy().into_owned())
        })?;
        let volume = volumes.open(&name).ok()?;
        Some(BinSettings { nuke: volume.get_u32("NukeOnDelete").ok(), capacity_mb: volume.get_u32("MaxCapacity").ok() })
    });
    over_the_settings(letter, len, policy_off, settings)
}

#[cfg(not(windows))]
fn platform_check(_path: &Path) -> Option<Verdict> {
    None
}

/// The drive letter a path begins with, and what follows the `\` after it: `C:\a\b` gives `C` and `a\b`.
#[cfg(any(windows, test))]
fn drive_of(path: &str) -> Option<(char, &str)> {
    let mut chars = path.chars();
    let letter = chars.next().filter(char::is_ascii_alphabetic)?;
    Some((letter, chars.as_str().strip_prefix(r":\")?))
}

/// Why the bin cannot be shown to take a path whose text begins like a share's or a device's, or `None` for any other text. A forward slash counts as a backslash, as
/// Windows reads it.
#[cfg(any(windows, test))]
fn share_or_device(path: &str) -> Option<&'static str> {
    let path = path.replace('/', r"\");
    let after = path.strip_prefix(r"\\")?;
    match after.strip_prefix(r"?\") {
        // `\\?\C:\...` is a drive's path written whole.
        Some(rest) if drive_of(rest).is_some() => None,
        Some(rest) if rest.get(..4).is_some_and(|start| start.eq_ignore_ascii_case(r"UNC\")) => Some(ON_A_NETWORK),
        Some(_) => Some(ON_NO_DRIVE),
        None if after.starts_with(r".\") => Some(ON_NO_DRIVE),
        None => Some(ON_A_NETWORK),
    }
}

/// Why the settings say that the Recycle Bin of drive `letter` will not take a file of `len` bytes, as words that follow "It cannot be moved because "; `None` when they
/// do not say so, or nothing could be read. `policy_off`: a policy turns the bin off. A file within the limit is taken: the bin makes room for it.
#[cfg(any(windows, test))]
fn over_the_settings(letter: char, len: u64, policy_off: bool, settings: Option<BinSettings>) -> Option<String> {
    if policy_off {
        return Some("a policy of this computer turns the Recycle Bin off".to_owned());
    }
    let settings = settings?;
    let drive = letter.to_ascii_uppercase();
    if settings.nuke.is_some_and(|nuke| nuke != 0) {
        return Some(format!("the Recycle Bin of drive {drive}: is set to remove files at once"));
    }
    let capacity = settings.capacity_mb?;
    let limit = u64::from(capacity).saturating_mul(MB);
    (len > limit.saturating_sub(LIMIT_SLACK)).then(|| format!("it is larger than the {capacity} MB the Recycle Bin of drive {drive}: may hold"))
}

/// The name of the volume subkey (`{GUID}`) among `names` whose volume is drive `letter`: the first whose `\\?\Volume{GUID}\` `root_of` makes whole to `\\?\X:\`. Only
/// [`MOST_VOLUMES`] names are looked at, and a name that is not a GUID in braces is passed over.
#[cfg(any(windows, test))]
fn volume_of_drive(letter: char, names: impl IntoIterator<Item = String>, root_of: impl Fn(&str) -> Option<String>) -> Option<String> {
    let drive = format!(r"\\?\{}:\", letter.to_ascii_uppercase());
    names
        .into_iter()
        .take(MOST_VOLUMES)
        .filter(|name| is_volume_name(name))
        .find(|name| root_of(&format!(r"\\?\Volume{name}\")).is_some_and(|root| root.eq_ignore_ascii_case(&drive)))
}

/// Whether `name` is a GUID in braces, `{01234567-89ab-cdef-0123-456789abcdef}`, and nothing else.
#[cfg(any(windows, test))]
fn is_volume_name(name: &str) -> bool {
    let Some(inner) = name.strip_prefix('{').and_then(|rest| rest.strip_suffix('}')) else { return false };
    let groups: Vec<&str> = inner.split('-').collect();
    groups.len() == 5
        && groups.iter().zip([8, 4, 4, 4, 12]).all(|(group, len)| group.len() == len && group.bytes().all(|byte| byte.is_ascii_hexdigit()))
}

/// Whether Windows' Recycle Bin may be asked to take a file: `None` when it may, else why not. It decides, and moves and deletes nothing. The words of a verdict follow
/// "It cannot be moved because " (no full stop at the end).
///
/// `chosen` is the file's path as it was chosen. `whole` makes it whole, with its folder as `std::fs::canonicalize` gives it (`\\?\C:\...`): it is not called for a path
/// that names a share or a device, so nothing on a network is looked at. `root_holds_bin` says whether a drive's root (`C:\`) holds a `$Recycle.Bin` folder, and
/// `plain_folder` whether a folder on the way (`\\?\C:\a`) is one that can be read and leads to no other volume. Whatever cannot be shown to have a bin has none.
/// `limits`, asked last with the drive's letter (upper case), says why the current user's settings for that drive's bin will not take the file, if they do.
#[cfg(any(windows, test))]
pub(super) fn no_recycle_bin(
    chosen: &str,
    whole: impl FnOnce() -> Option<String>,
    root_holds_bin: impl FnOnce(&str) -> bool,
    plain_folder: impl Fn(&str) -> bool,
    limits: impl FnOnce(char) -> Option<String>,
) -> Option<Verdict> {
    let no_bin = |why: &str| Some(Verdict::NoBin(why.to_owned()));
    if let Some(why) = share_or_device(chosen) {
        return no_bin(why);
    }
    let Some(whole) = whole() else { return Some(Verdict::Refused("its folder could not be reached".to_owned())) };
    if let Some(why) = share_or_device(&whole) {
        return no_bin(why);
    }
    let Some((letter, rest)) = whole.strip_prefix(r"\\?\").and_then(drive_of) else { return no_bin(ON_NO_DRIVE) };
    if rest.is_empty() {
        return Some(Verdict::Refused("it is the top of a drive".to_owned()));
    }
    // The shell is given `C:\` and what follows it: a letter, a colon and a backslash are three units.
    if rest.encode_utf16().count().saturating_add(3) > LONGEST_PATH {
        return no_bin(&format!("its path is longer than {LONGEST_PATH} characters"));
    }
    if !root_holds_bin(&format!(r"{letter}:\")) {
        return no_bin(&format!("no Recycle Bin was found on drive {}:", letter.to_ascii_uppercase()));
    }
    // The root was asked about the drive: a folder on the way that leads elsewhere is another volume's, about which nothing is known.
    let start = whole.len().saturating_sub(rest.len());
    for (at, _) in rest.match_indices('\\') {
        if !whole.get(..start.saturating_add(at)).is_some_and(&plain_folder) {
            return no_bin("a folder in its path leads to another volume");
        }
    }
    // Last, what the current user's settings say of this drive's bin.
    if let Some(why) = limits(letter.to_ascii_uppercase()) {
        return no_bin(&why);
    }
    None
}

/// Why `path` is nothing to act on at all, whichever the bin: it is not whole, it is gone, or what is at it is no file.
fn unfit(path: &Path) -> Option<String> {
    // The crate makes a relative path whole from the folder the program runs in: a path that is not whole is never the file the person chose.
    if !path.is_absolute() {
        return Some("its path is not a full path".to_owned());
    }
    not_movable(path)
}

/// An error of the crate as words that follow "plan.vsdx was not deleted: ".
fn words(e: &trash::Error, bin: &str) -> String {
    match e {
        trash::Error::Os { description, .. } | trash::Error::Unknown { description } => {
            format!("the {bin} could not take it ({})", shown(description.trim().trim_end_matches('.'), SHOWN_ERROR))
        }
        trash::Error::CouldNotAccess { .. } => "it could not be reached".to_owned(),
        trash::Error::CanonicalizePath { .. } => "its folder could not be reached".to_owned(),
        trash::Error::TargetedRoot => "it is the top of a drive".to_owned(),
        trash::Error::ConvertOsString { .. } => "its name could not be read".to_owned(),
        #[cfg(all(unix, not(target_os = "macos"), not(target_os = "ios"), not(target_os = "android")))]
        trash::Error::FileSystem { source, .. } => format!("the {bin} could not take it ({})", shown(&source.to_string(), SHOWN_ERROR)),
        _ => format!("the {bin} could not take it"),
    }
}

#[cfg(test)]
#[path = "../../../../unit-tests/apps/diacraft/src/system_bin/desktop_bin/tests.rs"]
mod tests;
