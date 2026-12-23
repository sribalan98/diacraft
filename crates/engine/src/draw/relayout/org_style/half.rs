//! Which part of the family's words block a position's own text takes ((4)): the whole block when it holds both words or none, the lower half when it holds the title and the name is a member's (Belt's), the upper half when it holds the name and the title is a member's.

use super::super::org_group::TextHomes;
use super::mix;
use crate::stencil::orgchart::families::At;
use diacraft_doc::ShapeRef;

/// Which part of the family's words block a position's own text takes ((4)): the whole block when it holds both words or none, the lower half when it holds the
/// title and the name is a member's (Belt's), the upper half when it holds the name and the title is a member's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Half {
    Whole,
    Upper,
    Lower,
}

impl Half {
    /// The bottom and the top of the part, in the block from `bottom` to `top`.
    pub(super) fn of(self, bottom: At, top: At) -> (At, At) {
        match self {
            Half::Whole => (bottom, top),
            Half::Upper => (mix(bottom, top, 0.5), top),
            Half::Lower => (bottom, mix(bottom, top, 0.5)),
        }
    }

    /// The part the position `at`'s own text takes, by its homes.
    pub(super) fn of_homes(homes: &TextHomes, at: &ShapeRef) -> Half {
        match (homes.name.at == *at, homes.title.at == *at) {
            (true, false) => Half::Upper,
            (false, true) => Half::Lower,
            _ => Half::Whole,
        }
    }
}
