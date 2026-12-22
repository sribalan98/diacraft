//! A path: figures made of lines and cubic curves.

use super::Seg;

/// A path: figures made of lines and cubic curves.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Path {
    pub segs: Vec<Seg>,
}

impl Path {
    pub fn is_empty(&self) -> bool {
        self.segs.is_empty()
    }
}
