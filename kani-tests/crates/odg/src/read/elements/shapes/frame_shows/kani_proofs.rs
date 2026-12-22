//! Kani proof of the angle the reader gives a connector's label (`put_connector_label_angle`), for each kind of element at **every** depth and
//! **every** chord from -π to π: an angle is written exactly for a connector outside any group, with text and no transform, and it is minus the
//! chord's, to the last bit.

use super::super::*;
use super::put_connector_label_angle;

#[kani::proof]
fn ordinary_connector_label_selects_the_inverse_chord() {
    use Kindof::*;
    let kinds =
        [Connector, Line, Rect, Ellipse, Circle, Polyline, Polygon, Path, RegularPolygon, Frame, Custom, Group, Object("measure"), Kept("other")];
    let index: usize = kani::any();
    kani::assume(index < kinds.len());
    let depth: usize = kani::any();
    let transformed: bool = kani::any();
    let has_text: bool = kani::any();
    let chord = f64::from_bits(kani::any());
    kani::assume((-std::f64::consts::PI..=std::f64::consts::PI).contains(&chord));
    // Record whether the reader requests a cell write and the exact cached angle it passes to that write.
    let mut correction = None;
    let result = put_connector_label_angle(kinds[index], depth, transformed, has_text, chord, |angle| {
        correction = Some(angle);
        Ok(())
    });
    assert!(result.is_ok());
    if let Some(angle) = correction {
        assert!(index == 0 && depth == 0 && !transformed && has_text);
        assert!(angle.is_finite() && chord + angle == 0.0);
        assert_eq!(angle.to_bits(), chord.to_bits() ^ (1_u64 << 63));
        kani::cover!(chord == std::f64::consts::PI, "positive half turn");
        kani::cover!(chord == -std::f64::consts::PI, "negative half turn");
        kani::cover!(chord.to_bits() == 0, "positive zero chord");
        kani::cover!(chord.to_bits() == (-0.0_f64).to_bits(), "negative zero chord");
    } else {
        assert!(index != 0 || depth != 0 || transformed || !has_text);
        kani::cover!((index == 1) & (depth == 0) & !transformed & has_text, "a line with text");
        kani::cover!((index == 0) & (depth > 0) & !transformed & has_text, "a grouped connector");
        kani::cover!((index == 0) & (depth == 0) & transformed & has_text, "a transformed connector");
        kani::cover!((index == 0) & (depth == 0) & !transformed & !has_text, "a connector without text");
    }
}
