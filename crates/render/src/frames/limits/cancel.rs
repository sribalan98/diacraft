//! A request to stop a frame that is no longer wanted.

use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};

/// A request to stop a frame that is no longer wanted. A window numbers its requests and keeps the newest number in a shared counter; each
/// frame is handed that counter and its own number, and **once the counter is past its number the frame stops drawing shapes**, at the next
/// place it checks the budget (between shapes), and says so with [`SkipKind::Cancelled`](crate::SkipKind::Cancelled). The picture of a
/// frame that stopped is not rasterised: [`Rendered::rgba_premul`](crate::Rendered::rgba_premul) is empty, and the caller drops it.
///
/// A frame already past its last shape cannot be taken back (the layers of its blurs are rasterised at the end, which this skips, and a
/// shape in progress is finished), so a frame runs on by at most one shape.
#[derive(Clone, Debug)]
pub struct Cancel {
    newest: Arc<AtomicU64>,
    mine: u64,
}

impl Cancel {
    /// The stop for the frame numbered `mine`, given the shared counter that holds the newest number asked for.
    pub fn new(newest: Arc<AtomicU64>, mine: u64) -> Cancel {
        Cancel { newest, mine }
    }

    /// Whether a newer request has been numbered since this frame's.
    pub fn is_stale(&self) -> bool {
        self.newest.load(Ordering::Relaxed) > self.mine
    }
}
