//! A path in EMF+ points (pixels of the reference device, y down, as `f32`) and their types.

use crate::limits::MAX_PATH_OBJECT_POINTS;

/// A path in EMF+ points (pixels of the reference device, y down, as `f32`) and their types. It holds at least one figure of a
/// start and a segment.
#[derive(Clone, Debug, Default, PartialEq)]
pub(crate) struct Floats {
    pub pts: Vec<[f32; 2]>,
    pub types: Vec<u8>,
}

impl Floats {
    pub(crate) fn len(&self) -> usize {
        self.pts.len()
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.pts.is_empty()
    }

    /// Whether it fits one path object.
    pub(crate) fn fits(&self) -> bool {
        self.pts.len() <= MAX_PATH_OBJECT_POINTS
    }
}
