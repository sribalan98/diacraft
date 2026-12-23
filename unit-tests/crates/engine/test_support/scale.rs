//! The scale table's test hook for tests: the table a test installed on the calling thread.

use std::cell::Cell;

use crate::stencil::scale::Tables;

thread_local! {
    static INSTALLED: Cell<Option<&'static Tables>> = const { Cell::new(None) };
}

/// For as long as it lives, the calling thread's builds read the table it was made with in place of the shipped one. Not `Send`: it is the thread's.
#[cfg(test)]
pub(crate) struct Installed {
    previous: Option<&'static Tables>,
    _thread: std::marker::PhantomData<*const ()>,
}

#[cfg(test)]
impl Drop for Installed {
    fn drop(&mut self) {
        INSTALLED.with(|c| c.set(self.previous));
    }
}

/// The table a test installed on the calling thread, if any.
pub(crate) fn installed() -> Option<&'static Tables> {
    INSTALLED.with(Cell::get)
}

/// Makes the calling thread's builds read `rows` in place of the shipped table: a test's correction of the table. Leaks the index it makes: a test makes a few.
#[cfg(test)]
#[must_use]
pub(crate) fn install(rows: &'static [crate::stencil::scale::StencilScale]) -> Installed {
    let tables: &'static Tables = Box::leak(Box::new(Tables::new(rows)));
    Installed { previous: INSTALLED.with(|c| c.replace(Some(tables))), _thread: std::marker::PhantomData }
}
