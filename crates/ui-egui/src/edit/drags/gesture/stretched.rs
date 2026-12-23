//! What a resize drag stretches: one shape, or several by the handle box round them.

use diacraft_engine::snap::BoxAt;
use serde_json::{Value, json};

use super::Gesture;
use crate::edit::drags::snapping::sent;
use crate::edit::geom::{Basis, Handle, P};

/// The shapes a resize stretches. One shape's box is in the frame of its own axes, where the box now is (0, 0) to its size; the joint box of several shapes is square to the
/// page.
#[derive(Clone, Copy)]
pub(in crate::edit) enum Stretched<'a> {
    /// One shape.
    Shape(u32),
    /// Several shapes, and how far (inches) the handle box stands off their joint box.
    Shapes(&'a [u32], f64),
}

impl Stretched<'_> {
    /// The shapes.
    pub(in crate::edit) fn ids(&self) -> &[u32] {
        match self {
            Self::Shape(id) => std::slice::from_ref(id),
            Self::Shapes(ids, _) => ids,
        }
    }

    /// The box the handle's drag makes before any snap; with `keep` in proportion to the box now.
    pub(super) fn raw_box(self, g: &Gesture, handle: Handle, basis: Basis, keep: bool) -> (P, P) {
        match self {
            Self::Shape(_) => g.raw_frame_keeping(handle, basis, keep),
            Self::Shapes(_, margin) => g.raw_joint_keeping(handle, basis, margin, keep),
        }
    }

    /// The point of the box's frame at the page point `p`.
    pub(super) fn to_frame(self, basis: Basis, p: P) -> P {
        match self {
            Self::Shape(_) => basis.to_local(p),
            Self::Shapes(..) => p,
        }
    }

    /// The numbers sent for a box of the frame: where its lower left is on the page, then its width and height.
    pub(super) fn sent_box(self, basis: Basis, (lo, hi): (P, P)) -> BoxAt {
        let corner = match self {
            Self::Shape(_) => basis.to_page(lo),
            Self::Shapes(..) => lo,
        };
        (sent(corner.0), sent(corner.1), sent(hi.0 - lo.0), sent(hi.1 - lo.1))
    }

    /// The parameters of `shape.resize` that name the shapes.
    pub(super) fn named(self) -> Value {
        match self {
            Self::Shape(id) => json!({ "id": id }),
            Self::Shapes(ids, _) => json!({ "ids": ids }),
        }
    }
}
