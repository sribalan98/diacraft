//! The tests of the recovery store: what a slot publishes, hides while its window lives, keeps after a crash and discards.

use super::*;
use crate::files::recovery::tests::Scratch;

/// A lock that is held is waited for within the limit and no longer, and is taken once it is let go, even with no time to wait.
#[test]
fn the_store_s_lock_is_waited_for_within_a_limit() {
    let temp = Scratch::new("store");
    let root = temp.path();
    let held = root_lock_within(root, Duration::ZERO).unwrap();
    for bound in [Duration::ZERO, Duration::from_millis(20)] {
        assert_eq!(root_lock_within(root, bound).unwrap_err().kind(), io::ErrorKind::TimedOut, "{bound:?}");
    }
    drop(held);
    assert!(root_lock_within(root, Duration::ZERO).is_ok());
}
