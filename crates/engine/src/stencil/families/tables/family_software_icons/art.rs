//! **What each master draws** (M18): a published Tabler definition, two of them set together, one with a mark of DiaCraft's own,
//! or DiaCraft's own drawing, each made into the Icons family's [`Glyph`] (runs of lines and curves in shares of a square, y up, with the width of
//! their one stroke), which the finisher fits to the master's box.

use crate::iconset::IconDef;
use crate::stencil::family_icons::art::{Art, Glyph, Pair, Pen, Place};
use crate::stencil::icon_data::tabler;

/// The pointer with a small hourglass at its lower right: the cursor Background (M18: "an arrow pointer with a small hourglass").
pub(super) static POINTER_AND_HOURGLASS: Pair = Pair {
    first: &tabler::POINTER,
    first_at: Place { scale: 0.7, x: 0.0, y: 0.3 },
    second: &tabler::HOURGLASS,
    second_at: Place { scale: 0.42, x: 0.58, y: 0.0 },
};

/// The art of a master.
#[derive(Clone, Copy, Debug)]
pub(super) enum Pic {
    /// A published Tabler icon, unchanged.
    Tabler(&'static IconDef),
    /// Two published icons set together.
    Pair(&'static Pair),
    /// A published icon with a mark of DiaCraft's own drawn over it on the same grid.
    Over(&'static IconDef, fn(&mut Pen)),
    /// DiaCraft's own drawing, on the set's 24 by 24 grid with its stroke.
    Own(fn(&mut Pen)),
}

impl Pic {
    /// The picture the master draws.
    pub(super) fn glyph(&self) -> Glyph {
        match *self {
            Pic::Tabler(def) => Art::Tabler(def).glyph(),
            Pic::Pair(pair) => Art::Pair(pair).glyph(),
            Pic::Over(def, mark) => {
                let mut glyph = Art::Tabler(def).glyph();
                glyph.runs.extend(Art::Own(mark).glyph().runs);
                glyph
            }
            Pic::Own(draw) => Art::Own(draw).glyph(),
        }
    }
}

#[cfg(test)]
#[path = "../../../../../../../unit-tests/crates/engine/src/stencil/families/tables/family_software_icons/art/tests.rs"]
mod tests;
