use std::cell::Cell;

thread_local! {
    static MASK: Cell<u64> = const { Cell::new(u64::MAX) };
}

/// Restores the mask when it goes out of scope, a panic included.
struct Restore(u64);

impl Drop for Restore {
    fn drop(&mut self) {
        MASK.with(|m| m.set(self.0));
    }
}

/// Runs `f` with the hash of this thread cut to the bits of `mask`: with `0`, every two children hash alike, so every pair of children is
/// "matched" by it and must be told apart by the full comparison alone. Only the features of the hash change, never what the check says.
pub fn with_hash_mask<R>(mask: u64, f: impl FnOnce() -> R) -> R {
    let _restore = Restore(MASK.with(|m| m.replace(mask)));
    f()
}

pub(crate) fn mask() -> u64 {
    MASK.with(Cell::get)
}
