use super::*;

fn def(layout: Layout) -> Definition {
    Definition {
        layout,
        start: Some([255, 0, 0]),
        end: Some([0, 0, 255]),
        start_intensity: 100.0,
        end_intensity: 100.0,
        border: 0.0,
        angle: 0.0,
        cx: 50.0,
        cy: 50.0,
        stops: Vec::new(),
    }
}

fn rows(s: &StandIn) -> Vec<(String, f64)> {
    s.stops.iter().map(|(c, at)| (crate::read::values::units::hex(*c), *at)).collect()
}

fn row(c: &str, at: f64) -> (String, f64) {
    (c.to_owned(), at)
}

#[test]
fn a_linear_gradient_runs_from_its_start_along_ninety_degrees_less_its_angle() {
    let s = stand_in(&def(Layout::Linear));
    assert_eq!((s.dir, s.angle), (0, Some(std::f64::consts::FRAC_PI_2)), "0 runs from the top down: the 90 degrees");
    assert_eq!(rows(&s), [row("#FF0000", 0.0), row("#0000FF", 1.0)]);
    let turned = stand_in(&Definition { angle: 90.0, ..def(Layout::Linear) });
    assert_eq!(turned.angle, Some(0.0), "90 starts at the left: DiaCraft's 0");
    let back = stand_in(&Definition { angle: -45.0, ..def(Layout::Linear) });
    assert!((back.angle.unwrap() - 135f64.to_radians()).abs() < 1e-12, "-45 starts at the top right: 135 degrees clockwise from the right");
    // A border of the start colour, as the spec's V25 has it.
    let border = stand_in(&Definition { border: 20.0, ..def(Layout::Linear) });
    assert_eq!(rows(&border), [row("#FF0000", 0.0), row("#FF0000", 0.2), row("#0000FF", 1.0)]);
}

#[test]
fn the_angle_is_a_turn_from_zero_up_to_a_whole_turn() {
    for (degrees, want) in [(0.0, 90.0), (90.0, 0.0), (180.0, 270.0), (450.0, 0.0), (-270.0, 0.0), (89.5, 0.5), (1e300, 0.0)] {
        let got = angle_of(degrees).to_degrees();
        assert!((0.0..360.0).contains(&got), "{degrees}: {got}");
        if degrees < 1e10 {
            assert!((got - want).abs() < 1e-9, "{degrees}: {got}, not {want}");
        }
    }
}

#[test]
fn an_axial_gradient_has_the_start_colour_on_its_axis_and_a_border_of_the_end_colour() {
    let s = stand_in(&def(Layout::Axial));
    assert_eq!(rows(&s), [row("#0000FF", 0.0), row("#FF0000", 0.5), row("#0000FF", 1.0)]);
    let border = stand_in(&Definition { border: 30.0, ..def(Layout::Axial) });
    assert_eq!(rows(&border), [row("#0000FF", 0.0), row("#0000FF", 0.15), row("#FF0000", 0.5), row("#0000FF", 0.85), row("#0000FF", 1.0)]);
    // The stops from the axis out, each twice.
    let three = stand_in(&Definition { stops: vec![(0.0, [255, 0, 0]), (0.25, [0, 255, 0]), (1.0, [0, 0, 255])], ..def(Layout::Axial) });
    assert_eq!(rows(&three), [row("#0000FF", 0.0), row("#00FF00", 0.375), row("#FF0000", 0.5), row("#00FF00", 0.625), row("#0000FF", 1.0)]);
}

#[test]
fn a_centred_gradient_has_the_end_colour_at_its_origin() {
    for (layout, dir) in [(Layout::Radial, 3), (Layout::Ellipsoid, 3), (Layout::Square, 10), (Layout::Rectangular, 10)] {
        let s = stand_in(&def(layout));
        assert_eq!((s.dir, s.angle), (dir, None), "{layout:?}");
        assert_eq!(rows(&s), [row("#0000FF", 0.0), row("#FF0000", 1.0)], "{layout:?}");
    }
    // A radial border: the start colour outside 0.7 and a core of the end colour inside 0.21 (measured).
    let border = stand_in(&Definition { border: 30.0, ..def(Layout::Radial) });
    assert_eq!(rows(&border), [row("#0000FF", 0.0), row("#0000FF", 0.21), row("#FF0000", 0.7), row("#FF0000", 1.0)]);
    let rect = stand_in(&Definition { border: 30.0, ..def(Layout::Rectangular) });
    assert_eq!(rows(&rect), [row("#0000FF", 0.0), row("#FF0000", 0.7), row("#FF0000", 1.0)]);
}

#[test]
fn a_centre_is_taken_to_the_nearest_origin_and_its_places_to_the_writers_scale() {
    let at = |layout: Layout, cx: f64, cy: f64| dir_of(layout, cx, cy);
    assert_eq!(
        [at(Layout::Radial, 0.0, 0.0), at(Layout::Radial, 100.0, 0.0), at(Layout::Radial, 0.0, 100.0), at(Layout::Radial, 100.0, 100.0)],
        [7, 6, 2, 1]
    );
    assert_eq!(
        [at(Layout::Rectangular, 0.0, 0.0), at(Layout::Square, 100.0, 0.0), at(Layout::Rectangular, 0.0, 100.0), at(Layout::Square, 100.0, 100.0)],
        [12, 11, 9, 8]
    );
    assert_eq!(
        [at(Layout::Ellipsoid, 50.0, 100.0), at(Layout::Ellipsoid, 50.0, 0.0), at(Layout::Rectangular, 50.0, 100.0), at(Layout::Square, 50.0, 0.0)],
        [4, 5, 4, 5]
    );
    assert_eq!(
        [at(Layout::Radial, 0.0, 50.0), at(Layout::Radial, 100.0, 50.0), at(Layout::Rectangular, 0.0, 50.0), at(Layout::Radial, 40.0, 60.0)],
        [3, 3, 10, 3]
    );
    assert_eq!([at(Layout::Radial, 24.9, 75.1), at(Layout::Radial, 25.0, 75.0), at(Layout::Radial, -5.0, 300.0)], [2, 3, 2]);
    // From a corner the file's gradient ends at half the way: the places are halved.
    let corner = stand_in(&Definition { cx: 0.0, cy: 0.0, ..def(Layout::Radial) });
    assert_eq!(corner.dir, 7);
    assert_eq!(rows(&corner), [row("#0000FF", 0.0), row("#FF0000", 0.5), row("#FF0000", 1.0)]);
}

#[test]
fn the_stops_are_the_ramp_and_their_places_outside_zero_to_one_are_cut_where_the_ramp_crosses_them() {
    let stops = vec![(-0.5, [255, 0, 0]), (0.5, [0, 255, 0]), (1.5, [0, 0, 255])];
    let s = stand_in(&Definition { stops, ..def(Layout::Linear) });
    assert_eq!(rows(&s), [row("#808000", 0.0), row("#00FF00", 0.5), row("#008080", 1.0)]);
    // A first stop after 0 holds its colour before it; two stops at one place are a hard edge.
    let late = stand_in(&Definition {
        stops: vec![(0.25, [255, 0, 0]), (0.5, [255, 0, 0]), (0.5, [0, 0, 255]), (0.75, [0, 0, 255])],
        ..def(Layout::Linear)
    });
    assert_eq!(
        rows(&late),
        [row("#FF0000", 0.0), row("#FF0000", 0.25), row("#FF0000", 0.5), row("#0000FF", 0.5), row("#0000FF", 0.75), row("#0000FF", 1.0)]
    );
}

#[test]
fn the_intensities_darken_the_colours_from_the_start_to_the_end() {
    let s = stand_in(&Definition { start_intensity: 50.0, end_intensity: 50.0, ..def(Layout::Linear) });
    assert_eq!(rows(&s), [row("#800000", 0.0), row("#000080", 1.0)]);
    let three = stand_in(&Definition {
        start_intensity: 100.0,
        end_intensity: 0.0,
        stops: vec![(0.0, [255, 0, 0]), (0.5, [0, 255, 0]), (1.0, [0, 0, 255])],
        ..def(Layout::Linear)
    });
    assert_eq!(rows(&three), [row("#FF0000", 0.0), row("#008000", 0.5), row("#000000", 1.0)]);
}

#[test]
fn more_than_ten_rows_are_ten_places_along_the_gradient() {
    let stops: Vec<(f64, [u8; 3])> = (0..=20).map(|i| (f64::from(i) / 20.0, [(i * 12) as u8, 0, 0])).collect();
    let s = stand_in(&Definition { stops, ..def(Layout::Linear) });
    assert_eq!(s.stops.len(), MOST_ROWS);
    assert_eq!(s.stops.first().map(|r| r.1), Some(0.0));
    assert_eq!(s.stops.last().map(|r| r.1), Some(1.0));
    assert!(s.stops.windows(2).all(|w| w[0].1 < w[1].1), "rising places: {:?}", s.stops);
    // Nine stops with a border's two held ends are nine rows, not ten resampled.
    let nine: Vec<(f64, [u8; 3])> = (0..9).map(|i| (f64::from(i) / 8.0, [0, (i * 30) as u8, 0])).collect();
    let s = stand_in(&Definition { stops: nine.clone(), border: 10.0, ..def(Layout::Axial) });
    assert!(s.stops.len() <= MOST_ROWS, "{:?}", s.stops);
    let s = stand_in(&Definition { stops: nine, border: 50.0, ..def(Layout::Linear) });
    assert_eq!(s.stops.len(), 10, "nine stops and the border's held start: {:?}", s.stops);
}

#[test]
fn a_definition_with_no_colours_is_black_and_the_places_stay_in_zero_to_one() {
    let s = stand_in(&Definition { start: None, end: None, border: 100.0, ..def(Layout::Radial) });
    assert!(s.stops.iter().all(|(c, at)| *c == [0, 0, 0] && (0.0..=1.0).contains(at)), "{:?}", s.stops);
    let s = stand_in(&Definition { border: 1e300, angle: -1e300, ..def(Layout::Axial) });
    assert!(s.stops.iter().all(|(_, at)| (0.0..=1.0).contains(at)) && s.angle.is_some_and(f64::is_finite), "{s:?}");
}
