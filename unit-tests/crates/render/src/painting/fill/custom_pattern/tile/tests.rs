use kurbo::Point;

use super::super::tests::tile;
use super::*;

#[test]
fn a_scaled_tile_is_measured_in_the_drawings_units_and_an_unscaled_one_on_paper() {
    let t = tile(0.5, 0.5);
    let fill = Rect::new(0.0, 0.0, 4.0, 4.0);
    // On a page of half a paper inch to a unit: an unscaled tile is a whole unit of the shape's frame, a scaled one half a unit.
    let step = |scaled| {
        let copies = t.fill_copies((Tiling::Repeat, scaled), 0.5, fill, None).unwrap();
        let mut xs: Vec<f64> = copies.iter().map(|a| (*a * Point::ZERO).x).collect();
        xs.sort_by(f64::total_cmp);
        xs.dedup();
        xs[1] - xs[0]
    };
    assert!((step(false) - 1.0).abs() < 1e-9);
    assert!((step(true) - 0.5).abs() < 1e-9);
}
