//! What a read may still hold: charged before anything is stored, so that a file too large is refused before the memory is taken.

use crate::error::Error;
use crate::limits::{MAX_HELD_TEXT, MAX_POINTS, MAX_VALUES};

/// What a data value holds beside its text.
const VALUE_BYTES: usize = 48;

/// What a control point holds, and a list that grows over it.
const POINT_BYTES: usize = 32;

pub(crate) struct Budget {
    /// Bytes of memory.
    bytes: usize,
    /// Bytes of the texts held, a value counted once for each element that holds it.
    text: usize,
    values: usize,
    points: usize,
}

impl Budget {
    pub(crate) fn new(bytes: usize) -> Budget {
        Budget { bytes, text: MAX_HELD_TEXT, values: MAX_VALUES, points: MAX_POINTS }
    }

    pub(crate) fn charge(&mut self, bytes: usize) -> Result<(), Error> {
        self.bytes = self.bytes.checked_sub(bytes).ok_or_else(Error::memory)?;
        Ok(())
    }

    /// Text an element holds.
    pub(crate) fn text(&mut self, bytes: usize) -> Result<(), Error> {
        self.text = self.text.checked_sub(bytes).ok_or_else(|| Error::too_many(MAX_HELD_TEXT, "bytes of text in its values and labels"))?;
        self.charge(bytes)
    }

    /// A data value an element holds, with a text of `bytes`.
    pub(crate) fn value(&mut self, bytes: usize) -> Result<(), Error> {
        self.values = self.values.checked_sub(1).ok_or_else(|| Error::too_many(MAX_VALUES, "data values"))?;
        self.charge(VALUE_BYTES)?;
        self.text(bytes)
    }

    /// The control points of an edge.
    pub(crate) fn points(&mut self, count: usize) -> Result<(), Error> {
        self.points = self.points.checked_sub(count).ok_or_else(|| Error::too_many(MAX_POINTS, "points of edges"))?;
        self.charge(count.saturating_mul(POINT_BYTES))
    }
}
