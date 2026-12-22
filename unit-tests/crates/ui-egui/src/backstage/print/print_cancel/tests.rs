use std::sync::Arc;

use super::*;

#[test]
fn a_cancel_runs_the_hook_once_whenever_it_comes() {
    let ran = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    let early = PrintCancel::new();
    let r = Arc::clone(&ran);
    early.on_cancel(move || {
        r.fetch_add(1, Ordering::SeqCst);
    });
    assert_eq!(ran.load(Ordering::SeqCst), 0);
    early.cancel();
    early.cancel();
    assert_eq!(ran.load(Ordering::SeqCst), 1, "once");
    assert!(early.is_cancelled());
    // A hook set after the cancel runs at once.
    let r = Arc::clone(&ran);
    early.on_cancel(move || {
        r.fetch_add(1, Ordering::SeqCst);
    });
    assert_eq!(ran.load(Ordering::SeqCst), 2);
}
