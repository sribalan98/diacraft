//! The declarations tests give the shortcut menus of built-in masters of a synthetic catalogue, on the calling thread.

use std::cell::RefCell;
use std::marker::PhantomData;

use crate::draw::actions::{Dialog, RowBehaviour};

thread_local! {
    static DECLARED: RefCell<Vec<Entry>> = const { RefCell::new(Vec::new()) };
}

/// Holds the declaration for as long as it lives. Not `Send`: it is the thread's.
pub struct Declared {
    _thread: PhantomData<*const ()>,
}

type Entry = (&'static str, &'static [RowBehaviour], Option<Dialog>);

impl Drop for Declared {
    fn drop(&mut self) {
        DECLARED.with(|d| d.borrow_mut().pop());
    }
}

/// Declares the rows and the drop dialog of the built-in master of the id `master` on this thread; the last declared is the first looked at.
#[must_use]
pub fn declare(master: &'static str, rows: &'static [RowBehaviour], on_drop: Option<Dialog>) -> Declared {
    DECLARED.with(|d| d.borrow_mut().push((master, rows, on_drop)));
    Declared { _thread: PhantomData }
}

/// The rows and drop dialog declared for the built-in master `master` on this thread, if any.
pub(crate) fn of(master: &str) -> Option<(&'static [RowBehaviour], Option<Dialog>)> {
    DECLARED.with(|d| d.borrow().iter().rev().find(|(m, ..)| *m == master).map(|(_, rows, dialog)| (*rows, *dialog)))
}
