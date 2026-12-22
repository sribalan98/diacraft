//! The master windows of a session, as a window asks about them before it closes.

use super::{DocId, DocKind};
use crate::Session;
use crate::session::State;

/// A master window of a session.
#[derive(Clone, Debug)]
pub struct MasterWindow<'a> {
    /// Its id in `document.list`, `master:N`.
    pub id: String,
    /// What the window calls it: the master's name, and the name of what the master belongs to.
    pub title: &'a str,
    /// Whether it has changes that are not in its master (`master.close` with `update` true puts them there).
    pub unsaved: bool,
    /// Whether it is the active document, the one a window shows.
    pub in_front: bool,
    /// Whether its master is one of the drawing's, so that another drawing in the drawing's place takes the window with it. A stencil's stays with its stencil.
    pub of_drawing: bool,
}

impl Session {
    /// The master windows that are open, in the order they were opened. It costs nothing for a session that has none.
    pub fn master_windows(&self) -> impl Iterator<Item = MasterWindow<'_>> {
        self.side.slots.iter().filter(|slot| slot.id.kind() == DocKind::Master).map(|slot| MasterWindow {
            id: slot.id.to_string(),
            title: &slot.info.title,
            unsaved: self.state_of(&slot.id).is_some_and(State::is_unsaved),
            in_front: slot.id == self.side.active,
            of_drawing: slot.info.owner == Some(DocId::Drawing),
        })
    }
}
