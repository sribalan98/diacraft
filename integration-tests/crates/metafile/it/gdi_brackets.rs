//! What a path bracket builds from the records between its two ends.

use diacraft_metafile::parse;

use crate::build::*;
use crate::inspect::*;

/// A red solid brush and the null pen, both selected.
fn red_brush() -> Vec<Vec<u8>> {
    vec![r(39, &u32s(&[1, 0, 0x0000_00FF, 0])), r(37, &u32s(&[1])), r(37, &u32s(&[0x8000_0008]))]
}

/// The one shape a path bracket fills whose records are `inside`, after a move to (10, 10) made before the bracket.
fn filled_bracket(inside: &[Vec<u8>]) -> Vec<([f64; 4], [u8; 4])> {
    let mut recs = red_brush();
    recs.extend([r(27, &i32s(&[10, 10])), r(59, &[])]);
    recs.extend_from_slice(inside);
    recs.extend([r(61, &[]), r(60, &[]), r(62, &i32s(&[10, 10, 50, 30]))]);
    fills(&parse(&emf(&recs)).unwrap())
}

#[test]
fn a_path_bracket_that_opens_with_a_line_starts_at_the_current_position() {
    // The triangle (10, 10), (50, 10), (50, 30): `EMR_LINETO` twice, `EMR_POLYLINETO` once, and `EMR_POLYBEZIERTO` along the same corners.
    let line_to = vec![r(54, &i32s(&[50, 10])), r(54, &i32s(&[50, 30]))];
    let polyline_to = vec![r(6, &[i32s(&[10, 10, 50, 30]), u32s(&[2]), i32s(&[50, 10, 50, 30])].concat())];
    let bezier_to = vec![r(5, &[i32s(&[10, 10, 50, 30]), u32s(&[3]), i32s(&[50, 10, 50, 10, 50, 30])].concat())];
    for (name, inside) in [("EMR_LINETO", line_to), ("EMR_POLYLINETO", polyline_to), ("EMR_POLYBEZIERTO", bezier_to)] {
        let f = filled_bracket(&inside);
        assert_eq!(f.len(), 1, "{name}: {f:?}");
        assert!(bbox_is(f[0].0, [10.0, 10.0, 50.0, 30.0]), "{name}: the figure starts at (10, 10): {f:?}");
    }
}
