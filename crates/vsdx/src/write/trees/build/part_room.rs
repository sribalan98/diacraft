//! The room of the part that is being made, until it is dropped (and then the room of the part that was being made before it, if any: a part is made inside another's save).

use crate::limits::Limits;

thread_local! {
    pub(super) static ROOM: std::cell::RefCell<Option<Room>> = const { std::cell::RefCell::new(None) };
}

/// The room of the part that is being made, until it is dropped (and then the room of the part that was being made before it, if any: a part is made inside another's save).
pub(in crate::write) struct PartRoom {
    outer: Option<Room>,
}

/// What is left of what the reader takes of **one part**, as the part is made: the items of its tree and the bytes it is written as, at the caps the
/// read-back of the save holds it to (`Limits::default()`: [`diacraft_opc::xml::XmlLimits::max_nodes`] and [`Limits::max_xml_bytes`]). A model whose shapes hold equal sheets is a
/// few megabytes held and, written out shape by shape, a tree of gigabytes (ten thousand shapes of a thousand rows are 100 million items): the writer counts what each shape
/// makes and stops at the shape that passes a cap, in words, and does not wait for the read-back to find a part it has no room for.
pub(super) struct Room {
    pub(super) items: usize,
    pub(super) bytes: u64,
}

impl PartRoom {
    /// Starts a part that already holds `items` items and `bytes` bytes (a part that is patched holds what the file has of it).
    pub(in crate::write) fn enter(items: usize, bytes: u64) -> PartRoom {
        let limits = Limits::default();
        let room = Room { items: limits.opc.xml.max_nodes.saturating_sub(items), bytes: limits.max_xml_bytes.saturating_sub(bytes) };
        PartRoom { outer: ROOM.with(|r| r.borrow_mut().replace(room)) }
    }
}

impl Drop for PartRoom {
    fn drop(&mut self) {
        ROOM.with(|r| *r.borrow_mut() = self.outer.take());
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/vsdx/src/write/trees/build/part_room/tests.rs"]
mod tests;
