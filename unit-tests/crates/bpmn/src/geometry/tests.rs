use super::*;
use crate::geometry::scale::MARGIN;
use crate::raw::Bounds;

fn near(a: f64, b: f64) -> bool {
    (a - b).abs() < 1.0e-9
}

#[test]
fn a_resolution_counts_from_one_to_ten_thousand() {
    for units in [1.0, 72.0, 96.5, 10_000.0] {
        assert_eq!(units_per_inch(Some(units)), units);
    }
    for said in [None, Some(0.0), Some(-72.0), Some(0.999), Some(10_000.5), Some(f64::NAN), Some(f64::INFINITY)] {
        assert_eq!(units_per_inch(said), 96.0, "{said:?}");
    }
}

#[test]
fn the_page_is_the_drawing_with_a_margin_and_y_goes_up() {
    let mut extent = Extent::default();
    extent.take_box(&Bounds { x: 100.0, y: 78.0, width: 296.0, height: 80.0 });
    extent.take((330.0, 236.0));
    let scale = Scale::new(&extent, 96.0);
    let (width, height) = scale.page();
    assert!(near(width, 4.083_333_333_333_333) && near(height, 2.645_833_333_333_333), "{width} {height}");
    let frame = scale.frame(&Bounds { x: 100.0, y: 100.0, width: 36.0, height: 36.0 });
    assert!(near(frame.centre.0, 0.6875) && near(frame.centre.1, 1.729_166_666_666_667), "{frame:?}");
    let corner = scale.corner();
    assert!(near(corner.0, MARGIN) && near(corner.1, height - MARGIN), "{corner:?}");
}

#[test]
fn a_strip_needs_a_tenth_of_an_inch() {
    assert_eq!((strip(0.0999), strip(0.1), strip(-1.0)), (None, Some(0.1), None));
}

#[test]
fn the_last_lane_takes_what_the_others_leave() {
    assert_eq!(thicknesses(3.0, &[Some(1.0), Some(1.0)]), [1.0, 2.0]);
    assert_eq!(thicknesses(3.0, &[None, Some(1.0), None]), [1.0, 1.0, 1.0]);
    // The first two leave nothing, so the three share the pool as they would share a thicker one.
    assert_eq!(thicknesses(3.0, &[Some(2.0), Some(2.0), Some(2.0)]), [1.0, 1.0, 1.0]);
    assert!(thicknesses(3.0, &[]).is_empty());
    for whole in [0.5, 3.0, 400.0] {
        let all = thicknesses(whole, &[Some(1.0), None, Some(0.0), Some(250.0)]);
        assert!(all.iter().all(|thickness| *thickness > 0.0) && near(all.iter().sum(), whole), "{whole}: {all:?}");
    }
}
