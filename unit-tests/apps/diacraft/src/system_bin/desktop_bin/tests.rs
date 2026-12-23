use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use super::super::tests::{
    BYTES, PROBE_EXTENDED, PROBE_LOCAL_WHOLE, PROBE_SHARE, Shelf, checked, copies_in, drawing, index_of, judged, netted, now, offered, scratch,
};

use super::*;

const PROBE_LOCAL: &str = r"C:\Users\carlo\trash-probe-files\a.txt";

/// The tester's over-limit drawing (Trash 3, 2026-12-04): 21,135,488 bytes, on a C: whose Recycle Bin was set to 16 MB.
const OVERSIZE: u64 = 21_135_488;

/// A bin that panics leaves the file, and says so.
#[test]
fn a_bin_that_panics_is_a_refusal() {
    let dir = scratch("panics");
    let file = dir.join("plan.vsdx");
    std::fs::write(&file, BYTES).unwrap();
    let bin = DesktopBin::with_mover("Recycle Bin", Box::new(|_| panic!("a bug in the bin")));
    let said = bin.take(&file, &|_| {}).unwrap_err();
    assert!(said.contains("Recycle Bin") && said.contains("left where it is"), "{said}");
    assert_eq!(std::fs::read(&file).unwrap(), BYTES);
    std::fs::remove_dir_all(&dir).ok();
}

/// The bin is not asked for a path that is not whole, a file that is gone, or a folder.
#[test]
fn what_is_no_file_never_reaches_the_bin() {
    let dir = scratch("checks");
    let folder = dir.join("folder.vsdx");
    std::fs::create_dir_all(&folder).unwrap();
    let calls = Arc::new(AtomicUsize::new(0));
    let counted = calls.clone();
    let bin = DesktopBin::with_mover(
        "Trash",
        Box::new(move |_| {
            counted.fetch_add(1, Ordering::SeqCst);
            Ok(())
        }),
    );
    assert_eq!(bin.take(Path::new("relative/plan.vsdx"), &|_| {}).unwrap_err(), "its path is not a full path");
    assert!(bin.take(&dir.join("gone.vsdx"), &|_| {}).unwrap_err().starts_with("it is no longer in "));
    assert!(bin.take(&folder, &|_| {}).unwrap_err().contains("folder"));
    assert!(folder.is_dir());
    assert_eq!(calls.load(Ordering::SeqCst), 0);
    std::fs::remove_dir_all(&dir).ok();
}

/// The bin of this machine has the platform's name. (It is never asked to move anything here: no test reaches the person's bin.)
#[test]
fn the_system_bin_has_the_platforms_name() {
    assert_eq!(DesktopBin::system(None).name(), platform_bin_name());
}

/// A drive with no bin: the mover is never asked, the window is told why (so that it asks about a permanent delete), and only that delete takes the file.
#[test]
fn a_file_the_bin_cannot_take_is_offered_and_never_given_to_the_mover() {
    let dir = scratch("offered");
    let file = dir.join("plan.vsdx");
    std::fs::write(&file, BYTES).unwrap();
    let calls = Arc::new(AtomicUsize::new(0));
    let bin = checked(Some(Verdict::NoBin("no Recycle Bin was found on drive E:".to_owned())), calls.clone());
    assert_eq!(bin.cannot_take(&file).as_deref(), Some("no Recycle Bin was found on drive E:"));
    assert_eq!(bin.take(&file, &|_| {}).unwrap_err(), "it cannot be moved to the Recycle Bin: no Recycle Bin was found on drive E:");
    assert_eq!(std::fs::read(&file).unwrap(), BYTES, "looking and a move delete nothing");
    bin.delete_permanently(&file).unwrap();
    assert!(!file.exists());
    assert_eq!(calls.load(Ordering::SeqCst), 0);
    std::fs::remove_dir_all(&dir).ok();
}

/// A path the check cannot resolve is a plain refusal.
#[test]
fn what_cannot_be_reached_is_refused_and_never_offered() {
    let dir = scratch("unreached");
    let file = dir.join("plan.vsdx");
    std::fs::write(&file, BYTES).unwrap();
    let calls = Arc::new(AtomicUsize::new(0));
    let bin = checked(Some(Verdict::Refused("its folder could not be reached".to_owned())), calls.clone());
    assert_eq!(bin.cannot_take(&file), None);
    assert_eq!(bin.take(&file, &|_| {}).unwrap_err(), "its folder could not be reached");
    assert_eq!(bin.delete_permanently(&file).unwrap_err(), "its folder could not be reached");
    assert_eq!(std::fs::read(&file).unwrap(), BYTES);
    assert_eq!(calls.load(Ordering::SeqCst), 0);
    std::fs::remove_dir_all(&dir).ok();
}

/// A permanent delete takes one file or one link, never a folder, and a path that is not whole is nobody's.
#[test]
fn a_permanent_delete_takes_a_file_or_a_link_and_nothing_else() {
    let dir = scratch("narrow");
    let folder = dir.join("folder.vsdx");
    std::fs::create_dir_all(&folder).unwrap();
    std::fs::write(folder.join("inside.vsdx"), BYTES).unwrap();
    let bin = checked(Some(Verdict::NoBin("it is on a network path".to_owned())), Arc::new(AtomicUsize::new(0)));
    assert_eq!(bin.delete_permanently(Path::new("relative/plan.vsdx")).unwrap_err(), "its path is not a full path");
    assert!(bin.delete_permanently(&dir.join("gone.vsdx")).unwrap_err().starts_with("it is no longer in "));
    assert!(bin.delete_permanently(&folder).unwrap_err().contains("folder"));
    assert_eq!(bin.cannot_take(&folder), None, "a folder is not offered");
    assert_eq!(std::fs::read(folder.join("inside.vsdx")).unwrap(), BYTES);
    #[cfg(unix)]
    {
        let link = dir.join("link.vsdx");
        std::os::unix::fs::symlink(folder.join("inside.vsdx"), &link).unwrap();
        bin.delete_permanently(&link).unwrap();
        assert!(std::fs::symlink_metadata(&link).is_err(), "the link is gone");
        assert_eq!(std::fs::read(folder.join("inside.vsdx")).unwrap(), BYTES, "what it led to stays");
    }
    std::fs::remove_dir_all(&dir).ok();
}

/// "Found" is an item that was not listed before the move, deleted at or after it, with the file's name and folder (case ignored); a list that cannot be read
/// finds nothing.
#[test]
fn only_a_new_item_of_that_name_and_folder_is_the_file() {
    type Put = fn(&Shelf, &Path);
    let others: [(&str, Put, Put); 5] = [
        // An older drawing of the same name and folder, listed before the move and after.
        ("older", |shelf, file| shelf.put("old", file, now()), |_, _| {}),
        ("name", |_, _| {}, |shelf, file| shelf.put("new", &file.with_file_name("other.vsdx"), now())),
        ("folder", |_, _| {}, |shelf, file| shelf.put("new", &file.parent().unwrap().with_file_name("plan.vsdx"), now())),
        ("time", |_, _| {}, |shelf, file| shelf.put("new", file, now() - 600)),
        ("nothing", |_, _| {}, |_, _| {}),
    ];
    for (what, before, during) in others {
        let (dir, file, copies) = drawing(&format!("net-other-{what}"));
        let shelf = Shelf::default();
        before(&shelf, &file);
        let shown = shelf.clone();
        let bin = netted(Some(copies.clone()), &shelf, move |path| {
            during(&shown, path);
            std::fs::remove_file(path).unwrap();
        });
        assert!(matches!(bin.take(&file, &|_| {}), Ok(Taken::NotShown { .. })), "{what}");
        assert_eq!(copies_in(&copies).len(), 1, "{what}");
        std::fs::remove_dir_all(&dir).ok();
    }
    // The name and the folder are compared with the case ignored, as Windows names files.
    let (dir, file, copies) = drawing("net-case");
    let shelf = Shelf::default();
    let shown = shelf.clone();
    let bin = netted(Some(copies.clone()), &shelf, move |path| {
        shown.put("new", path, now());
        shown.0.lock().unwrap().last_mut().unwrap().name = "PLAN.VSDX".into();
        std::fs::remove_file(path).unwrap();
    });
    assert_eq!(bin.take(&file, &|_| {}), Ok(Taken::InBin));
    std::fs::remove_dir_all(&dir).ok();
    // A list that cannot be read.
    let (dir, file, copies) = drawing("net-unread");
    let bin = DesktopBin::with_mover(
        "Recycle Bin",
        Box::new(|path| {
            std::fs::remove_file(path).unwrap();
            Ok(())
        }),
    )
    .with_safety_net(Some(copies.clone()), Box::new(|| Err("the list could not be read".to_owned())));
    assert!(matches!(bin.take(&file, &|_| {}), Ok(Taken::NotShown { .. })));
    std::fs::remove_dir_all(&dir).ok();
}

/// A move that fails with the file still in its folder is a refusal, and its new copy goes: nothing was deleted. A move that fails and still took the file keeps the
/// copy.
#[test]
fn a_move_that_fails_keeps_a_copy_only_if_the_file_is_gone() {
    let (dir, file, copies) = drawing("net-fails");
    let failing = |takes: bool| {
        DesktopBin::with_mover(
            "Recycle Bin",
            Box::new(move |path| {
                if takes {
                    std::fs::remove_file(path).unwrap();
                }
                Err(trash::Error::Unknown { description: "Some operations were aborted".to_owned() })
            }),
        )
    };
    let bin = failing(false).with_safety_net(Some(copies.clone()), Shelf::default().listing());
    assert_eq!(bin.take(&file, &|_| {}).unwrap_err(), "the Recycle Bin could not take it (Some operations were aborted)");
    assert_eq!(std::fs::read(&file).unwrap(), BYTES);
    assert_eq!((copies_in(&copies).len(), index_of(&copies).as_str()), (0, ""));
    // The mover says all is well and the file is still there.
    let still = netted(Some(copies.clone()), &Shelf::default(), |_| {});
    let said = still.take(&file, &|_| {}).unwrap_err();
    assert!(said.contains("still in its folder"), "{said}");
    assert_eq!(copies_in(&copies).len(), 0);
    let bin = failing(true).with_safety_net(Some(copies.clone()), Shelf::default().listing());
    assert!(matches!(bin.take(&file, &|_| {}), Ok(Taken::NotShown { .. })));
    assert_eq!(copies_in(&copies).len(), 1);
    std::fs::remove_dir_all(&dir).ok();
}

/// A sync program may make a file again where the moved one was, before the window looks. The copy then goes only when that file holds the copy's bytes, or the bin
/// shows the file that was moved.
#[test]
fn a_file_made_again_where_the_moved_one_was_keeps_its_copy() {
    let first: Vec<u8> = (0..200_000_u32).map(|n| n.to_le_bytes()[0]).collect();
    let mut last_byte = first.clone();
    *last_byte.last_mut().unwrap() ^= 1;
    let again = [("shorter", b"new".to_vec()), ("same-length", vec![0; first.len()]), ("last-byte", last_byte)];
    for (what, made) in again {
        let (dir, file, copies) = drawing(&format!("net-again-{what}"));
        std::fs::write(&file, &first).unwrap();
        let bytes = made.clone();
        let bin = netted(Some(copies.clone()), &Shelf::default(), move |path| {
            std::fs::remove_file(path).unwrap();
            std::fs::write(path, &bytes).unwrap();
        });
        let said = bin.take(&file, &|_| {});
        let Ok(Taken::NotShown { copy }) = said else { panic!("{what}: the copy was not kept: {said:?}") };
        assert_eq!(std::fs::read(&copy).unwrap(), first, "{what}");
        assert_eq!(std::fs::read(&file).unwrap(), made, "{what}: the new file is not touched");
        std::fs::remove_dir_all(&dir).ok();
    }
    // A folder at the path is no file that holds the bytes.
    let (dir, file, copies) = drawing("net-again-folder");
    let bin = netted(Some(copies.clone()), &Shelf::default(), |path| {
        std::fs::remove_file(path).unwrap();
        std::fs::create_dir(path).unwrap();
    });
    assert!(matches!(bin.take(&file, &|_| {}), Ok(Taken::NotShown { .. })), "a folder");
    assert_eq!(copies_in(&copies).len(), 1, "a folder");
    std::fs::remove_dir_all(&dir).ok();
    // The bin shows the moved file: it is there, and the copy is not needed.
    let (dir, file, copies) = drawing("net-again-shown");
    let shelf = Shelf::default();
    let shown = shelf.clone();
    let bin = netted(Some(copies.clone()), &shelf, move |path| {
        shown.put("new", path, now());
        std::fs::remove_file(path).unwrap();
        std::fs::write(path, b"made again").unwrap();
    });
    assert_eq!(bin.take(&file, &|_| {}), Ok(Taken::InBin));
    assert_eq!((copies_in(&copies), index_of(&copies)), (Vec::<PathBuf>::new(), String::new()));
    std::fs::remove_dir_all(&dir).ok();
    // The very same bytes are at the path: nothing is lost whatever happened, so the copy goes.
    let (dir, file, copies) = drawing("net-again-same");
    let bin = netted(Some(copies.clone()), &Shelf::default(), |path| {
        std::fs::remove_file(path).unwrap();
        std::fs::write(path, BYTES).unwrap();
    });
    let said = bin.take(&file, &|_| {}).unwrap_err();
    assert!(said.contains("still in its folder"), "{said}");
    assert_eq!((copies_in(&copies), index_of(&copies)), (Vec::<PathBuf>::new(), String::new()));
    std::fs::remove_dir_all(&dir).ok();
    // A move that fails deleted nothing, whatever is at the path now.
    let (dir, file, copies) = drawing("net-again-failed");
    let bin = DesktopBin::with_mover(
        "Recycle Bin",
        Box::new(|path| {
            std::fs::write(path, b"saved while the move waited").unwrap();
            Err(trash::Error::Unknown { description: "Some operations were aborted".to_owned() })
        }),
    )
    .with_safety_net(Some(copies.clone()), Shelf::default().listing());
    assert!(bin.take(&file, &|_| {}).is_err());
    assert_eq!(copies_in(&copies), Vec::<PathBuf>::new());
    std::fs::remove_dir_all(&dir).ok();
}

/// macOS and Linux have no check of their own: their bins are asked.
#[cfg(not(windows))]
#[test]
fn only_windows_has_a_check_of_its_own() {
    let bin = DesktopBin::system(None);
    for path in [r"\\server\share\plan.vsdx", r"\\.\C:\plan.vsdx", "/media/stick/plan.vsdx"] {
        assert_eq!((bin.check)(Path::new(path)), None, "{path}");
    }
}

/// On Windows the machine's bin knows a share by its text, before the folder is looked at and before the crate is asked.
#[cfg(windows)]
#[test]
fn the_windows_bin_knows_a_share_without_asking_the_crate() {
    let bin = DesktopBin::system(None);
    let verdict = (bin.check)(Path::new(r"\\localhost\C$\diacraft-no-such-folder\plan.vsdx"));
    assert_eq!(verdict, Some(Verdict::NoBin("it is on a network path".to_owned())));
}

/// A share is known by its text: nothing on the network is looked at.
#[test]
fn a_share_is_known_without_a_look_at_the_network() {
    for chosen in [PROBE_SHARE, PROBE_EXTENDED] {
        let verdict = no_recycle_bin(
            chosen,
            || panic!("the share was visited"),
            |_| panic!("a drive was asked"),
            |_| panic!("a folder was asked"),
            |_| panic!("the settings were read"),
        );
        assert_eq!(offered(verdict), "it is on a network path", "{chosen}");
    }
}

#[test]
fn a_drive_with_no_recycle_bin_folder_has_no_recycle_bin() {
    let asked = std::cell::RefCell::new(Vec::new());
    let verdict = no_recycle_bin(
        r"E:\drawings\plan.vsdx",
        || Some(r"\\?\E:\drawings\plan.vsdx".to_owned()),
        |root| {
            asked.borrow_mut().push(root.to_owned());
            false
        },
        |_| true,
        |_| panic!("the settings were read"),
    );
    assert_eq!(offered(verdict), "no Recycle Bin was found on drive E:");
    assert_eq!(asked.into_inner(), [r"E:\"]);
}

#[test]
fn a_drive_with_a_recycle_bin_folder_takes_the_file() {
    let asked = std::cell::RefCell::new(Vec::new());
    let folders = std::cell::RefCell::new(Vec::new());
    let verdict = no_recycle_bin(
        PROBE_LOCAL,
        || Some(PROBE_LOCAL_WHOLE.to_owned()),
        |root| {
            asked.borrow_mut().push(root.to_owned());
            true
        },
        |folder| {
            folders.borrow_mut().push(folder.to_owned());
            true
        },
        |_| None,
    );
    assert_eq!(verdict, None);
    assert_eq!(asked.into_inner(), [r"C:\"]);
    // Every folder on the way is looked at, and not the file or the drive's root.
    assert_eq!(folders.into_inner(), [r"\\?\C:\Users", r"\\?\C:\Users\carlo", r"\\?\C:\Users\carlo\trash-probe-files"]);
}

/// A text that names no drive, share or device is never judged to have a bin, and neither is the top of a drive.
#[test]
fn what_does_not_say_which_drive_it_is_on_is_not_given_to_the_bin() {
    for (chosen, whole) in [
        ("plan.vsdx", "plan.vsdx"),
        (r"C:plan.vsdx", r"C:plan.vsdx"),
        (r"\plan.vsdx", r"\plan.vsdx"),
        ("", ""),
        // A whole form that is not the one `canonicalize` gives, and a drive that is no letter.
        (r"C:\plan.vsdx", r"C:\plan.vsdx"),
        (r"C:\plan.vsdx", r"\\?\1:\plan.vsdx"),
    ] {
        assert!(judged(chosen, whole, &[r"C:\", r"1:\"], &[]).is_some(), "{chosen:?} to {whole:?} was let through");
    }
    assert_eq!(judged(r"C:\", r"\\?\C:\", &[r"C:\"], &[]), Some(Verdict::Refused("it is the top of a drive".to_owned())));
}

#[test]
fn a_folder_that_cannot_be_made_whole_is_a_plain_refusal() {
    let verdict = no_recycle_bin(PROBE_LOCAL, || None, |_| true, |_| true, |_| None);
    assert_eq!(verdict, Some(Verdict::Refused("its folder could not be reached".to_owned())));
}

/// The shell skips an item it would destroy, and the crate answers with the item's reason (`COPYENGINE_E_RECYCLE_SIZE_TOO_BIG`, `0x80270037`, and
/// `COPYENGINE_E_RECYCLE_FORCE_NUKE`, `0x80270036`, in the crate's words). With the file still in its folder that is a refusal in words, and the new copy and its
/// line go. A crate that answers is handled as designed: the tester's copy, left with no words, came from a call that did not answer.
#[test]
fn a_move_the_shell_skips_is_a_refusal_and_its_copy_goes() {
    for (code, why) in
        [(0x8027_0037_u32, "the item is too large for the Recycle Bin"), (0x8027_0036, "the Recycle Bin is not available on this drive")]
    {
        let (dir, file, copies) = drawing(&format!("net-skipped-{code:x}"));
        let description = format!("windows error: {}: {why} ({code:#010x})", file.display());
        let given = description.clone();
        let bin = DesktopBin::with_mover(
            "Recycle Bin",
            Box::new(move |_| Err(trash::Error::Os { code: i32::from_ne_bytes(code.to_ne_bytes()), description: given.clone() })),
        )
        .with_safety_net(Some(copies.clone()), Shelf::default().listing());
        let told = Arc::new(AtomicUsize::new(0));
        let counted = told.clone();
        let said = bin
            .take(&file, &move |_| {
                counted.fetch_add(1, Ordering::SeqCst);
            })
            .unwrap_err();
        assert!(said.starts_with("the Recycle Bin could not take it (windows error: ") && said.contains(why), "{said}");
        assert_eq!(told.load(Ordering::SeqCst), 1, "the copy was made first");
        assert_eq!(std::fs::read(&file).unwrap(), BYTES);
        assert_eq!((copies_in(&copies), index_of(&copies)), (Vec::<PathBuf>::new(), String::new()), "the copy and its line went");
        std::fs::remove_dir_all(&dir).ok();
    }
}

/// The case of a file over the bin's limit. The crate asks the shell with `FOF_WANTNUKEWARNING`, which "partially overrides FOF_NOCONFIRMATION"
/// (Microsoft's words for `IFileOperation::SetOperationFlags`): for a file it would destroy, the shell asks a question of its own, and the call waits for its answer.
/// A move that does not answer leaves exactly what the tester found: the file in its folder and not in the bin, a byte-identical copy, and one copy counted when the
/// window starts again. Once the call answers, with the file still there, the copy goes.
#[test]
fn a_move_that_does_not_answer_leaves_the_file_and_its_copy_until_it_does() {
    let (dir, file, copies) = drawing("net-silent");
    let (release, held) = std::sync::mpsc::channel::<()>();
    let held = Mutex::new(held);
    let bin = DesktopBin::with_mover(
        "Recycle Bin",
        Box::new(move |_| {
            held.lock().unwrap().recv().ok();
            Err(trash::Error::Os { code: 0, description: "windows error: the operation was cancelled".to_owned() })
        }),
    )
    .with_safety_net(Some(copies.clone()), Shelf::default().listing());
    let bin = Arc::new(bin);
    let (told, copied) = std::sync::mpsc::channel::<PathBuf>();
    let moving = {
        let (bin, file) = (bin.clone(), file.clone());
        std::thread::spawn(move || bin.take(&file, &|copy| told.send(copy.to_owned()).unwrap()))
    };
    let copy = copied.recv_timeout(std::time::Duration::from_secs(20)).unwrap();
    std::thread::sleep(std::time::Duration::from_millis(200));
    assert!(!moving.is_finished(), "the move has not answered");
    assert_eq!(std::fs::read(&file).unwrap(), BYTES, "the original stays where it was");
    assert_eq!(std::fs::read(&copy).unwrap(), BYTES, "a byte-identical copy");
    let restarted = netted(Some(copies.clone()), &Shelf::default(), |_| {});
    assert_eq!(restarted.kept_copies(), Some((1, copies.clone())), "a start counts one copy");
    release.send(()).unwrap();
    let said = moving.join().unwrap().unwrap_err();
    assert!(said.contains("cancelled"), "{said}");
    assert_eq!(copies_in(&copies), Vec::<PathBuf>::new());
    std::fs::remove_dir_all(&dir).ok();
}

/// The current user's settings for the drive's Recycle Bin say up front when it will not take a file. A file larger than the bin may hold, a bin set to
/// remove files at once, and a policy that turns the bin off are told; a file within the limit is not (the bin makes room for it). Settings that could not be read say
/// nothing, and today's flow (the safety copy and the move) follows.
#[test]
fn the_bins_settings_say_when_it_will_not_take_a_file() {
    let limited = Some(BinSettings { nuke: Some(0), capacity_mb: Some(16) });
    let words = |verdict: Option<String>| offered(verdict.map(Verdict::NoBin));
    assert_eq!(words(over_the_settings('c', OVERSIZE, false, limited)), "it is larger than the 16 MB the Recycle Bin of drive C: may hold");
    assert_eq!(over_the_settings('C', 1_000_000, false, limited), None);
    // The limit, less what the bin's own record and the drive's clusters may take.
    assert_eq!(over_the_settings('C', 16 * MB - LIMIT_SLACK, false, limited), None);
    assert!(over_the_settings('C', 16 * MB - LIMIT_SLACK + 1, false, limited).is_some());
    for nuke in [1, 2, u32::MAX] {
        let set = Some(BinSettings { nuke: Some(nuke), capacity_mb: Some(26_363) });
        assert_eq!(words(over_the_settings('D', 10, false, set)), "the Recycle Bin of drive D: is set to remove files at once", "{nuke}");
    }
    assert_eq!(words(over_the_settings('C', 10, true, limited)), "a policy of this computer turns the Recycle Bin off");
    assert_eq!(words(over_the_settings('C', 10, true, None)), "a policy of this computer turns the Recycle Bin off");
    // Nothing read, or nothing set.
    assert_eq!(over_the_settings('C', u64::MAX, false, None), None);
    assert_eq!(over_the_settings('C', u64::MAX, false, Some(BinSettings::default())), None);
    assert_eq!(over_the_settings('C', 10, false, Some(BinSettings { nuke: Some(0), capacity_mb: None })), None);
    // The largest limit does not overflow.
    let widest = Some(BinSettings { nuke: None, capacity_mb: Some(u32::MAX) });
    assert_eq!(over_the_settings('C', 1 << 40, false, widest), None);
    assert!(over_the_settings('C', u64::MAX, false, widest).is_some());
}

/// The settings are asked last, about the drive the file is really on, and only once every other look has let the file through.
#[test]
fn the_bins_settings_are_asked_last_about_the_drive_the_file_is_on() {
    let asked = std::cell::RefCell::new(Vec::new());
    let over = "it is larger than the 16 MB the Recycle Bin of drive C: may hold";
    let verdict = no_recycle_bin(
        r"S:\plan.vsdx",
        || Some(r"\\?\c:\work\plan.vsdx".to_owned()),
        |_| true,
        |_| true,
        |letter| {
            asked.borrow_mut().push(letter);
            Some(over.to_owned())
        },
    );
    assert_eq!(offered(verdict), over);
    assert_eq!(asked.into_inner(), ['C']);
    assert_eq!(no_recycle_bin(PROBE_LOCAL, || Some(PROBE_LOCAL_WHOLE.to_owned()), |_| true, |_| true, |_| None), None);
    let unasked = |letter: char| -> Option<String> { panic!("the settings of {letter}: were read") };
    let mounted = no_recycle_bin(r"C:\m\plan.vsdx", || Some(r"\\?\C:\m\plan.vsdx".to_owned()), |_| true, |_| false, unasked);
    assert_eq!(offered(mounted), "a folder in its path leads to another volume");
    let long = format!(r"C:\{}", "a".repeat(300));
    assert!(no_recycle_bin(&long, || Some(format!(r"\\?\{long}")), |_| true, |_| true, unasked).is_some());
}

/// The volume of a drive is found among the settings' subkeys by what its root is made whole to; a name that is no volume's is never made into a path, and only so many
/// names are looked at.
#[test]
fn the_drives_volume_is_found_by_its_root() {
    let c = "{11111111-2222-3333-4444-555555555555}";
    let e = "{AAAAAAAA-bbbb-cccc-dddd-eeeeeeeeeeee}";
    let root_of = |volume: &str| {
        if volume == format!(r"\\?\Volume{c}\") {
            Some(r"\\?\C:\".to_owned())
        } else if volume == format!(r"\\?\Volume{e}\") {
            Some(r"\\?\e:\".to_owned())
        } else {
            None
        }
    };
    let names = || vec!["Junk".to_owned(), e.to_owned(), c.to_owned()];
    assert_eq!(volume_of_drive('c', names(), root_of).as_deref(), Some(c));
    assert_eq!(volume_of_drive('E', names(), root_of).as_deref(), Some(e));
    assert_eq!(volume_of_drive('D', names(), root_of), None);
    let asked = std::cell::RefCell::new(Vec::new());
    let odd = [
        r"..\..\x",
        "{x}",
        "{11111111-2222-3333-4444-55555555555}",
        "{11111111-2222-3333-4444-5555555555555}",
        "11111111-2222-3333-4444-555555555555",
    ];
    let found = volume_of_drive('C', odd.iter().map(|name| (*name).to_owned()).chain([format!(r"{c}\..")]), |volume| {
        asked.borrow_mut().push(volume.to_owned());
        Some(r"\\?\C:\".to_owned())
    });
    assert_eq!((found, asked.into_inner()), (None, Vec::<String>::new()));
    let looked = std::cell::Cell::new(0_usize);
    let many = (0..10_000_u32).map(|n| format!("{{{n:08x}-0000-0000-0000-000000000000}}"));
    let none = volume_of_drive('C', many, |_| {
        looked.set(looked.get() + 1);
        None
    });
    assert_eq!((none, looked.get()), (None, MOST_VOLUMES));
}
