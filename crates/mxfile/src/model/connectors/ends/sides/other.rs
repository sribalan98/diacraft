//! What of the other end of a connector a side is chosen by.

use super::super::{End, Glue, Spec};
use crate::read::geom::Pt;

/// What of the other end of the connector a side is chosen by.
pub(in crate::model::connectors::ends) struct Other<'s, 'a> {
    spec: &'s Spec<'a>,
    /// The other end, when it is placed already.
    end: Option<End>,
    /// Where the other end aims from: its place, else its shape's centre.
    anchor: Option<Pt>,
}

impl<'s, 'a> Other<'s, 'a> {
    pub(in crate::model::connectors::ends) fn new(spec: &'s Spec<'a>, end: Option<End>, anchor: Option<Pt>) -> Self {
        Other { spec, end, anchor }
    }

    /// Whether no shape and no connector holds the other end.
    pub(super) fn free(&self) -> bool {
        self.spec.tgt.is_none() && self.end.is_none_or(|end| end.glue == Glue::Free)
    }

    /// The right edge of what must lie wholly left of a shape for its entity-relation end to take the left side: the upright box of the other shape, or the other end's own
    /// place when that end is fixed or free.
    pub(super) fn right_edge(&self) -> Option<f64> {
        match &self.spec.tgt {
            Some(tgt) if self.spec.fixed.is_none() => Some(tgt.xf.upright_box().right()),
            _ => self.anchor.map(|at| at.x),
        }
    }
}
