//! What the flattening of one shape gave: the copy and what it lost.

use super::{Lost, Made};
use crate::draw::PathStyle;
use diacraft_doc::{Master, Shape};
use diacraft_odg::EndGlue;
use std::sync::Arc;

/// What the flattening of one shape gave: the copy and what it lost.
pub(super) struct Entry {
    pub(super) flat: Arc<Shape>,
    pub(super) lost: Lost,
    pub(super) style: Option<PathStyle>,
}

impl Entry {
    pub(super) fn made(&self, source: &Arc<Shape>, master: Option<Arc<Master>>, glued: Option<[Option<EndGlue>; 2]>, selection: [u32; 7]) -> Made {
        Made { source: Arc::clone(source), flat: Arc::clone(&self.flat), lost: self.lost, master, glued, style: self.style, selection }
    }
}
