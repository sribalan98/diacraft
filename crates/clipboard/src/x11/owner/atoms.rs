//! The atoms the protocol names.

use crate::ClipboardError;
use crate::x11::port::{Atom, XPort};

/// The atoms the protocol names.
pub(super) struct Atoms {
    pub(super) clipboard: Atom,
    pub(super) manager: Atom,
    pub(super) targets: Atom,
    pub(super) timestamp: Atom,
    pub(super) multiple: Atom,
    pub(super) save_targets: Atom,
    pub(super) incr: Atom,
    pub(super) atom: Atom,
    pub(super) atom_pair: Atom,
    pub(super) integer: Atom,
    pub(super) null: Atom,
    pub(super) utf8: Atom,
    pub(super) string: Atom,
    pub(super) text: Atom,
    /// The property of ours whose change tells the server's time.
    pub(super) clock: Atom,
    /// The properties of ours that answers arrive in, in turn: a late answer to an old request cannot be taken for the new one.
    pub(super) answers: [Atom; 2],
    /// The property of ours that lists what a clipboard manager is to save.
    pub(super) save: Atom,
}

impl Atoms {
    pub(super) fn new(port: &mut impl XPort) -> Result<Atoms, ClipboardError> {
        Ok(Atoms {
            clipboard: port.atom("CLIPBOARD")?,
            manager: port.atom("CLIPBOARD_MANAGER")?,
            targets: port.atom("TARGETS")?,
            timestamp: port.atom("TIMESTAMP")?,
            multiple: port.atom("MULTIPLE")?,
            save_targets: port.atom("SAVE_TARGETS")?,
            incr: port.atom("INCR")?,
            atom: port.atom("ATOM")?,
            atom_pair: port.atom("ATOM_PAIR")?,
            integer: port.atom("INTEGER")?,
            null: port.atom("NULL")?,
            utf8: port.atom("UTF8_STRING")?,
            string: port.atom("STRING")?,
            text: port.atom("TEXT")?,
            clock: port.atom("DIACRAFT_CLIPBOARD_TIME")?,
            answers: [port.atom("DIACRAFT_CLIPBOARD_DATA_A")?, port.atom("DIACRAFT_CLIPBOARD_DATA_B")?],
            save: port.atom("DIACRAFT_CLIPBOARD_SAVE")?,
        })
    }
}
