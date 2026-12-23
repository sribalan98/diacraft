//! What an item whose formula can run does.

use super::super::Effect;

/// What an item whose formula can run does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::draw::behavior::actions) enum Runs {
    /// The formula is the one call `DOCMD(n)`.
    Command(Effect),
    /// The formula sets cells, and may call `DOCMD(n)` beside that.
    Cells,
}

impl Runs {
    pub(in crate::draw::behavior::actions) fn effect(self) -> Effect {
        match self {
            Runs::Command(effect) => effect,
            Runs::Cells => Effect::SetCells,
        }
    }
}
