//! The objects the file holds, by id: the bytes last written to each, so that an object equal to the one there is not written again.

use crate::plus::id;

/// The objects the file holds, by id: the bytes last written to each, so that an object equal to the one there is not written
/// again. EMF+ has no deletion: an object written to an id replaces the one there.
#[derive(Default)]
pub(crate) struct Objects {
    held: [Option<Vec<u8>>; id::COUNT],
}

impl Objects {
    /// Whether `id` holds an object of these bytes.
    pub(crate) fn holds(&self, id: u8, data: &[u8]) -> bool {
        matches!(self.held.get(usize::from(id)), Some(Some(d)) if d.as_slice() == data)
    }

    pub(super) fn keep(&mut self, id: u8, data: &[u8]) {
        if let Some(slot) = self.held.get_mut(usize::from(id)) {
            let mut v = slot.take().unwrap_or_default();
            v.clear();
            v.extend_from_slice(data);
            *slot = Some(v);
        }
    }
}
