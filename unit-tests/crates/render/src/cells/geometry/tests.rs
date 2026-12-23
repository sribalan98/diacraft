//! What a section of geometry counts for in rows.

use diacraft_geom::kurbo::Size;
use diacraft_geom::{GeomRow, build_paths};

use super::section_weight;
use crate::frames::limits::ELEMENTS_PER_ROW;

/// What the section of `rows` counts for, in a shape of an inch.
fn weight_of(rows: &[GeomRow]) -> usize {
    let built = build_paths(rows, Size { width: 1.0, height: 1.0 }).unwrap();
    section_weight(rows.len(), built.stroke.elements().len().max(built.fill.elements().len()))
}

#[test]
fn a_section_of_straight_rows_counts_for_its_rows() {
    // A row makes one piece, and a rectangle of five rows five and a closing one.
    for rows in [0, 1, 5, 256, 31_273] {
        assert_eq!(section_weight(rows, rows), rows);
        assert_eq!(section_weight(rows, rows * ELEMENTS_PER_ROW), rows, "an arc of up to {ELEMENTS_PER_ROW} pieces is a row");
    }
}

#[test]
fn a_row_of_many_points_counts_for_the_pieces_it_makes() {
    assert_eq!(section_weight(2, 2 * ELEMENTS_PER_ROW + 1), 3);
    assert_eq!(section_weight(2, 50_001), 50_001_usize.div_ceil(ELEMENTS_PER_ROW));
    assert_eq!(section_weight(0, 1), 1);
    assert_eq!(section_weight(1, usize::MAX), usize::MAX.div_ceil(ELEMENTS_PER_ROW));
}

#[test]
fn a_line_and_an_arc_of_an_ordinary_shape_are_a_row_each_and_a_circle_two_or_three() {
    for size in [0.02, 0.5, 2.0] {
        let start = GeomRow::MoveTo { x: 0.0, y: 0.0 };
        assert_eq!(weight_of(&[start.clone(), GeomRow::LineTo { x: size, y: 0.0 }]), 2, "a line of {size} inches");
        // The bow of a quarter turn.
        let bow = size / 2.0 * (std::f64::consts::SQRT_2 - 1.0);
        assert_eq!(weight_of(&[start, GeomRow::ArcTo { x: size, y: 0.0, bow }]), 2, "an arc of {size} inches");
        let circle = GeomRow::Ellipse { x: 0.0, y: 0.0, first_x: size, first_y: 0.0, second_x: 0.0, second_y: size };
        assert!((2..=3).contains(&weight_of(&[circle])), "a circle of {size} inches");
    }
}
