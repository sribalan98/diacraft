use super::*;

/// The picks LibreOffice 26.8.2.2 made for a box A 4 cm by 2 cm at (0, 0) and B 3 cm by 2 cm at the offset (cm, y down), with both ends glued to the
/// whole of each (the grid `lo/g1.jsonl`): rows of offset, standard, lines, line.
const WIDE: [((f64, f64), &str, &str, &str); 14] = [
    ((7.0, 0.0), "RL", "RL", "RL"),
    ((-7.0, 0.0), "LR", "LR", "LR"),
    ((0.0, 6.0), "BT", "BT", "BT"),
    ((0.0, -6.0), "TB", "TB", "TB"),
    ((7.0, 3.0), "RL", "RL", "RL"),
    ((5.0, 4.0), "RL", "RL", "RL"),
    ((4.0, 4.0), "BT", "RT", "RL"),
    ((3.0, 5.0), "BT", "RT", "RT"),
    ((2.0, 4.0), "BT", "BL", "RT"),
    ((4.0, 2.0), "RT", "RT", "RL"),
    ((3.5, 2.5), "RT", "RT", "RL"),
    ((-3.0, -5.0), "TB", "LB", "LB"),
    ((6.0, 6.0), "RL", "RL", "RL"),
    ((-4.0, 0.0), "TT", "LR", "LR"),
];

/// A direction of two large parts leaves by the axis of the larger alone, as a short one does (their sum can pass the largest number, and a tolerance
/// worked out from it would be an infinity that takes every such direction for a diagonal); an exact diagonal of large parts still leaves by both.
#[test]
fn a_long_direction_leaves_by_the_axis_of_its_larger_part_alone() {
    assert_eq!(axes_of((1.7e308, 0.2e308)), [Some((1.0, 0.0)), None]);
    assert_eq!(axes_of((-1.0e308, 1.5e308)), [Some((0.0, 1.0)), None]);
    assert_eq!(axes_of((1.7e308, -1.7e308)), [Some((1.0, 0.0)), Some((0.0, -1.0))]);
    assert_eq!(axes_of((1.7, 0.2)), [Some((1.0, 0.0)), None]);
}

/// A box `w` by `h` centimetres whose middle is at (`x`, `y`) centimetres, **y down** as LibreOffice's page is (the measurements' frame), as a target on the engine's page
/// (inches, y up from a page 29.7 cm high).
fn boxed(x: f64, y: f64, w: f64, h: f64) -> Target {
    let page = |px: f64, py: f64| (px / 2.54, (29.7 - py) / 2.54);
    let points = [page(x, y - h / 2.0), page(x + w / 2.0, y), page(x, y + h / 2.0), page(x - w / 2.0, y)];
    let corners = [page(x - w / 2.0, y + h / 2.0), page(x + w / 2.0, y + h / 2.0), page(x + w / 2.0, y - h / 2.0), page(x - w / 2.0, y - h / 2.0)];
    Target::of(points, corners).unwrap()
}

/// A box `w` by `h` centimetres turned `deg` degrees as LibreOffice's `rotate` turns it (counterclockwise as seen), its middle at (`x`, `y`) centimetres, y down.
fn turned(x: f64, y: f64, w: f64, h: f64, deg: f64) -> Target {
    let (s, c) = deg.to_radians().sin_cos();
    let page = |u: f64, v: f64| {
        let (px, py) = (x + u * c + v * s, y - u * s + v * c);
        (px / 2.54, (29.7 - py) / 2.54)
    };
    let points = [page(0.0, -h / 2.0), page(w / 2.0, 0.0), page(0.0, h / 2.0), page(-w / 2.0, 0.0)];
    let corners = [page(-w / 2.0, h / 2.0), page(w / 2.0, h / 2.0), page(w / 2.0, -h / 2.0), page(-w / 2.0, -h / 2.0)];
    Target::of(points, corners).unwrap()
}

/// The side (T, R, B or L, as LibreOffice numbers 0 to 3) of `t` that `p` is.
fn side(t: &Target, p: P) -> char {
    let s = t.spots.iter().find(|s| (s.at.0 - p.0).hypot(s.at.1 - p.1) < 1.0e-9).expect("a spot");
    ['T', 'R', 'B', 'L'][usize::from(s.id)]
}

fn sides(kind: Kind, a: &Target, b: &Target) -> String {
    let (pa, pb) = pair(kind, a, b).unwrap();
    format!("{}{}", side(a, pa), side(b, pb))
}

#[test]
fn the_pick_of_each_kind_is_libreoffices_for_wide_boxes() {
    let a = boxed(0.0, 0.0, 4.0, 2.0);
    for ((dx, dy), standard, lines, line) in WIDE {
        let b = boxed(dx, dy, 3.0, 2.0);
        assert_eq!(sides(Kind::Standard, &a, &b), standard, "standard at ({dx}, {dy})");
        assert_eq!(sides(Kind::Lines, &a, &b), lines, "lines at ({dx}, {dy})");
        assert_eq!(sides(Kind::Line, &a, &b), line, "line at ({dx}, {dy})");
    }
}

/// Tall boxes go up and down where wide ones go across: the route across is longer by the difference of the sizes.
#[test]
fn tall_boxes_go_up_and_down_where_wide_ones_go_across() {
    let a = boxed(0.0, 0.0, 2.0, 4.0);
    assert_eq!(sides(Kind::Standard, &a, &boxed(9.0, -8.0, 2.0, 3.0)), "TB");
    assert_eq!(sides(Kind::Standard, &a, &boxed(3.5, 0.0, 2.0, 3.0)), "RL");
    assert_eq!(sides(Kind::Standard, &a, &boxed(3.0, 0.0, 2.0, 3.0)), "TT", "a gap of 1 cm is less than the 1.02 cm a route across needs");
}

/// The thresholds LibreOffice keeps (`lo/thr`): a gap across of 1.015 cm is too short, 1.02 cm is not; a leg of one bend of 0.505 cm is too short, 0.51 cm is not.
#[test]
fn a_route_leaves_a_shape_by_at_least_0_51_cm() {
    let a = boxed(0.0, 0.0, 4.0, 2.0);
    assert_eq!(sides(Kind::Standard, &a, &boxed(3.5 + 1.015, 6.0, 3.0, 2.0)), "BT");
    assert_eq!(sides(Kind::Standard, &a, &boxed(3.5 + 1.02, 6.0, 3.0, 2.0)), "RL");
    assert_eq!(sides(Kind::Standard, &a, &boxed(2.0 + 0.505, 2.5, 3.0, 2.0)), "BL");
    assert_eq!(sides(Kind::Standard, &a, &boxed(2.0 + 0.51, 2.5, 3.0, 2.0)), "RT");
}

/// Two squares: the routes across and up or down are as long; LibreOffice goes across where the gap across is the wider by more than about a quarter of a centimetre.
#[test]
fn a_tie_goes_across_only_for_a_gap_wider_by_more_than_0_3_cm() {
    let a = boxed(0.0, 0.0, 2.0, 2.0);
    assert_eq!(sides(Kind::Standard, &a, &boxed(8.0, -8.0, 2.0, 2.0)), "TB");
    assert_eq!(sides(Kind::Standard, &a, &boxed(8.5, -8.0, 2.0, 2.0)), "RL");
    assert_eq!(sides(Kind::Standard, &a, &boxed(-6.5, -6.0, 2.0, 2.0)), "LR");
    assert_eq!(sides(Kind::Standard, &a, &boxed(-6.0, -6.0, 2.0, 2.0)), "TB");
}

/// A box turned 30 and 45 degrees (`lo/kinds`): its points are the middles of its turned sides, each leaving along the nearest page axis (at 45 degrees, either).
#[test]
fn a_turned_box_leaves_by_the_page_axis_nearest_each_side() {
    let b = |dx: f64, dy: f64| boxed(dx, dy, 3.0, 2.0);
    let t30 = turned(0.0, 0.0, 4.0, 2.0, 30.0);
    for ((dx, dy), want) in
        [((7.0, 0.0), "RL"), ((0.0, 6.0), "BT"), ((5.0, 4.0), "BT"), ((-5.0, -4.0), "TB"), ((2.0, 5.0), "BT"), ((6.0, -2.0), "RL")]
    {
        assert_eq!(sides(Kind::Standard, &t30, &b(dx, dy)), want, "30 degrees, ({dx}, {dy})");
    }
    let t45 = turned(0.0, 0.0, 4.0, 2.0, 45.0);
    for ((dx, dy), want) in
        [((7.0, 0.0), "RL"), ((0.0, 6.0), "BT"), ((5.0, 4.0), "BL"), ((4.0, 4.0), "BL"), ((-5.0, -4.0), "TR"), ((6.0, -2.0), "RL")]
    {
        assert_eq!(sides(Kind::Standard, &t45, &b(dx, dy)), want, "45 degrees, ({dx}, {dy})");
    }
}

/// One end glued to the whole of A and the other free at the offset (`lo/in1`, the `free` set): a standard connector takes the nearest point the free end lies 0.51 cm
/// beyond, a straight one the nearest point.
#[test]
fn with_the_other_end_free() {
    let a = boxed(0.0, 0.0, 4.0, 2.0);
    let at = |dx: f64, dy: f64| Other::Free((dx / 2.54, (29.7 - dy) / 2.54));
    let side_of = |kind: Kind, dx: f64, dy: f64| side(&a, toward(kind, &a, at(dx, dy)).unwrap());
    assert_eq!(side_of(Kind::Standard, 3.0, 5.0), 'R');
    assert_eq!(side_of(Kind::Standard, 2.0, 4.0), 'B', "the free end is not beyond the right side");
    assert_eq!(side_of(Kind::Line, 2.0, 4.0), 'R');
    assert_eq!(side_of(Kind::Lines, 2.0, 4.0), 'B');
    assert_eq!(side_of(Kind::Standard, -1.0, -6.0), 'T');
}

/// Hostile numbers make no target, and a target with nothing to go to gives no place.
#[test]
fn numbers_that_are_not_numbers_make_no_target() {
    let p = (0.0, 0.0);
    assert!(Target::of([(f64::NAN, 0.0), p, p, p], [p; 4]).is_none());
    assert!(Target::of([p, p, p, p], [p; 4]).is_none(), "four points at one place have no ways out");
    let empty = Target { lo: p, hi: p, spots: Vec::new() };
    assert!(pair(Kind::Standard, &empty, &boxed(0.0, 0.0, 1.0, 1.0)).is_none());
    assert!(toward(Kind::Line, &empty, Other::Free(p)).is_none());
}
