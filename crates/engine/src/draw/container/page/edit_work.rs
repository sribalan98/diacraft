//! For as long as it lives, the reads of containers that this thread's edit makes share one budget (`Session::edit_if` takes it around the command's closure).

use super::EDIT;
use super::MAX_WORK;
use std::cell::Cell as Counter;
use std::rc::Rc;

/// For as long as it lives, the reads of containers that this thread's edit makes share one budget (`Session::edit_if` takes it around the command's closure). One taken while
/// another lives leaves the other's in place.
pub(crate) struct EditWork {
    entered: bool,
}

impl EditWork {
    pub(crate) fn enter() -> EditWork {
        EditWork::enter_with(MAX_WORK)
    }

    /// [`EditWork::enter`] with `steps` for the edit.
    pub(crate) fn enter_with(steps: usize) -> EditWork {
        let entered = EDIT.with(|edit| {
            let mut edit = edit.borrow_mut();
            if edit.is_some() {
                return false;
            }
            *edit = Some(Rc::new(Counter::new(steps)));
            true
        });
        EditWork { entered }
    }
}

impl Drop for EditWork {
    fn drop(&mut self) {
        if self.entered {
            EDIT.with(|edit| *edit.borrow_mut() = None);
        }
    }
}
