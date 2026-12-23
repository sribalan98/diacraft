use kurbo::Point;

use super::super::tests::tile;
use super::*;

/// The middle of each edge of [`square`], in the order it is walked.
const EDGE_MIDDLES: [Point; 4] = [Point::new(0.5, 0.0), Point::new(1.0, 0.5), Point::new(0.5, 1.0), Point::new(0.0, 0.5)];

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

/// A closed square of 1 inch, 4 around, walked from the origin.
fn square() -> BezPath {
    let mut path = BezPath::new();
    path.move_to((0.0, 0.0));
    path.line_to((1.0, 0.0));
    path.line_to((1.0, 1.0));
    path.line_to((0.0, 1.0));
    path.close_path();
    path
}

#[test]
fn a_copy_that_covers_a_whole_closed_outline_is_cut_at_its_corners_and_laid_along_its_edges() {
    // The tile is 6 inches, the outline 4: tiled, the copy keeps its length, so its inches 0 to 1 lie on the first edge, 1 to 2 on the second, and so on.
    let copies = tile(6.0, 0.2).line_copies((Along::Tiled, false), 1.0, &square(), 0.001).unwrap();
    assert_eq!(copies.len(), 4);
    for (i, ((place, clip), middle)) in copies.iter().zip(EDGE_MIDDLES).enumerate() {
        let from = i as f64;
        assert!((*place * Point::new(from + 0.5, 0.1)).distance(middle) < 1e-9, "piece {i}");
        let clip = clip.unwrap();
        assert!(i == 0 || (clip.x0 - from).abs() < 1e-9, "piece {i} starts where the one before it ends: {clip:?}");
        assert!((clip.x1 - (from + 1.0)).abs() < 1e-9, "piece {i} ends with its edge: {clip:?}");
    }
}

#[test]
fn a_stretched_copy_that_covers_a_whole_closed_outline_is_laid_along_its_edges_at_its_stretch() {
    // Stretched, the tile's 6 inches are the outline's 4: an edge takes 1.5 inches of the tile.
    let copies = tile(6.0, 0.2).line_copies((Along::Stretched, false), 1.0, &square(), 0.001).unwrap();
    assert_eq!(copies.len(), 4);
    for (i, ((place, _), middle)) in copies.iter().zip(EDGE_MIDDLES).enumerate() {
        assert!((*place * Point::new(1.5 * (i as f64 + 0.5), 0.1)).distance(middle) < 1e-9, "piece {i}");
    }
}

#[test]
fn a_copy_that_covers_only_part_of_a_closed_outline_lies_on_its_chord() {
    let copies = tile(3.0, 0.2).line_copies((Along::Tiled, false), 1.0, &square(), 0.001).unwrap();
    assert_eq!(copies.len(), 2);
    let (place, clip) = copies[0];
    assert!(clip.is_none());
    assert!((place * Point::new(3.0, 0.1)).distance(Point::new(0.0, 1.0)) < 1e-9, "the first copy ends 3 inches along, on the last corner");
}

#[test]
fn a_line_with_no_length_takes_no_copy_and_says_why() {
    let mut path = BezPath::new();
    path.move_to((1.0, 1.0));
    path.line_to((1.0, 1.0));
    assert_eq!(tile(0.4, 0.2).line_copies((Along::Tiled, false), 1.0, &path, 0.001), Err(Why::NoLength));
}
