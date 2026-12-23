//! The inherited cells of a shape's look whose native output has no fingerprint, judged by the value the markup says.

use diacraft_doc::{FormulaSlot, Sheet};

use super::{FRAME_TOLERANCE, number};
use crate::ext::payload::Tier2;

/// The lengths of a look: another program writes them on a grid of its own ([`FRAME_TOLERANCE`]).
const LENGTHS: [&str; 5] = ["LineWeight", "TopMargin", "BottomMargin", "LeftMargin", "RightMargin"];

/// The shares and the whole numbers of a look.
const SHARES: [&str; 3] = ["FillForegndTrans", "LineColorTrans", "VerticalAlign"];

/// How far a share may be from the markup's: LibreOffice writes a transparency in whole hundredths, half of one from the share it was given.
const SHARE_TOLERANCE: f64 = 0.0051;

/// The cells of the look that a shape takes from its master (`F="Inh"`, held with the value the writer wrote as the attribute) and that the markup says another value for: another program gave the shape
/// that value, which stands. A cell that the markup does not say is as it was, since a program leaves out what its own styles give. The cells with a fingerprint are judged by it
/// ([`super::judge`]); a cell with a formula of the shape's own keeps its formula, for a save of an edit of another cell may leave its attribute as it is.
pub(super) fn stale_look(t: &Tier2, native: &Sheet) -> Vec<&'static str> {
    let moved = |name: &str, tolerance: f64| {
        let Some(carried) = t.cells.get(name).filter(|cell| cell.formula == FormulaSlot::Inherit) else { return false };
        number(Some(carried)).zip(number(native.cells.get(name))).is_some_and(|(was, now)| (was - now).abs() > tolerance)
    };
    let lengths = LENGTHS.into_iter().filter(|name| moved(name, FRAME_TOLERANCE));
    lengths.chain(SHARES.into_iter().filter(|name| moved(name, SHARE_TOLERANCE))).collect()
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/ext/tier3/stale_look/tests.rs"]
mod tests;
