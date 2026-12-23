//! Kani harnesses of a connector's text across formats: the cells that keep a bend's compensation, and the heading it compensates.

use super::{chord_heading, has_native_text_cells};

#[kani::proof]
#[kani::unwind(32)] // Includes the byte-wise comparison of the full chord formula.
fn an_authored_text_cell_excludes_the_whole_bend_from_compensation() {
    // Each field can independently hold any native formula, a literal, an authored or inherited
    // expression, or an unusable cell (every index outside this table).
    let formulas = [
        None,
        Some("ATAN2(EndY-BeginY,EndX-BeginX)"),
        Some("Width*1"),
        Some("Height*1"),
        Some("TxtWidth*0.5"),
        Some("TxtHeight*0.5"),
        Some("GUARD(Width*1)"),
        Some("Inh"),
        Some("-Angle"),
    ];
    let slots: [u8; 8] = kani::any();
    let [angle, width, height, pivot_x, pivot_y, pin_x, pin_y, turn] = slots;
    let selected = has_native_text_cells(|name| {
        let slot = match name {
            "Angle" => angle,
            "TxtWidth" => width,
            "TxtHeight" => height,
            "TxtLocPinX" => pivot_x,
            "TxtLocPinY" => pivot_y,
            "TxtPinX" => pin_x,
            "TxtPinY" => pin_y,
            "TxtAngle" => turn,
            _ => return None,
        };
        formulas.get(usize::from(slot)).copied()
    });
    assert!(selected == (slots == [1, 2, 3, 4, 5, 0, 0, 0]));
    kani::cover!(selected, "all native cells are eligible");
    kani::cover!(slots == [1, 6, 3, 4, 5, 0, 0, 0], "a guarded width alone excludes the bend");
    kani::cover!(slots == [1, 2, 3, 4, 5, 0, 0, 8], "an authored local angle alone excludes the bend");
    kani::cover!(slots == [1, 2, 3, 5, 4, 0, 0, 0], "swapping both local pin formulas excludes the bend");
    kani::cover!(slots == [1, 2, 3, 4, 5, 0, 9, 0], "an unusable numeric pin alone excludes the bend");
}

#[kani::proof]
fn a_compensated_heading_is_the_original_signed_chord_and_requires_a_zero_local_turn() {
    let chord: f64 = kani::any();
    let local: f64 = kani::any();
    let heading = chord_heading(chord, local);
    let eligible = local == 0.0 && chord != 0.0 && (-std::f64::consts::PI..=std::f64::consts::PI).contains(&chord);
    assert!(heading.is_some() == eligible);
    if let Some(angle) = heading {
        assert!(local == 0.0 && angle.is_finite() && angle != 0.0);
        assert!(angle.to_bits() == chord.to_bits());
        assert!((angle - chord) == 0.0);
    }
}
