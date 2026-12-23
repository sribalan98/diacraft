use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use diacraft_ui_egui::system_bin::{SystemBin, Taken};

use super::desktop_bin::{Verdict, no_recycle_bin};

use super::*;

pub(super) const BYTES: &[u8] = b"the person's drawing";

/// Three paths, as measured on Windows (2026-12-03): the local path goes to the Recycle Bin, and the other two are deleted for good.
pub(super) const PROBE_SHARE: &str = r"\\localhost\C$\Users\carlo\trash-probe-files\b.txt";
pub(super) const PROBE_EXTENDED: &str = r"\\?\UNC\localhost\C$\Users\carlo\trash-probe-files\c.txt";
pub(super) const PROBE_LOCAL_WHOLE: &str = r"\\?\C:\Users\carlo\trash-probe-files\a.txt";

/// What the test's bin lists.
#[derive(Clone, Default)]
pub(super) struct Shelf(pub(super) Arc<Mutex<Vec<Listed>>>);

impl Shelf {
    pub(super) fn listing(&self) -> Listing {
        let items = self.0.clone();
        Box::new(move || Ok(items.lock().unwrap().clone()))
    }

    /// Lists `file` as deleted at `deleted`, under `id`.
    pub(super) fn put(&self, id: &str, file: &Path, deleted: i64) {
        let folder = std::fs::canonicalize(file.parent().unwrap()).unwrap();
        self.0.lock().unwrap().push(Listed { id: id.into(), name: file.file_name().unwrap().to_owned(), folder, deleted });
    }
}

pub(super) fn scratch(what: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("diacraft-desktop-bin-{what}-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    dir
}

pub(super) fn failing(error: fn() -> trash::Error, calls: Arc<AtomicUsize>) -> DesktopBin {
    DesktopBin::with_mover(
        "Trash",
        Box::new(move |_| {
            calls.fetch_add(1, Ordering::SeqCst);
            Err(error())
        }),
    )
}

/// Every error of the crate is a refusal in words, and the file stays where it is with its bytes: the adapter has no way to delete it.
#[test]
fn every_error_of_the_bin_is_a_refusal_and_the_file_stays() {
    let dir = scratch("errors");
    let file = dir.join("plan.vsdx");
    std::fs::write(&file, BYTES).unwrap();
    let errors: [fn() -> trash::Error; 6] = [
        || trash::Error::Os { code: -2147024809, description: "the drive has no Recycle Bin".to_owned() },
        || trash::Error::Unknown { description: "Some operations were aborted".to_owned() },
        || trash::Error::CouldNotAccess { target: "x".to_owned() },
        || trash::Error::CanonicalizePath { original: PathBuf::from("/x") },
        || trash::Error::TargetedRoot,
        || trash::Error::ConvertOsString { original: std::ffi::OsString::from("x") },
    ];
    let calls = Arc::new(AtomicUsize::new(0));
    for error in errors {
        let said = failing(error, calls.clone()).take(&file, &|_| {}).unwrap_err();
        assert!(!said.is_empty() && !said.ends_with('.') && !said.contains("Error during"), "{said}");
        assert_eq!(std::fs::read(&file).unwrap(), BYTES, "{said}");
    }
    assert_eq!(calls.load(Ordering::SeqCst), 6);
    let said =
        failing(|| trash::Error::Os { code: 1, description: "the drive has no Recycle Bin.".to_owned() }, calls).take(&file, &|_| {}).unwrap_err();
    assert_eq!(said, "the Trash could not take it (the drive has no Recycle Bin)");
    std::fs::remove_dir_all(&dir).ok();
}

/// A bin whose check answers `verdict` for every path, and whose mover counts its calls and moves nothing.
pub(super) fn checked(verdict: Option<Verdict>, calls: Arc<AtomicUsize>) -> DesktopBin {
    DesktopBin::with_mover(
        "Recycle Bin",
        Box::new(move |_| {
            calls.fetch_add(1, Ordering::SeqCst);
            Ok(())
        }),
    )
    .checked_by(Box::new(move |_| verdict.clone()))
}

/// Where the bin can take the file there is no permanent delete, whoever asks for one.
#[test]
fn a_file_the_bin_can_take_is_never_deleted_permanently() {
    let dir = scratch("takes");
    let file = dir.join("plan.vsdx");
    std::fs::write(&file, BYTES).unwrap();
    let calls = Arc::new(AtomicUsize::new(0));
    let bin = checked(None, calls.clone());
    assert_eq!(bin.cannot_take(&file), None);
    let said = bin.delete_permanently(&file).unwrap_err();
    assert!(said.contains("Recycle Bin") && said.contains("not deleted permanently"), "{said}");
    assert_eq!(std::fs::read(&file).unwrap(), BYTES);
    assert_eq!(calls.load(Ordering::SeqCst), 0);
    std::fs::remove_dir_all(&dir).ok();
}

pub(super) fn now() -> i64 {
    jiff::Timestamp::now().as_second()
}

/// A bin with the safety net over `copies`, whose mover does `moves` and then answers Ok.
pub(super) fn netted(copies: Option<PathBuf>, shelf: &Shelf, moves: impl Fn(&Path) + Send + Sync + 'static) -> DesktopBin {
    DesktopBin::with_mover(
        "Recycle Bin",
        Box::new(move |path| {
            moves(path);
            Ok(())
        }),
    )
    .with_safety_net(copies, shelf.listing())
}

/// The copies in `folder`: every file but the index and its lock.
pub(super) fn copies_in(folder: &Path) -> Vec<PathBuf> {
    let Ok(read) = std::fs::read_dir(folder) else { return Vec::new() };
    read.map(|e| e.unwrap().path()).filter(|p| p.file_name().is_some_and(|n| n != "index.txt" && n != "index.txt.lock")).collect()
}

pub(super) fn index_of(folder: &Path) -> String {
    std::fs::read_to_string(folder.join("index.txt")).unwrap_or_default()
}

/// A drawing in a folder of its own, and the folder the copies go to.
pub(super) fn drawing(what: &str) -> (PathBuf, PathBuf, PathBuf) {
    let dir = scratch(what);
    std::fs::remove_dir_all(&dir).ok();
    let work = dir.join("work");
    std::fs::create_dir_all(&work).unwrap();
    let file = work.join("plan.vsdx");
    std::fs::write(&file, BYTES).unwrap();
    (dir.clone(), file, dir.join("state").join("deleted-copies"))
}

/// The copy is there, with the file's bytes and a line of the index, before the file is moved; once the bin shows the file, the copy and its line
/// are removed, and nothing was written in the drawing's folder.
#[test]
fn the_copy_is_made_before_the_move_and_removed_when_the_bin_shows_the_file() {
    let (dir, file, copies) = drawing("net-shown");
    let shelf = Shelf::default();
    let told = Arc::new(Mutex::new(Vec::<PathBuf>::new()));
    let (shown, folder, seen) = (shelf.clone(), copies.clone(), told.clone());
    let bin = netted(Some(copies.clone()), &shelf, move |path| {
        let kept = copies_in(&folder);
        assert_eq!(kept.len(), 1, "one copy before the move");
        assert_eq!(std::fs::read(&kept[0]).unwrap(), BYTES);
        assert_eq!(seen.lock().unwrap().as_slice(), kept.as_slice(), "its place was told before the move");
        assert!(index_of(&folder).contains(&*path.to_string_lossy()), "the index holds the full path");
        assert_eq!(std::fs::read_dir(path.parent().unwrap()).unwrap().count(), 1, "nothing was added beside the drawing");
        shown.put("new", path, now());
        std::fs::remove_file(path).unwrap();
    });
    let said = bin.take(&file, &|copy| told.lock().unwrap().push(copy.to_owned()));
    assert_eq!(said, Ok(Taken::InBin));
    assert_eq!(told.lock().unwrap().len(), 1);
    assert_eq!(copies_in(&copies), Vec::<PathBuf>::new());
    assert_eq!(index_of(&copies), "");
    std::fs::remove_dir_all(&dir).ok();
}

/// A file that left its folder and that the bin does not show keeps its copy.
#[test]
fn a_file_the_bin_does_not_show_keeps_its_copy() {
    let (dir, file, copies) = drawing("net-gone");
    let bin = netted(Some(copies.clone()), &Shelf::default(), |path| std::fs::remove_file(path).unwrap());
    let Ok(Taken::NotShown { copy }) = bin.take(&file, &|_| {}) else { panic!("not kept") };
    assert!(!file.exists());
    assert_eq!(copy.parent(), Some(copies.as_path()));
    assert_eq!(std::fs::read(&copy).unwrap(), BYTES);
    let index = index_of(&copies);
    assert!(index.contains(&*file.to_string_lossy()) && index.contains(&*copy.file_name().unwrap().to_string_lossy()), "{index}");
    std::fs::remove_dir_all(&dir).ok();
}

/// When no copy can be made, nothing is moved.
#[test]
fn with_no_copy_nothing_is_moved() {
    let (dir, file, _) = drawing("net-none");
    let blocked = dir.join("a-file");
    std::fs::write(&blocked, b"x").unwrap();
    for copies in [Some(blocked.join("deleted-copies")), None] {
        let calls = Arc::new(AtomicUsize::new(0));
        let counted = calls.clone();
        let bin = netted(copies, &Shelf::default(), move |_| {
            counted.fetch_add(1, Ordering::SeqCst);
        });
        let said = bin.take(&file, &|_| panic!("no copy was made")).unwrap_err();
        assert!(said.starts_with("no safety copy could be made: ") && !said.ends_with('.'), "{said}");
        assert_eq!(calls.load(Ordering::SeqCst), 0);
        assert_eq!(std::fs::read(&file).unwrap(), BYTES);
    }
    std::fs::remove_dir_all(&dir).ok();
}

/// A copy is deleted when asked, with its line; nothing outside the folder of copies can be, nor the index. The copies still there are counted.
#[test]
fn a_copy_is_deleted_only_from_the_folder_of_copies() {
    let (dir, file, copies) = drawing("net-delete");
    let second = file.with_file_name("second.vsdx");
    std::fs::write(&second, BYTES).unwrap();
    let bin = netted(Some(copies.clone()), &Shelf::default(), |path| std::fs::remove_file(path).unwrap());
    assert_eq!(bin.kept_copies(), None);
    let mut kept = Vec::new();
    for drawing in [&file, &second] {
        let Ok(Taken::NotShown { copy }) = bin.take(drawing, &|_| {}) else { panic!("not kept") };
        kept.push(copy);
    }
    assert_eq!(bin.kept_copies(), Some((2, copies.clone())));
    let outside = dir.join("work").join("other.vsdx");
    std::fs::write(&outside, BYTES).unwrap();
    let lock = copies.join("index.txt.lock");
    assert!(lock.is_file(), "the index was locked");
    for refused in [outside.clone(), copies.join("index.txt"), lock, copies.join("..").join("deleted-copies"), copies.clone()] {
        assert!(bin.delete_copy(&refused).is_err(), "{}", refused.display());
    }
    assert_eq!(std::fs::read(&outside).unwrap(), BYTES);
    bin.delete_copy(&kept[0]).unwrap();
    assert!(!kept[0].exists() && kept[1].exists());
    let index = index_of(&copies);
    assert!(!index.contains("plan.vsdx") && index.contains("second.vsdx"), "{index}");
    assert_eq!(bin.kept_copies(), Some((1, copies.clone())));
    std::fs::remove_dir_all(&dir).ok();
}

/// A link is moved with no copy: what it leads to stays.
#[cfg(unix)]
#[test]
fn a_link_is_moved_with_no_copy() {
    let (dir, file, copies) = drawing("net-link");
    let link = file.with_file_name("link.vsdx");
    std::os::unix::fs::symlink(&file, &link).unwrap();
    let bin = netted(Some(copies.clone()), &Shelf::default(), |path| std::fs::remove_file(path).unwrap());
    assert_eq!(bin.take(&link, &|_| panic!("a copy of a link")), Ok(Taken::InBin));
    assert_eq!(std::fs::read(&file).unwrap(), BYTES);
    assert!(!copies.exists());
    std::fs::remove_dir_all(&dir).ok();
}

/// What Windows' check says of a file chosen as `chosen`, whose whole form is `whole`, on a machine whose drive roots `bins` hold a `$Recycle.Bin` and whose
/// folders `mounts` lead to another volume.
pub(super) fn judged(chosen: &str, whole: &str, bins: &[&str], mounts: &[&str]) -> Option<Verdict> {
    no_recycle_bin(chosen, || Some(whole.to_owned()), |root| bins.contains(&root), |folder| !mounts.contains(&folder), |_| None)
}

/// The words of a verdict that offers a permanent delete. They follow "It cannot be moved because " in the second question and are cut with the rest of a status
/// line.
pub(super) fn offered(verdict: Option<Verdict>) -> String {
    match verdict {
        Some(Verdict::NoBin(why)) => {
            assert!(!why.is_empty() && why.chars().count() <= 100 && !why.ends_with('.') && !why.chars().any(char::is_control), "{why}");
            why
        }
        other => panic!("no offer: {other:?}"),
    }
}

#[test]
fn a_network_path_has_no_recycle_bin() {
    let every_bin = [r"C:\", r"Z:\"];
    for (chosen, whole) in [
        (PROBE_SHARE, r"\\?\UNC\localhost\C$\Users\carlo\trash-probe-files\b.txt"),
        (PROBE_EXTENDED, PROBE_EXTENDED),
        (r"//localhost/C$/Users/carlo/b.txt", r"\\?\UNC\localhost\C$\Users\carlo\b.txt"),
        (r"\\?\unc\server\share\plan.vsdx", r"\\?\UNC\server\share\plan.vsdx"),
        // A mapped network drive: its whole form is the share's.
        (r"Z:\plan.vsdx", r"\\?\UNC\server\share\plan.vsdx"),
        // A local path whose whole form is a share's.
        (r"C:\link\plan.vsdx", r"\\?\UNC\server\share\plan.vsdx"),
        // A share that is made whole to a drive is still a share: the text it was chosen by names one.
        (PROBE_SHARE, PROBE_LOCAL_WHOLE),
    ] {
        assert_eq!(offered(judged(chosen, whole, &every_bin, &[])), "it is on a network path", "{chosen} to {whole}");
    }
}

#[test]
fn a_device_or_volume_path_has_no_recycle_bin() {
    let volume = r"\\?\Volume{01234567-89ab-cdef-0123-456789abcdef}\plan.vsdx";
    for (chosen, whole) in [
        (r"\\.\C:\plan.vsdx", r"\\?\C:\plan.vsdx"),
        (r"\\?\GLOBALROOT\Device\HarddiskVolume1\plan.vsdx", r"\\?\C:\plan.vsdx"),
        (volume, volume),
        // A folder that leads to a volume with no drive letter.
        (r"C:\mnt\plan.vsdx", volume),
        (r"C:\plan.vsdx", r"\\.\PhysicalDrive0\plan.vsdx"),
    ] {
        assert_eq!(offered(judged(chosen, whole, &[r"C:\"], &[])), "its path does not lead to a drive letter", "{chosen} to {whole}");
    }
}

/// The bin asked about is that of the drive the file is really on: a substituted drive letter is judged by where it leads.
#[test]
fn the_whole_paths_drive_is_the_one_that_is_asked() {
    assert_eq!(judged(r"S:\plan.vsdx", r"\\?\C:\work\plan.vsdx", &[r"C:\"], &[]), None);
    assert_eq!(offered(judged(r"C:\link\plan.vsdx", r"\\?\E:\plan.vsdx", &[r"C:\"], &[])), "no Recycle Bin was found on drive E:");
}

/// A volume mounted in a folder is not the drive whose root was asked about.
#[test]
fn a_volume_mounted_in_a_folder_has_no_recycle_bin_that_is_shown() {
    let verdict = judged(r"C:\mounts\stick\plan.vsdx", r"\\?\C:\mounts\stick\plan.vsdx", &[r"C:\"], &[r"\\?\C:\mounts\stick"]);
    assert_eq!(offered(verdict), "a folder in its path leads to another volume");
}

/// The Recycle Bin is not known to take a path of 260 characters or more (as the shell is given it, without `\\?\`).
#[test]
fn a_path_of_260_characters_is_too_long_for_the_recycle_bin() {
    let at = |length: usize| {
        let name = "a".repeat(length - r"C:\".len());
        judged(&format!(r"C:\{name}"), &format!(r"\\?\C:\{name}"), &[r"C:\"], &[])
    };
    assert_eq!(at(30), None);
    assert_eq!(at(259), None);
    assert_eq!(offered(at(260)), "its path is longer than 259 characters");
    // The length is counted as Windows counts it: a character outside the first plane is two.
    let name = "\u{1F600}".repeat(130);
    assert_eq!(offered(judged(&format!(r"C:\{name}"), &format!(r"\\?\C:\{name}"), &[r"C:\"], &[])), "its path is longer than 259 characters");
}
