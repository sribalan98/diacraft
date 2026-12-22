//! The route keeps this prior version alive until its guard is dropped.

use super::Room;
use diacraft_sheetxml::model::Released;
use std::sync::Arc;

/// The route keeps this prior version alive until its guard is dropped. Register its allocations once even when nested routes share them.
pub(crate) struct Snapshot(pub(super) Arc<Room>);

impl Drop for Snapshot {
    fn drop(&mut self) {
        let mut live = self.0.lock();
        if let Some(doc) = live.snapshots.pop() {
            live.model = live.model.saturating_sub(Released::new().release(&doc).bytes);
            // The routing function may still own a reference to this version as the guard is dropped.
            live.exact = false;
        }
    }
}
