//! The formula texts of the points of a drawing's outlines, as a read of the file meets them: what each costs the read, counted from the model before the file is written.

use std::collections::HashSet;

use crate::read::values::cells::{FORMULA_NODE_BYTES, MOST_FORMS, round9};
use crate::read::{ITEM_BYTES, cost};

/// The bytes of the longest text a read makes of a coordinate (`-Height*` and a number of seventeen digits with its point), and a few over.
const LONGEST: usize = 28;

/// The texts counted as kept: as many as a read keeps, less room for the texts of the drawing's other shapes, which take their places among them.
const MOST_KEPT: usize = MOST_FORMS - 256;

/// The items of a text a read has not kept: its parse of four nodes (`Width*0.4804`), and its characters twice, in the formula and in the set that is kept.
const NEW: usize = items_of_a_text(4);

/// The same for a share below 0, whose sign is a node of its own.
const NEW_BELOW_ZERO: usize = items_of_a_text(5);

/// The texts of the shares met so far that a read keeps. **A read parses a text once and shares it while it keeps it, and it keeps the first few thousand** (`read::values::cells::Forms`): a text
/// after those is parsed, held and charged at every point that has it. The outlines of one kind of plant share their texts, and those of a hundred kinds have several times more than are kept, so
/// a point of theirs costs half as much again as its row and cells.
#[derive(Default)]
pub(super) struct ShareTexts {
    /// By axis (`true` for the height) and share, rounded as the read rounds it.
    kept: HashSet<(bool, u64)>,
}

impl ShareTexts {
    /// What a read charges for the formula of a coordinate at `share` of the frame, beside the cell: nothing for 0, which is a constant, nor for a text it keeps. `None` is a share not known, which is
    /// charged as a text not met before.
    pub(super) fn items(&mut self, upright: bool, share: Option<f64>) -> usize {
        let Some(share) = share.map(round9) else { return NEW_BELOW_ZERO };
        let key = (upright, share.to_bits());
        if share == 0.0 || self.kept.contains(&key) {
            return 0;
        }
        if self.kept.len() < MOST_KEPT {
            self.kept.insert(key);
        }
        if share < 0.0 { NEW_BELOW_ZERO } else { NEW }
    }
}

/// The items of a text whose parse has `nodes` nodes.
const fn items_of_a_text(nodes: usize) -> usize {
    (cost::text(2 * LONGEST) + nodes * FORMULA_NODE_BYTES).div_ceil(ITEM_BYTES)
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/odg/src/write/save/budget/share_texts/tests.rs"]
mod tests;
