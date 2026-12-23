//! The synthetic catalogue's test hook as shipped: no synthetic catalogue is installed on a thread.

use crate::stencil::catalogue::Catalogue;

/// The catalogue a test installed on the calling thread, if any: none in the program.
pub(crate) fn installed() -> Option<&'static Catalogue> {
    None
}
