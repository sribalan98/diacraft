//! The scale table's test hook as shipped: no table is installed on a thread.

use crate::stencil::scale::Tables;

/// The table a test installed on the calling thread, if any: none in the program.
pub(crate) fn installed() -> Option<&'static Tables> {
    None
}
