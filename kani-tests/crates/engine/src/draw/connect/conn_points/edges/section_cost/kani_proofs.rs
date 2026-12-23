//! Kani proof of what a walk of a section is charged ([`SectionCost::walk`]), for every count: 64 and six fifths, rounded up, of a sum (the cells,
//! three for each step and one for each 512 of the curve work). Six times the sum stops at `u64::MAX` before the fifths are taken.

use super::*;

/// Counts of this target's usize width. The multiplication saturates *before* the fifths
/// are taken; characterize the ceiling by its defining inequalities, including saturation.
#[kani::proof]
fn connection_point_walk_charge_counts_and_saturates() {
    let cost = SectionCost { ix: None, cells: kani::any(), steps: kani::any(), curve_work: kani::any() };
    let got = cost.walk();
    let base = cost.cells as u128 + 3 * cost.steps as u128 + u128::from(cost.curve_work / 512);
    let scaled = (6 * base).min(u128::from(u64::MAX));
    let fifths = u128::from(got - 64);
    assert!(5 * fifths >= scaled && 5 * fifths < scaled + 5);
    kani::cover!(got == 64, "empty walk");
    kani::cover!((cost.cells == 0) & (cost.steps == 0) & (cost.curve_work == 512) & (got == 66), "first spline charge");
    kani::cover!((cost.cells == usize::MAX) & (cost.steps == usize::MAX) & (cost.curve_work == u64::MAX), "largest counters");
}
