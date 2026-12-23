use super::super::slot_name;
use super::*;

/// The byte of an `active` marker names a pair only when it is `0` or `1`; the name of a slot's folder is `recovery-` and digits and hyphens.
#[test]
fn a_marker_byte_and_a_folder_name_are_read_strictly() {
    assert!(Checkpoint::of_byte(b'0') == Some(Checkpoint::First));
    assert!(Checkpoint::of_byte(b'1') == Some(Checkpoint::Second));
    assert!(Checkpoint::of_byte(b'2').is_none() && Checkpoint::of_byte(0).is_none());
    assert!(slot_name("recovery-1765497600000-42-0"));
    for name in ["recovery-", "recovery-..", "recovery-1/2", "recovery-1.2", "Recovery-1", "recovery-1\\2", "other-1"] {
        assert!(!slot_name(name), "{name}");
    }
    assert!(!slot_name(&format!("recovery-{}", "1".repeat(81))));
}
