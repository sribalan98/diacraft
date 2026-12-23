//! For as long as it lives, the routings made on this thread are one edit's: they share [`MAX_ROUTED_PER_EDIT`] tries, and keep what they left for the command's answer.

use crate::draw::refit::Left;

use super::{EDIT, EditRouting, FIELD_SHAPES, MAX_ROUTED_PER_EDIT, MAX_WORK_PER_EDIT, OBSTACLE_STEPS};

/// For as long as it lives, the routings made on this thread are one edit's: they share [`MAX_ROUTED_PER_EDIT`] tries, and keep what they left for the
/// command's answer. `Session::edit_if` takes it around the command's closure, as it takes the index of the page's readers (`calc_index::InUse`); one taken while another
/// lives leaves the other's in place.
pub(crate) struct EditRoutes {
    entered: bool,
}

impl EditRoutes {
    pub(crate) fn enter() -> EditRoutes {
        EditRoutes::enter_with(MAX_ROUTED_PER_EDIT)
    }

    /// [`EditRoutes::enter`] with `tries` for the edit.
    pub(crate) fn enter_with(tries: usize) -> EditRoutes {
        let entered = EDIT.with(|edit| {
            let mut edit = edit.borrow_mut();
            if edit.is_some() {
                return false;
            }
            *edit = Some(EditRouting { tries, left: Vec::new(), unlisted: 0 });
            true
        });
        if entered {
            FIELD_SHAPES.with(|left| left.set(crate::draw::fields::MAX_AUTO_SHAPES));
            OBSTACLE_STEPS.with(|left| left.set(MAX_WORK_PER_EDIT));
        }
        EditRoutes { entered }
    }

    /// The connectors the edit's routings left, said, and how many more: taken, so that each is said once.
    pub(crate) fn take_left(&self) -> (Vec<Left>, usize) {
        if !self.entered {
            return (Vec::new(), 0);
        }
        EDIT.with(|edit| {
            edit.borrow_mut().as_mut().map(|edit| (std::mem::take(&mut edit.left), std::mem::take(&mut edit.unlisted))).unwrap_or_default()
        })
    }
}

impl Drop for EditRoutes {
    fn drop(&mut self) {
        if self.entered {
            EDIT.with(|edit| *edit.borrow_mut() = None);
        }
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/draw/sheet/settle/edit_routes/tests.rs"]
mod tests;
