//! Kani proof of which labels a reroute gives to the automatic angle rule ([`angle_edit`]): a native one, and an imported one with no formula and a
//! saved angle of 0. Any other imported label gets no edit. The rule is a stub, the angles are finite, and a formula is one of two texts.

use super::*;
use crate::draw::read::Pose;
use std::cell::Cell;

// A thread-local bit observes the stub call independently of its return value. With an atomic
// bit, Kani 0.68 with debug info gave Ordering::Relaxed the same address as the writable bit.
thread_local! {
    static AUTOMATIC: Cell<bool> = const { Cell::new(false) };
}

fn observe_automatic_rule(_: Option<&str>, _: f64, _: bool) -> Option<f64> {
    AUTOMATIC.set(true);
    None
}

/// The imported cell remains in its own frame. Its eventual page angle depends on the frame and the formula.
#[kani::proof]
#[kani::stub(routed_label_angle, observe_automatic_rule)]
#[kani::unwind(2)]
fn rerouting_keeps_explicit_imported_text_angles() {
    let held = f64::from_bits(kani::any());
    let angle = f64::from_bits(kani::any());
    kani::assume(held.is_finite() && angle.is_finite());
    let pose = Pose { pin: (0.0, 0.0), loc: (0.0, 0.0), angle, flip_x: kani::any(), flip_y: kani::any() };
    let routed = Routed { points: Vec::new(), pose, ours: kani::any() };
    let source = if kani::any() { "-40 deg-Angle" } else { "Angle/2" };
    let formula = kani::any::<bool>().then_some(source);
    let edit = angle_edit(formula, held, &routed, routed.ours);
    let automatic = AUTOMATIC.get();
    if routed.ours || (formula.is_none() && held == 0.0) {
        assert!(automatic);
    } else {
        assert!(!automatic);
        assert!(edit.is_none());
    }
    std::mem::forget(edit);
    let imported = !routed.ours;
    kani::cover!(imported & formula.is_some() & (held.to_bits() == 0), "formula with a positive zero cache");
    kani::cover!(imported & formula.is_some() & (held.to_bits() == (-0.0f64).to_bits()), "formula with a negative zero cache");
    kani::cover!(imported & formula.is_none() & (held < 0.0) & (angle == 0.0), "negative local constant in a level frame");
    kani::cover!(imported & formula.is_none() & (held > 0.0) & (angle != 0.0), "positive local constant in a turned frame");
    kani::cover!(imported & formula.is_none() & (held.to_bits() == 1), "smallest positive local constant");
    kani::cover!(imported & automatic & (held.to_bits() == 0), "bare positive zero takes the automatic rule");
    kani::cover!(imported & automatic & (held.to_bits() == (-0.0f64).to_bits()), "bare negative zero takes the automatic rule");
    // writes_for admits native labels here only after its separate automatic/authored decision.
    kani::cover!(routed.ours & formula.is_none() & automatic & (held != 0.0), "an automatic native label with a nonzero cached angle");
    kani::cover!(!automatic & pose.flip_x & !pose.flip_y, "horizontal flip only");
    kani::cover!(!automatic & !pose.flip_x & pose.flip_y, "vertical flip only");
    kani::cover!(!automatic & pose.flip_x & pose.flip_y, "both flips");
    kani::cover!(!automatic & !pose.flip_x & !pose.flip_y, "neither flip");
}
