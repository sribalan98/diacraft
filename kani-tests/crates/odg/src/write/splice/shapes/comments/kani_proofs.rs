//! Kani harness of the places of a page's annotations after a save (`counts_after`).

/// `write::comments::counts_after` (`places_after`'s arithmetic, the places of a page's annotations after a save) for **every** count of annotations, taken out and
/// written: the first place of those written is the count kept, all of them less those taken out (none when more are taken out than there are), and the count after the save is
/// it and those written, held at `u32::MAX`; so the places run in order from the kept to the count, each below it.
#[kani::proof]
fn the_annotations_after_a_save_are_those_kept_and_then_those_written() {
    use super::counts_after;
    let (total, removed, wrote): (u32, usize, usize) = (kani::any(), kani::any(), kani::any());
    let (kept, after) = counts_after(total, removed, wrote);
    assert!(kept <= total && kept <= after);
    if removed <= total as usize {
        assert!(kept as usize == total as usize - removed);
    } else {
        assert!(kept == 0);
    }
    if kept as u128 + wrote as u128 <= u128::from(u32::MAX) {
        assert!(after as u128 == kept as u128 + wrote as u128);
    } else {
        assert!(after == u32::MAX);
    }
    kani::cover!((kept > 0) & (after > kept), "kept and written");
    kani::cover!(after == u32::MAX, "held at the largest");
}
