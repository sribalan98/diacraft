use super::*;

/// The corners, in the order of the shape's own frame, of a `w` by `h` shape with its pin in its middle at (5, 5), turned `degrees`.
fn turned_corners(w: f64, h: f64, degrees: f64) -> [P; 4] {
    let (s, c) = degrees.to_radians().sin_cos();
    let at = |x: f64, y: f64| (5.0 + (x - w / 2.0) * c - (y - h / 2.0) * s, 5.0 + (x - w / 2.0) * s + (y - h / 2.0) * c);
    [at(0.0, 0.0), at(w, 0.0), at(w, h), at(0.0, h)]
}

#[test]
fn a_box_is_turned_when_its_sides_are_square_to_each_other_and_not_square_to_the_page_by_more_than_a_tolerance() {
    assert!(is_turned(&turned_corners(2.0, 1.0, 30.0)) && is_turned(&turned_corners(2.0, 1.0, -30.0)) && is_turned(&turned_corners(1.0, 2.0, 135.0)));
    for degrees in [0.0, 90.0, 180.0, 270.0, 360.0, -90.0] {
        assert!(!is_turned(&turned_corners(2.0, 1.0, degrees)), "{degrees}");
    }
    // A box whose sides are not square to each other is no box that is turned (it is framed by its bounds): skewed, with the same sides.
    assert!(!is_turned(&[(0.0, 0.0), (2.0, 0.0), (2.5, 1.0), (0.5, 1.0)]));
    assert!(!is_turned(&[(0.0, 0.0), (2.0, 1.0), (2.5, 1.5), (0.5, 0.5)]));
    // No size, and numbers that are not finite.
    assert!(!is_turned(&[(1.0, 1.0), (1.0, 1.0), (0.0, 2.0), (0.0, 2.0)]));
    assert!(!is_turned(&[(1.0, 1.0), (2.0, 2.0), (2.0, 2.0), (1.0, 1.0)]));
    let mut nan = turned_corners(2.0, 1.0, 30.0);
    nan[1].0 = f64::NAN;
    assert!(!is_turned(&nan));
    let mut inf = turned_corners(2.0, 1.0, 30.0);
    inf[1].1 = f64::INFINITY;
    assert!(!is_turned(&inf));
}

/// The corners moved by `off` in both coordinates: the sums round as the corners of a shape with its pin that far from the origin do.
fn far(c: [P; 4], off: f64) -> [P; 4] {
    c.map(|p| (p.0 + off, p.1 + off))
}

#[test]
fn a_box_far_from_the_origin_is_turned_by_the_same_rule_with_the_rounding_of_its_corners_allowed() {
    // A 2 by 0.5 box turned 30 degrees is turned at every distance (at 1e8 the corners are rounded to 1.5e-8 inch, and the sides were held square to a billionth of
    // their length); a box at a quarter turn is not, whatever its corners were rounded to.
    for off in [0.0, 1.0e4, 1.0e5, 1.0e6, 1.0e7, 1.0e8, 1.0e9, 1.0e10] {
        for degrees in [30.0, 135.0, -60.0, 0.01] {
            assert!(is_turned(&far(turned_corners(2.0, 0.5, degrees), off)), "{degrees} degrees at {off:e}");
        }
        for degrees in [0.0, 90.0, 180.0, 270.0, -90.0, 360.0] {
            assert!(!is_turned(&far(turned_corners(2.1, 0.47, degrees), off)), "{degrees} degrees at {off:e}");
        }
    }
    // A real turn of 1e-4 radian is one at 1e8, and a box really skewed by a thousandth of an inch is no box there either.
    assert!(is_turned(&far(turned_corners(2.0, 0.5, 1.0e-4_f64.to_degrees()), 1.0e8)));
    let skewed = far([(0.0, 0.0), (2.0, 0.0), (2.5, 1.0), (0.5, 1.0)], 1.0e8);
    assert!(!is_turned(&skewed));
    let mut off_square = far(turned_corners(2.0, 0.5, 30.0), 1.0e8);
    off_square[3].0 += 1.0e-3;
    assert!(!is_turned(&off_square));
}

#[test]
fn the_rounding_of_a_far_corner_moves_the_angle_of_a_quarter_turn_by_no_more_than_the_noise_over_its_side() {
    // A box at a quarter turn whose corners were rounded at 1e8 (a step of 1.5e-8 inch) has its angle off by that over its side. 5e-8 radian is within the noise of a corner
    // there (3.4e-7 over a side of 2.1), 1e-5 radian is a turn; near the origin 5e-8 radian is a turn too.
    let off_by = |radians: f64| far(turned_corners(2.1, 0.47, 90.0 + radians.to_degrees()), 1.0e8);
    assert!(!is_turned(&off_by(5.0e-8)));
    assert!(!is_turned(&off_by(2.0e-7)));
    // The noise over the side is 3.4e-7 there: 5e-7 and 8e-7 radian are turns (a tolerance that was the noise itself, 7e-7, or the noise times the side, 1.5e-6, was too wide).
    assert!(is_turned(&off_by(5.0e-7)) && is_turned(&off_by(8.0e-7)));
    assert!(is_turned(&off_by(1.0e-5)));
    assert!(is_turned(&turned_corners(2.1, 0.47, 90.0 + 5.0e-8_f64.to_degrees())));
}

#[test]
fn a_long_box_far_from_the_origin_is_square_to_itself_by_the_noise_times_its_length() {
    // The error of a dot product of two sides is the noise times the longer side: a box 100 inches long at 1e10 is square within 3.5e-5 times 100, which a tolerance
    // that took the noise over the length (3.5e-7) would not hold.
    assert!(is_turned(&far(turned_corners(100.0, 30.0, 30.0), 1.0e10)));
    assert!(is_turned(&far(turned_corners(100.0, 30.0, 30.0), 1.0e8)));
}

#[test]
fn the_noise_is_that_of_the_largest_coordinate_of_either_axis() {
    // A shape far out in y only: its corners are rounded to 1.5e-8 there, and are still square to each other and turned.
    let far_up = |c: [P; 4]| c.map(|p| (p.0, p.1 + 1.0e8));
    assert!(is_turned(&far_up(turned_corners(2.0, 0.5, 30.0))));
    assert!(!is_turned(&far_up(turned_corners(2.1, 0.47, 90.0))));
    let far_right = |c: [P; 4]| c.map(|p| (p.0 + 1.0e8, p.1));
    assert!(is_turned(&far_right(turned_corners(2.0, 0.5, 30.0))));
}

#[test]
fn a_box_with_one_side_smaller_than_the_rounding_of_its_corners_is_no_turned_box() {
    // At 1e12 the noise of a corner is 3.5e-3 inch: a box 2 inches long and a thousandth thick has a side to read an angle from and another that is lost in the noise.
    assert!(!is_turned(&far(turned_corners(2.0, 0.001, 30.0), 1.0e12)));
    assert!(is_turned(&far(turned_corners(2.0, 0.5, 30.0), 1.0e12)));
}

#[test]
fn a_box_smaller_than_the_rounding_of_its_corners_is_no_turned_box() {
    // At 1e12 a step of a number is 1.2e-4 inch and the noise of a corner 3.5e-3: a box a thousandth of an inch across has no sides to read an angle from.
    assert!(!is_turned(&far(turned_corners(0.001, 0.001, 30.0), 1.0e12)));
    assert!(is_turned(&far(turned_corners(2.0, 0.5, 30.0), 1.0e12)));
    // Numbers too big to hold a box at all.
    assert!(!is_turned(&far(turned_corners(2.0, 0.5, 30.0), 1.0e300)));
}

#[test]
fn the_sides_of_a_turned_box_may_be_off_square_by_a_billionth_and_not_by_a_millionth() {
    // The fourth corner moved along the first side by `e`: the dot of the sides is 2 e, and the tolerance a billionth of the longer side squared (4 billionths).
    let skewed = |e: f64| {
        let mut c = turned_corners(2.0, 1.0, 30.0);
        let (s, co) = 30.0_f64.to_radians().sin_cos();
        c[3] = (c[3].0 + e * co, c[3].1 + e * s);
        c
    };
    assert!(is_turned(&skewed(1.0e-9)) && is_turned(&skewed(0.0)));
    assert!(!is_turned(&skewed(1.0e-6)));
}

fn item(id: u32, x: f64, y: f64, w: f64, h: f64) -> Item {
    let corners = [(x, y), (x + w, y), (x + w, y + h), (x, y + h)];
    Item {
        id,
        corners,
        bbox: Rect::round(&corners).unwrap(),
        at: ShapeRef { owner: Owner::Page(1), path: vec![id] },
        line: true,
        angle: 0.0,
        frame_angle: 0.0,
        path_box: None,
        path_cut: false,
    }
}

fn index_of(items: Vec<Item>) -> ShapeIndex {
    let mut index = ShapeIndex {
        cell: 1.0,
        items: Vec::new(),
        buckets: HashMap::new(),
        big: Vec::new(),
        by_id: HashMap::new(),
        read: 0,
        total: 0,
        truncated: false,
        bounds_by_paths: 0,
        bounds_by_corners: 0,
        bounds_cut: 0,
        box_cost: OutlineWork::default(),
        members: 0,
        parents: HashMap::new(),
    };
    for item in items {
        index.insert(item);
    }
    index
}

#[test]
fn a_query_finds_the_shapes_near_the_window_and_not_the_others() {
    let index = index_of(vec![item(1, 0.0, 0.0, 1.0, 1.0), item(2, 5.0, 5.0, 1.0, 1.0), item(3, 0.5, 0.5, 0.2, 0.2)]);
    let found = index.gather(&Rect { x0: 0.4, y0: 0.4, x1: 0.6, y1: 0.6 }, 10, &|_| false);
    let ids: Vec<u32> = found.items.iter().map(|i| i.id).collect();
    assert!(ids.contains(&1) && ids.contains(&3) && !ids.contains(&2));
    // The shape far away was not even looked at.
    assert!(found.examined <= 2, "{}", found.examined);
}

#[test]
fn the_shapes_being_moved_are_not_found() {
    let index = index_of(vec![item(1, 0.0, 0.0, 1.0, 1.0), item(2, 0.5, 0.5, 1.0, 1.0)]);
    let found = index.gather(&Rect { x0: 0.0, y0: 0.0, x1: 2.0, y1: 2.0 }, 10, &|id| id == 1);
    assert_eq!(found.items.iter().map(|i| i.id).collect::<Vec<_>>(), [2]);
}

#[test]
fn a_window_with_more_shapes_than_the_limit_keeps_the_nearest() {
    let items: Vec<Item> = (0..40).map(|i| item(i, f64::from(i) * 0.05, 0.0, 0.01, 0.01)).collect();
    let index = index_of(items);
    let found = index.gather(&Rect { x0: 0.0, y0: -0.5, x1: 3.0, y1: 0.5 }, 5, &|_| false);
    assert_eq!(found.items.len(), 5);
    assert!(found.cut);
    // Nearest to the window's middle (x 1.5): shapes 30 (x 1.5) first.
    assert_eq!(found.items.first().map(|i| i.id), Some(30));
}

#[test]
fn a_huge_shape_is_a_big_one_and_found_by_every_query() {
    let index = index_of(vec![item(1, -1000.0, -1000.0, 2000.0, 2000.0), item(2, 5.0, 5.0, 1.0, 1.0)]);
    assert_eq!(index.big.len(), 1);
    let found = index.gather(&Rect { x0: 100.0, y0: 100.0, x1: 101.0, y1: 101.0 }, 10, &|_| false);
    assert_eq!(found.items.iter().map(|i| i.id).collect::<Vec<_>>(), [1]);
}

#[test]
fn many_big_shapes_are_all_in_the_index_and_found_by_the_window_they_meet() {
    // Every big shape is in the index, past 256 as well.
    let n = 300u32;
    let items: Vec<Item> = (0..n).map(|i| item(i, -1000.0, -1000.0, 2000.0 + f64::from(i), 2000.0)).collect();
    let index = index_of(items);
    assert_eq!((index.big.len(), index.len()), (n as usize, n as usize));
    assert!(!index.truncated);
    let found = index.gather(&Rect { x0: 100.0, y0: 100.0, x1: 101.0, y1: 101.0 }, 400, &|_| false);
    assert_eq!(found.items.len(), n as usize, "the last one is found too");
    assert!(found.items.iter().any(|i| i.id == n - 1));
    // They cost visits, like any bucket entry, so thousands of them are cut by the cap and say so.
    let items: Vec<Item> = (0..5_000u32).map(|i| item(i, -1000.0, -1000.0, 2000.0 + f64::from(i), 2000.0)).collect();
    let crowded = index_of(items);
    let found = crowded.gather(&Rect { x0: 100.0, y0: 100.0, x1: 101.0, y1: 101.0 }, 64, &|_| false);
    assert!(found.visited <= MAX_VISITS && found.cut, "{found:?}");
}

#[test]
fn a_crowded_corner_does_not_hide_the_shape_under_the_pointer() {
    // L-c: the window is 5 buckets across. 4,300 tiny shapes sit in the bucket at its low corner, which was visited first and used up the visits; the one
    // shape at its middle was never looked at.
    let mut items: Vec<Item> = (0..4_300u32).map(|i| item(i, -1.9 + f64::from(i % 10) * 0.001, -1.9, 0.01, 0.01)).collect();
    items.push(item(9_999, 0.0, 0.0, 0.2, 0.2));
    let index = index_of(items);
    let found = index.gather(&Rect { x0: -2.0, y0: -2.0, x1: 2.0, y1: 2.0 }, 64, &|_| false);
    assert!(found.cut && found.visited <= MAX_VISITS, "{}: {}", found.visited, found.cut);
    assert_eq!(found.items.first().map(|i| i.id), Some(9_999), "the nearest to the middle of the window is found, and first");
}

#[test]
fn the_rings_round_a_bucket_are_each_bucket_once() {
    let mut seen = std::collections::HashSet::new();
    let mut order = Vec::new();
    for r in 0..=6 {
        for cell in ring(10, -3, r) {
            assert_eq!((cell.0 - 10).abs().max((cell.1 + 3).abs()), r, "{cell:?}");
            assert!(seen.insert(cell), "{cell:?} twice");
            order.push(r);
        }
    }
    assert_eq!(seen.len(), 13 * 13);
    assert!(order.windows(2).all(|w| w[0] <= w[1]), "nearest rings first");
}

#[test]
fn hostile_boxes_and_windows_do_not_overflow_or_loop() {
    let index = index_of(vec![item(1, 1.0e300, 1.0e300, 1.0, 1.0), item(2, -1.0e300, 0.0, 5.0, 1.0)]);
    assert_eq!(index.len(), 2);
    let found = index.gather(&Rect { x0: -1.0e300, y0: -1.0e300, x1: 1.0e300, y1: 1.0e300 }, 10, &|_| false);
    assert!(found.examined <= 2);
    let found = index.gather(&Rect { x0: f64::NAN, y0: 0.0, x1: 1.0, y1: 1.0 }, 10, &|_| false);
    assert!(found.items.len() <= 2);
    assert!(Rect::round(&[(f64::NAN, 0.0)]).is_none() && Rect::round(&[]).is_none());
}

#[test]
fn a_window_wider_than_the_bound_costs_the_bound_not_the_width() {
    // 10,000 shapes spread along a line a kilometre long; a window across all of it looks at the buckets round its middle only.
    let items: Vec<Item> = (0..10_000u32).map(|i| item(i, f64::from(i) * 0.1, 0.0, 0.05, 0.05)).collect();
    let index = index_of(items);
    let found = index.gather(&Rect { x0: 0.0, y0: -1.0, x1: 1000.0, y1: 1.0 }, 64, &|_| false);
    assert!(found.examined <= 48 * 10 + 1, "examined {}", found.examined);
    assert!(found.items.len() <= 64);
}

/// A shape of a themed page draws the line its theme gives it, and the index says so. Its `LinePattern` holds the theme's marker, read as the
/// picture reads it: read as 0, every shape of a Basic Flowchart drawing would be one with no line, and be passed over by the alignment of the adopted policy.
#[test]
fn a_shape_whose_line_the_theme_gives_draws_a_line() {
    let mut s = crate::Session::new();
    s.execute("file.new", &serde_json::json!({"template": "basic_flowchart", "units": "us"})).unwrap();
    let page = s.document().unwrap().first_foreground_page().unwrap().id;
    let made = s.execute("shape.drop", &serde_json::json!({"master": "Process", "stencil": "flowchart", "page": page, "x": 3.0, "y": 3.0})).unwrap();
    let id = u32::try_from(made["id"].as_u64().unwrap()).unwrap();
    let index = ShapeIndex::build(s.document().unwrap(), page, 1.0, MAX_INDEXED);
    assert!(index.find(id).unwrap().line, "the Process draws its theme's line");
}
