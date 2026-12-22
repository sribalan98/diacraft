use super::*;

use super::super::tests::scratch;

/// A save under roots writes the file that was judged, and a name that leads out is refused after the file is made too: `write_target` judges again.
#[cfg(unix)]
#[test]
fn a_save_under_roots_is_judged_before_and_after_the_file_is_made() {
    use crate::file_access::{Access, AutomationRoots, Refusal, confine_automation};
    let base = scratch("roots-save");
    let _ = std::fs::remove_dir_all(&base);
    std::fs::create_dir_all(base.join("out")).unwrap();
    std::fs::create_dir_all(base.join("outside")).unwrap();
    let roots = AutomationRoots::new(&[], &[&base.join("out")]).unwrap().unwrap();
    let (inside, outside) = (base.join("out/a.bin"), base.join("outside/b.bin"));
    confine_automation(Some(&roots), || save_file(&inside, b"one", None)).unwrap();
    assert_eq!(std::fs::read(&inside).unwrap(), b"one");
    assert_eq!(confine_automation(Some(&roots), || save_file(&outside, b"two", None)), Err(SaveError::Refused(Refusal::Outside(Access::Write))));
    assert!(!outside.exists(), "nothing was made outside");
    // The target was judged inside, and a link was put in its folder's place before the write: the write judges it again.
    let target = confine_automation(Some(&roots), || save_target(&base.join("out/sub/c.bin"), None)).unwrap();
    std::fs::create_dir_all(base.join("out/sub")).unwrap();
    std::fs::remove_dir(base.join("out/sub")).unwrap();
    std::os::unix::fs::symlink(base.join("outside"), base.join("out/sub")).unwrap();
    assert_eq!(confine_automation(Some(&roots), || write_target(&target, b"three")), Err(SaveError::Refused(Refusal::Outside(Access::Write))));
    assert!(!base.join("outside/c.bin").exists(), "nothing was made where the link leads");
    let _ = std::fs::remove_dir_all(&base);
}

/// The name was free when the save was judged, and a link stands at it by the time the file (made in memory meanwhile) is written: under roots the write goes to the folder's
/// real place and the name, and **a link at the name is refused**, so the file the link leads to (inside the roots too) is not replaced in the name's stead.
#[cfg(unix)]
#[test]
fn a_link_put_at_the_name_after_the_save_was_judged_is_not_written_through_under_roots() {
    use crate::file_access::{Access, AutomationRoots, Refusal, confine_automation};
    let base = scratch("roots-save-link");
    let _ = std::fs::remove_dir_all(&base);
    std::fs::create_dir_all(base.join("out")).unwrap();
    std::fs::write(base.join("out/other.bin"), b"keep").unwrap();
    let roots = AutomationRoots::new(&[], &[&base.join("out")]).unwrap().unwrap();
    let target = confine_automation(Some(&roots), || save_target(&base.join("out/new.bin"), None)).unwrap();
    assert_eq!(target, base.join("out/new.bin"), "judged as a new file");
    std::os::unix::fs::symlink(base.join("out/other.bin"), &target).unwrap();
    assert_eq!(
        confine_automation(Some(&roots), || write_target(&target, b"new")),
        Err(SaveError::Refused(Refusal::Swapped(Access::Write))),
        "a link that stands at the name when the file is written"
    );
    assert_eq!(std::fs::read(base.join("out/other.bin")).unwrap(), b"keep", "the file the link leads to was not replaced");
    assert!(std::fs::symlink_metadata(&target).unwrap().file_type().is_symlink(), "and the link is as it was");
    // A name with a regular file at it, or with nothing, is written as ever.
    let plain = base.join("out/plain.bin");
    confine_automation(Some(&roots), || write_target(&plain, b"one")).unwrap();
    confine_automation(Some(&roots), || write_target(&plain, b"two")).unwrap();
    assert_eq!(std::fs::read(&plain).unwrap(), b"two");
    let _ = std::fs::remove_dir_all(&base);
}

/// The exception stays: a drawing opened through a link is saved through it, under roots too. The target is the file the link leads to, the link stays a link, and any other
/// link inside the roots is still refused when the save is judged.
#[cfg(unix)]
#[test]
fn a_drawing_opened_through_a_link_is_still_saved_through_it_under_roots() {
    use crate::file_access::{AutomationRoots, confine_automation};
    let base = scratch("roots-save-own");
    let _ = std::fs::remove_dir_all(&base);
    std::fs::create_dir_all(base.join("out")).unwrap();
    std::fs::write(base.join("out/real.bin"), b"one").unwrap();
    std::fs::write(base.join("out/other.bin"), b"keep").unwrap();
    std::os::unix::fs::symlink(base.join("out/real.bin"), base.join("out/link.bin")).unwrap();
    std::os::unix::fs::symlink(base.join("out/other.bin"), base.join("out/stray.bin")).unwrap();
    let roots = AutomationRoots::new(&[], &[&base.join("out")]).unwrap().unwrap();
    let own = std::fs::canonicalize(base.join("out/real.bin")).unwrap();
    confine_automation(Some(&roots), || save_file(&base.join("out/link.bin"), b"two", Some(&own))).unwrap();
    assert_eq!(std::fs::read(base.join("out/real.bin")).unwrap(), b"two", "the drawing's own file was written");
    assert!(std::fs::symlink_metadata(base.join("out/link.bin")).unwrap().file_type().is_symlink(), "and the link is still a link");
    assert_eq!(confine_automation(Some(&roots), || save_file(&base.join("out/stray.bin"), b"no", Some(&own))), Err(SaveError::Link));
    assert_eq!(std::fs::read(base.join("out/other.bin")).unwrap(), b"keep");
    let _ = std::fs::remove_dir_all(&base);
}
