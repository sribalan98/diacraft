use std::io::Write;

use super::super::{FILES, INFO, OTHER_DRAWING, OTHER_INFO, is_gone, lease, lease_within, list, list_within};
use super::*;
use crate::files::recovery::tests::Scratch;

/// Removes every file of the slot's copy, as a damaged store would have lost them, and keeps its lock.
fn clear(slot: &Slot) -> io::Result<()> {
    for name in FILES {
        remove_file(&slot.path.join(name))?;
    }
    Ok(())
}

#[test]
fn committed_copy_is_hidden_while_live_and_can_be_reopened_after_a_crash() {
    let temp = Scratch::new("store");
    let root = temp.path();
    let mut slot = Slot::create(root).unwrap();
    let snapshot =
        Snapshot { title: "Test drawing".to_owned(), original: Some("plan.diacraft".to_owned()), saved: "2026-12-12T00:00:00Z".parse().unwrap() };
    slot.write(&snapshot, |path| fs::File::create(path)?.write_all(b"round-trip payload")).unwrap();
    assert!(list(root).unwrap().is_empty(), "a live window's copy is not offered");
    drop(slot);
    let records = list(root).unwrap();
    let record = records.first().unwrap();
    assert_eq!(record.info.as_ref().unwrap().title, "Test drawing");
    assert_eq!(fs::read(&record.drawing).unwrap(), b"round-trip payload");
    discard(root, record).unwrap();
    assert!(list(root).unwrap().is_empty());
}

#[test]
fn clearing_a_live_copy_and_damaged_state_are_independent() {
    let temp = Scratch::new("store");
    let root = temp.path();
    let mut slot = Slot::create(root).unwrap();
    let snapshot = Snapshot { title: "Changed".to_owned(), original: None, saved: "2026-12-12T00:00:00Z".parse().unwrap() };
    slot.write(&snapshot, |path| fs::File::create(path)?.write_all(b"copy")).unwrap();
    clear(&slot).unwrap();
    let damaged = Slot::create(root).unwrap();
    let path = damaged.path.clone();
    drop(damaged);
    fs::write(path.join(INFO), b"malformed").unwrap();
    fs::write(path.join(DRAWING), b"copy").unwrap();
    fs::write(path.join(ACTIVE), b"0").unwrap();
    drop(slot);
    let records = list(root).unwrap();
    assert_eq!(records.len(), 1);
    assert!(records[0].info.is_none());
    discard(root, &records[0]).unwrap();
}

#[test]
fn a_save_while_the_package_is_writing_cannot_publish_stale_data() {
    let temp = Scratch::new("store");
    let pane = temp.path();
    let mut slot = Slot::create(pane).unwrap();
    let path = slot.path().to_path_buf();
    let snapshot = Snapshot { title: "Work".to_owned(), original: None, saved: "2026-12-12T00:00:00Z".to_owned() };
    slot.write(&snapshot, |target| fs::File::create(target)?.write_all(b"old")).unwrap();
    slot.write(&snapshot, |target| {
        fs::File::create(target)?.write_all(b"new")?;
        Slot::retire(&path)
    })
    .unwrap();
    drop(slot);
    assert!(list(pane).unwrap().is_empty());
}

#[test]
fn a_crash_before_the_active_marker_keeps_the_last_complete_pair() {
    let temp = Scratch::new("store");
    let root = temp.path();
    let mut slot = Slot::create(root).unwrap();
    let snapshot = Snapshot { title: "Complete".to_owned(), original: None, saved: "2026-12-12T00:00:00Z".to_owned() };
    slot.write(&snapshot, |target| fs::File::create(target)?.write_all(b"complete")).unwrap();
    let path = slot.path().to_path_buf();
    fs::write(path.join(OTHER_DRAWING), b"incomplete").unwrap();
    fs::write(path.join(OTHER_INFO), b"bad metadata").unwrap();
    drop(slot);
    let result = list(root).unwrap();
    let recovery = result.first().unwrap();
    assert_eq!(recovery.info.as_ref().unwrap().title, "Complete");
    assert_eq!(fs::read(&recovery.drawing).unwrap(), b"complete");
    assert!(!path.join(OTHER_DRAWING).exists());
    assert!(!path.join(OTHER_INFO).exists());
}

#[test]
fn a_replayed_marker_with_a_missing_payload_salvages_the_other_complete_pair() {
    let temp = Scratch::new("store");
    let root = temp.path();
    let mut slot = Slot::create(root).unwrap();
    let older = Snapshot { title: "Older".to_owned(), original: None, saved: "2026-12-12T00:00:00Z".to_owned() };
    let newer = Snapshot { title: "Newer".to_owned(), original: None, saved: "2026-12-12T00:10:00Z".to_owned() };
    slot.write(&older, |target| fs::File::create(target)?.write_all(b"old")).unwrap();
    slot.write(&newer, |target| fs::File::create(target)?.write_all(b"new")).unwrap();
    fs::write(slot.path().join(ACTIVE), b"0").unwrap();
    drop(slot);
    let result = list(root).unwrap();
    let recovery = result.first().unwrap();
    assert_eq!(recovery.info.as_ref().unwrap().title, "Newer");
    let lease = lease(root, recovery).unwrap();
    assert_eq!(fs::read(&recovery.drawing).unwrap(), b"new");
    assert!(list(root).unwrap().is_empty());
    drop(lease);
}

/// A slot whose folder was removed from outside (by hand, or by another window's clean-up) holds nothing to offer: retiring it is no error, so a save
/// or a close does not keep trying, and saying it could not, on every frame.
#[test]
fn retiring_a_slot_whose_folder_is_gone_is_no_error() {
    let temp = Scratch::new("store");
    let root = temp.path();
    let mut slot = Slot::create(root).unwrap();
    let snapshot = Snapshot { title: "Gone".to_owned(), original: None, saved: "2026-12-12T00:00:00Z".to_owned() };
    slot.write(&snapshot, |path| fs::File::create(path)?.write_all(b"copy")).unwrap();
    let path = slot.path().to_path_buf();
    drop(slot);
    fs::remove_dir_all(&path).unwrap();
    Slot::retire(&path).unwrap();
    assert!(Slot::retire(&root.join("not-a-slot")).is_err(), "a folder that is not a slot's is still refused");
    assert!(list(root).unwrap().is_empty());
}

/// A copy written as `title` at second `second` of a minute, by a slot that then ends as a crashed window's does.
fn stale_copy(root: &Path, title: &str, second: u32, bytes: u64) {
    let mut slot = Slot::create(root).unwrap();
    let snapshot = Snapshot { title: title.to_owned(), original: None, saved: format!("2026-12-12T00:00:{second:02}Z") };
    // A sparse file: its size is what is counted, and no byte of it is written.
    slot.write(&snapshot, |path| fs::File::create(path)?.set_len(bytes)).unwrap();
}

fn titles(root: &Path) -> Vec<String> {
    list(root).unwrap().iter().map(|record| record.info.as_ref().unwrap().title.clone()).collect()
}

/// The store holds at most 32 copies: a new one takes the place of the oldest that no window runs.
#[test]
fn a_full_store_lets_its_oldest_copy_go() {
    let temp = Scratch::new("store");
    let root = temp.path();
    for n in 0..MAX_SLOTS {
        stale_copy(root, &n.to_string(), u32::try_from(n).unwrap(), 4);
    }
    assert_eq!(list(root).unwrap().len(), MAX_SLOTS);
    stale_copy(root, "new", 59, 4);
    let kept = titles(root);
    assert_eq!(kept.len(), MAX_SLOTS);
    assert!(kept.contains(&"new".to_owned()) && !kept.contains(&"0".to_owned()), "{kept:?}");
}

/// The copies together hold at most 160 MB: one that would pass it takes the place of the oldest copies, and a drawing past 64 MB is never published.
#[test]
fn the_store_keeps_to_its_sizes() {
    let temp = Scratch::new("store");
    let root = temp.path();
    stale_copy(root, "first", 1, MAX_DRAWING_BYTES);
    stale_copy(root, "second", 2, MAX_DRAWING_BYTES);
    stale_copy(root, "third", 3, MAX_DRAWING_BYTES);
    assert_eq!(titles(root), ["third", "second"], "three of 64 MiB pass 160 MiB: the oldest went");
    let mut slot = Slot::create(root).unwrap();
    let snapshot = Snapshot { title: "large".to_owned(), original: None, saved: "2026-12-12T00:01:00Z".to_owned() };
    assert!(slot.write(&snapshot, |path| fs::File::create(path)?.set_len(MAX_DRAWING_BYTES + 1)).is_err());
    let long = Snapshot { title: "x".repeat(MAX_INFO_BYTES), original: None, saved: "2026-12-12T00:01:00Z".to_owned() };
    assert!(slot.write(&long, |path| fs::File::create(path)?.write_all(b"copy")).is_err(), "details past 16 KB");
    drop(slot);
    assert_eq!(titles(root), ["third", "second"], "neither was published, and no staging file is left: {:?}", fs::read_dir(root).unwrap().count());
}

/// A running window's copy is never deleted to make room: with 32 live copies a new one is refused, and they all stay.
#[test]
fn a_running_window_s_copy_is_never_let_go_for_room() {
    let temp = Scratch::new("store");
    let root = temp.path();
    let mut live = Vec::new();
    for n in 0..MAX_SLOTS {
        let mut slot = Slot::create(root).unwrap();
        let snapshot = Snapshot { title: n.to_string(), original: None, saved: "2026-12-12T00:00:00Z".to_owned() };
        slot.write(&snapshot, |path| fs::File::create(path)?.write_all(b"copy")).unwrap();
        live.push(slot);
    }
    let mut slot = Slot::create(root).unwrap();
    let snapshot = Snapshot { title: "new".to_owned(), original: None, saved: "2026-12-12T00:00:01Z".to_owned() };
    assert!(slot.write(&snapshot, |path| fs::File::create(path)?.write_all(b"copy")).is_err());
    drop(slot);
    drop(live);
    assert_eq!(list(root).unwrap().len(), MAX_SLOTS, "every running window's copy is there after they end");
}

/// Taking a copy away within a limit does it when the lock is free, and when it is not leaves the copy whole and marked retired, for the next start.
#[test]
fn a_copy_is_taken_away_within_a_limit_or_left_whole() {
    let temp = Scratch::new("store");
    let root = temp.path();
    let snapshot = Snapshot { title: "Closed".to_owned(), original: None, saved: "2026-12-12T00:00:00Z".to_owned() };
    let mut slot = Slot::create(root).unwrap();
    slot.write(&snapshot, |path| fs::File::create(path)?.write_all(b"copy")).unwrap();
    let path = slot.path().to_path_buf();
    Slot::retire(&path).unwrap();
    let held = root_lock_within(root, Duration::ZERO).unwrap();
    assert_eq!(slot.purge_within(Duration::from_millis(20)).unwrap_err().kind(), io::ErrorKind::TimedOut);
    assert!(path.join(DRAWING).is_file() && path.join(RETIRED).is_file(), "the copy is whole and marked retired");
    drop(held);
    assert!(list(root).unwrap().is_empty(), "the next start offers nothing");
    assert!(!path.exists(), "and has taken it away");

    let mut slot = Slot::create(root).unwrap();
    slot.write(&snapshot, |path| fs::File::create(path)?.write_all(b"copy")).unwrap();
    let path = slot.path().to_path_buf();
    slot.purge_within(Duration::from_millis(20)).unwrap();
    assert!(!path.exists(), "with the lock free the copy is gone when the call returns");

    stale_copy(root, "left", 5, 4);
    let record = list(root).unwrap().remove(0);
    let held = root_lock_within(root, Duration::ZERO).unwrap();
    assert_eq!(discard_within(root, &record, Duration::from_millis(20)).unwrap_err().kind(), io::ErrorKind::TimedOut);
    assert!(record.drawing.is_file());
    drop(held);
    discard_within(root, &record, Duration::from_millis(20)).unwrap();
    assert!(!record.drawing.exists());
}

/// A new copy that cannot fit beside the copies of running windows takes no stale copy away for room it would not get.
#[test]
fn a_stale_copy_stays_when_the_new_one_would_not_fit_anyway() {
    let temp = Scratch::new("store");
    let root = temp.path();
    stale_copy(root, "stale", 1, 4);
    let mut live = Vec::new();
    for n in 0..2 {
        let mut slot = Slot::create(root).unwrap();
        let snapshot = Snapshot { title: format!("live {n}"), original: None, saved: "2026-12-12T00:00:30Z".to_owned() };
        slot.write(&snapshot, |path| fs::File::create(path)?.set_len(MAX_DRAWING_BYTES)).unwrap();
        live.push(slot);
    }
    let mut third = Slot::create(root).unwrap();
    let snapshot = Snapshot { title: "third".to_owned(), original: None, saved: "2026-12-12T00:00:40Z".to_owned() };
    assert!(third.write(&snapshot, |path| fs::File::create(path)?.set_len(MAX_DRAWING_BYTES)).is_err(), "no room beside two running windows' copies");
    drop(third);
    drop(live);
    let kept = titles(root);
    assert!(kept.contains(&"stale".to_owned()), "the stale copy was not taken away for nothing: {kept:?}");
}

/// A retirement is reported only once the slot's folder is synced, whether the marker is new or a retry finds it: a folder that can be written and entered but
/// not opened for reading cannot be synced.
#[cfg(unix)]
#[test]
fn a_retirement_is_reported_only_when_its_folder_was_synced() {
    use std::os::unix::fs::PermissionsExt as _;
    let temp = Scratch::new("store");
    let root = temp.path();
    let slot = Slot::create(root).unwrap();
    let path = slot.path().to_path_buf();
    fs::set_permissions(&path, fs::Permissions::from_mode(0o300)).unwrap();
    // A person who may open any folder (the superuser) cannot be kept out of this one: the test has nothing to show.
    let opens_anyway = fs::File::open(&path).is_ok();
    let first = Slot::retire(&path);
    let retry = Slot::retire(&path);
    fs::set_permissions(&path, fs::Permissions::from_mode(0o700)).unwrap();
    if !opens_anyway {
        assert!(first.is_err(), "the new marker's folder could not be synced: {first:?}");
        assert!(retry.is_err(), "nor could it when the retry found the marker: {retry:?}");
    }
    Slot::retire(&path).unwrap();
    drop(slot);
}

/// A marker that cannot be read (a disk error, too many open files; here a file that nobody may read) says nothing about the copy: the slot is left as it is, and a scan that
/// can read the marker offers the copy. Catches a good copy taken away because its `active` marker could not be opened.
#[cfg(unix)]
#[test]
fn a_marker_that_cannot_be_read_does_not_take_its_copy_away() {
    use std::os::unix::fs::PermissionsExt as _;
    let temp = Scratch::new("store");
    let root = temp.path();
    let mut slot = Slot::create(root).unwrap();
    let snapshot = Snapshot { title: "Kept".to_owned(), original: None, saved: "2026-12-12T00:00:00Z".to_owned() };
    slot.write(&snapshot, |path| fs::File::create(path)?.write_all(b"copy")).unwrap();
    let path = slot.path().to_path_buf();
    drop(slot);
    let marker = path.join(ACTIVE);
    fs::set_permissions(&marker, fs::Permissions::from_mode(0o000)).unwrap();
    // A person who may read any file (the superuser) cannot be kept out of this one: the test has nothing to show.
    let reads_anyway = fs::File::open(&marker).is_ok();
    let offered = list(root);
    fs::set_permissions(&marker, fs::Permissions::from_mode(0o600)).unwrap();
    if reads_anyway {
        return;
    }
    assert!(offered.unwrap().is_empty(), "nothing is offered that could not be checked");
    assert!(path.join(DRAWING).is_file(), "and the copy is still there");
    let later = list(root).unwrap();
    assert_eq!(later.len(), 1, "a scan that reads the marker offers it");
    assert_eq!(later[0].info.as_ref().map(|info| info.title.as_str()), Some("Kept"));
}

/// A drawing that cannot be looked at a moment after its slot was found to hold one says nothing about the copy: the slot is left as it is, and a later scan offers the copy.
#[test]
fn a_drawing_that_cannot_be_looked_at_on_a_second_look_keeps_its_copy() {
    let temp = Scratch::new("store");
    let root = temp.path();
    let mut slot = Slot::create(root).unwrap();
    let snapshot = Snapshot { title: "Kept".to_owned(), original: None, saved: "2026-12-12T00:00:00Z".to_owned() };
    slot.write(&snapshot, |path| fs::File::create(path)?.write_all(b"copy")).unwrap();
    let path = slot.path().to_path_buf();
    drop(slot);
    let scan = records(root, None, false, |_| Err(io::Error::other("the drawing could not be looked at")));
    assert!(scan.unwrap().is_empty(), "nothing is offered that could not be checked");
    assert!(path.join(DRAWING).is_file(), "and the copy is still there");
    assert_eq!(fs::read(path.join(DRAWING)).unwrap(), b"copy");
    let later = list(root).unwrap();
    assert_eq!(later.len(), 1, "a later scan offers the copy");
    assert_eq!(later[0].info.as_ref().map(|info| info.title.as_str()), Some("Kept"));
}

/// A marker that is missing, empty or not a pair's name is no copy: the slot has nothing to offer, as it always had. Catches a stricter reading that would keep such a slot for ever.
#[test]
fn a_marker_that_names_no_pair_is_no_copy() {
    let temp = Scratch::new("store");
    let root = temp.path();
    for marker in [None, Some(&b""[..]), Some(&b"7"[..]), Some(&b"01"[..])] {
        let slot = Slot::create(root).unwrap();
        let path = slot.path().to_path_buf();
        fs::write(path.join(DRAWING), b"copy").unwrap();
        if let Some(marker) = marker {
            fs::write(path.join(ACTIVE), marker).unwrap();
        }
        drop(slot);
        assert!(list(root).unwrap().is_empty(), "{marker:?}");
        assert!(!path.exists(), "the slot with no pair is taken away: {marker:?}");
    }
}

/// A scan, a read, a write and a removal wait for the store's lock within a limit: a window of another process that is stopped while it holds the lock leaves each an error to
/// show, and not a wait for ever. Catches a call that does not come back while another window holds the lock.
#[test]
fn a_scan_a_read_a_write_and_a_removal_do_not_wait_for_ever_for_the_store_s_lock() {
    let temp = Scratch::new("store");
    let root = temp.path();
    stale_copy(root, "left", 5, 4);
    let record = list(root).unwrap().remove(0);
    let mut slot = Slot::create(root).unwrap();
    slot.wait = Duration::ZERO;
    let snapshot = Snapshot { title: "New".to_owned(), original: None, saved: "2026-12-12T00:00:06Z".to_owned() };
    let held = root_lock_within(root, Duration::ZERO).unwrap();
    assert_eq!(list_within(root, Duration::ZERO).unwrap_err().kind(), io::ErrorKind::TimedOut, "a scan");
    assert_eq!(lease_within(root, &record, Duration::ZERO).unwrap_err().kind(), io::ErrorKind::TimedOut, "a read");
    assert_eq!(slot.write(&snapshot, |path| fs::File::create(path)?.write_all(b"copy")).unwrap_err().kind(), io::ErrorKind::TimedOut, "a write");
    assert_eq!(discard_within(root, &record, Duration::ZERO).unwrap_err().kind(), io::ErrorKind::TimedOut, "a removal");
    assert!(record.drawing.is_file(), "the copy that waited is as it was");
    drop(held);
    assert_eq!(list_within(root, Duration::ZERO).unwrap().len(), 1, "the lock let go, a scan lists the copy");
    slot.write(&snapshot, |path| fs::File::create(path)?.write_all(b"copy")).unwrap();
}

/// A copy that is gone (another window took it away while its row was shown) is discarded with no error, and a lease for it says so; a record that names no slot of the store is
/// still refused. Catches a row that answers "an invalid recovery slot" for ever.
#[test]
fn a_copy_that_is_gone_is_discarded_with_no_error_and_leased_with_words() {
    let temp = Scratch::new("store");
    let root = temp.path();
    stale_copy(root, "gone", 5, 4);
    let record = list(root).unwrap().remove(0);
    assert!(!is_gone(&record), "the copy is there");
    fs::remove_dir_all(record.drawing.parent().unwrap()).unwrap();
    assert!(is_gone(&record));
    discard(root, &record).unwrap();
    let error = lease(root, &record).unwrap_err();
    assert_eq!(error.kind(), io::ErrorKind::NotFound);
    assert_eq!(error.to_string(), "the recovery copy no longer exists");
    let strange = Record { info: None, drawing: root.join("elsewhere").join(DRAWING), bytes: 0, live: false };
    assert!(discard(root, &strange).is_err(), "a record that names no slot of the store is refused");
}
