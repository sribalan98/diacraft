//! The shortcut-menu declaration seam as shipped: no test declares a menu for a built-in master.

use crate::draw::actions::{Dialog, RowBehaviour};

/// The rows and drop dialog a test declared for the built-in master `master`, if any: none in the program.
pub(crate) fn of(_master: &str) -> Option<(&'static [RowBehaviour], Option<Dialog>)> {
    None
}
