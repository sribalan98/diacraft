//! The synthetic catalogue's test hook for tests: the catalogue a test installed on the calling thread.

use std::cell::Cell;

use crate::stencil::catalogue::Catalogue;

thread_local! {
    static INSTALLED: Cell<Option<&'static Catalogue>> = const { Cell::new(None) };
}

/// The catalogue a test installed on the calling thread, if any.
pub(crate) fn installed() -> Option<&'static Catalogue> {
    INSTALLED.with(Cell::get)
}

/// Makes the calling thread read `catalogue` in place of the shipped one, and gives back the one it read before.
pub(crate) fn replace(catalogue: &'static Catalogue) -> Option<&'static Catalogue> {
    INSTALLED.with(|c| c.replace(Some(catalogue)))
}

/// Puts back the catalogue the calling thread read before [`replace`].
pub(crate) fn restore(previous: Option<&'static Catalogue>) {
    INSTALLED.with(|c| c.set(previous));
}
