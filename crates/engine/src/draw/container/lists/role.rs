//! What a shape is in a cross-functional flowchart.

use crate::stencil::swimlane::FRAME;
use crate::stencil::swimlane::LANE;
use crate::stencil::swimlane::LANES;
use crate::stencil::swimlane::PHASE;
use crate::stencil::swimlane::PHASES;
use crate::stencil::swimlane::POOL;

/// What a shape is in a cross-functional flowchart.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Role {
    Frame,
    Lanes,
    Phases,
    Lane,
    Phase,
    Other,
}

impl Role {
    pub(super) fn from_word(word: &str) -> Role {
        match word {
            FRAME | POOL => Role::Frame,
            LANES => Role::Lanes,
            PHASES => Role::Phases,
            LANE => Role::Lane,
            PHASE => Role::Phase,
            _ => Role::Other,
        }
    }
}
