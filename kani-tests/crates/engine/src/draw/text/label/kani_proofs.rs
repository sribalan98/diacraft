//! Kani harnesses of a connector's label: the imported angle formulas a reroute keeps.

use super::routed_label_angle;

/// For every finite connector angle and all four flip states, rerouting keeps the imported formulas, including the plain child rotations.
/// An absent formula, an unrelated formula and a non-finite degree literal request a replacement. The 22-byte prefix comparison fits in 24 unwinds.
#[kani::proof]
#[kani::unwind(24)]
fn rerouting_preserves_imported_label_angle_formulas() {
    let angle: f64 = kani::any();
    kani::assume(angle.is_finite());
    let flip_x: bool = kani::any();
    let flip_y: bool = kani::any();
    let flipped_once = flip_x != flip_y;
    let preserves = |formula| routed_label_angle(Some(formula), angle, flipped_once).is_none();
    assert!(preserves("IF(FlipX=FlipY,1,-1)*(0 deg-Angle)"));
    assert!(preserves("IF(FlipX=FlipY,1,-1)*(-30 deg-Angle)"));
    assert!(preserves("IF(FlipX=FlipY,1,-1)*(12.5 deg-Angle)"));
    assert!(preserves("IF(FlipX=FlipY,1,-1)*(-75 deg-Angle)"));
    assert!(preserves("IF(FlipX=FlipY,1,-1)*(-40 deg-Angle)"));
    assert!(preserves("IF(FlipX=FlipY,1,-1)*(32.5 deg-Angle)"));

    assert!(!preserves("Angle/2"));
    assert!(!preserves("IF(FlipX=FlipY,1,-1)*(NaN deg-Angle)"));
    assert!(routed_label_angle(None, angle, flipped_once).is_some());
    kani::cover!(flipped_once && angle < 0.0, "a reflected connector with a negative rotation");
    kani::cover!(!flipped_once && angle > 0.0, "a connector with matching flips and a positive rotation");
}
