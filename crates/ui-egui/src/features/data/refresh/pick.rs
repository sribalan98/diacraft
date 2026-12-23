//! The browser's chooser, open for one data set.

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::mpsc::Receiver;

use crate::host::file_host::FileHost;

pub(super) struct Pick {
    pub(super) set: u32,
    pub(super) rx: Receiver<Option<PathBuf>>,
    pub(super) host: Arc<dyn FileHost>,
}

impl Drop for Pick {
    fn drop(&mut self) {
        // A chooser that answered before the refresh was dropped (the drawing changed) has put a file in memory that nobody takes.
        if let Ok(Some(path)) = self.rx.try_recv() {
            self.host.release(&path);
        }
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/ui-egui/src/features/data/refresh/pick/tests.rs"]
mod tests;
