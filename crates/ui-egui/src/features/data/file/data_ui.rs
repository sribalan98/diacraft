//! What the window keeps of the two dialogs that read a file, and of the reads.

use super::{DataPickers, Recent};
use crate::features::data::reads::DataReads;

/// What the window keeps of the two dialogs that read a file, and of the reads.
#[derive(Default)]
pub(crate) struct DataUi {
    pub(crate) selector: Option<Box<crate::features::data::selector::Selector>>,
    pub(crate) quick: Option<Box<crate::features::data::quick_import::Quick>>,
    pub(super) pickers: Option<DataPickers>,
    pub(crate) recent: Recent,
    pub(crate) reads: DataReads,
}

impl DataUi {
    /// Whether one of the dialogs is open.
    pub(crate) fn is_open(&self) -> bool {
        self.selector.is_some() || self.quick.is_some()
    }

    /// Closes the dialogs, which were about a drawing that has been replaced. The choosers and the files used before stay.
    pub(crate) fn forget_dialogs(&mut self) {
        self.selector = None;
        self.quick = None;
    }
}
