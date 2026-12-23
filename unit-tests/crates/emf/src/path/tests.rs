use super::*;

fn steps(path: &BezPath) -> Vec<Step> {
    let mut v = Vec::new();
    assert!(walk(path.iter(), Affine::IDENTITY, &mut |s| v.push(s)));
    v
}

#[test]
fn a_lone_start_is_left_out_and_a_close_then_a_line_starts_again() {
    let mut p = BezPath::new();
    p.move_to((1.0, 1.0));
    p.move_to((2.0, 2.0));
    p.line_to((3.0, 2.0));
    p.close_path();
    p.line_to((2.0, 5.0));
    p.move_to((9.0, 9.0));
    p.close_path();
    assert_eq!(
        steps(&p),
        vec![Step::Start([2, 2]), Step::Line([3, 2]), Step::Close, Step::Start([2, 2]), Step::Line([2, 5])],
        "the first start and the last figure have no segment"
    );
}

#[test]
fn a_quadratic_is_raised_to_a_cubic_and_halves_round_away_from_zero() {
    let mut p = BezPath::new();
    p.move_to((144.0, 1296.0));
    p.quad_to((720.0, 144.0), (1296.0, 1296.0));
    p.line_to((-2.5, 2.5));
    assert_eq!(steps(&p), vec![Step::Start([144, 1296]), Step::Cubic([528, 528], [912, 528], [1296, 1296]), Step::Line([-3, 3])]);
}

#[test]
fn floats_are_pixels_with_their_types_and_the_close_flag() {
    // The rectangle: four points, the last closing the figure.
    let mut p = BezPath::new();
    p.move_to((360.0, 1080.0));
    p.line_to((2520.0, 1080.0));
    p.line_to((2520.0, 360.0));
    p.line_to((360.0, 360.0));
    p.close_path();
    let f = floats(p.iter(), Affine::IDENTITY, Unit::Px).unwrap();
    assert_eq!(f.pts, vec![[24.0, 72.0], [168.0, 72.0], [168.0, 24.0], [24.0, 24.0]]);
    assert_eq!(f.types, vec![0x00, 0x01, 0x01, 0x81]);
    // A last line back to the start is left out: the close draws it.
    p.truncate(4);
    p.line_to((360.0, 1080.0));
    p.close_path();
    assert_eq!(floats(p.iter(), Affine::IDENTITY, Unit::Px).unwrap(), f);
    // A quadratic is raised to its cubic; a lone start and a figure of a line back to itself closed draw nothing.
    let mut q = BezPath::new();
    q.move_to((0.0, 0.0));
    q.move_to((144.0, 1296.0));
    q.quad_to((720.0, 144.0), (1296.0, 1296.0));
    q.move_to((15.0, 15.0));
    q.line_to((15.0, 15.0));
    q.close_path();
    let g = floats(q.iter(), Affine::IDENTITY, Unit::Px).unwrap();
    assert_eq!(g.pts, vec![[9.6, 86.4], [35.2, 35.2], [60.8, 35.2], [86.4, 86.4]]);
    assert_eq!(g.types, vec![0x00, 0x03, 0x03, 0x03]);
    // Out of range, as the plan leaves it out.
    let mut r = BezPath::new();
    r.move_to((0.0, 0.0));
    r.line_to((2.0e9, 0.0));
    assert_eq!(floats(r.iter(), Affine::IDENTITY, Unit::Px), None);
}

#[test]
fn convex_polygons_are_one_figure_of_lines_turning_one_way_once() {
    let poly = |pts: &[(f64, f64)], close: bool| {
        let mut p = BezPath::new();
        for (i, q) in pts.iter().enumerate() {
            if i == 0 { p.move_to(*q) } else { p.line_to(*q) }
        }
        if close {
            p.close_path();
        }
        p
    };
    let id = Affine::IDENTITY;
    assert!(convex(&poly(&[(0.0, 0.0), (4.0, 0.0), (4.0, 2.0), (0.0, 2.0)], true), id), "a rectangle");
    assert!(convex(&poly(&[(0.0, 0.0), (4.0, 0.0), (2.0, 3.0), (0.0, 0.0)], true), id), "a triangle closed by a last line");
    assert!(convex(&poly(&[(0.0, 0.0), (2.0, 0.0), (4.0, 0.0), (4.0, 2.0)], false), id), "points on a side count");
    assert!(!convex(&poly(&[(0.0, 0.0), (4.0, 0.0), (1.0, 1.0), (0.0, 4.0)], true), id), "a dent");
    // A five-pointed star: turns one way, twice around.
    let star: Vec<(f64, f64)> = (0..5)
        .map(|i| {
            let a = f64::from(i * 2) * std::f64::consts::TAU / 5.0;
            (a.cos(), a.sin())
        })
        .collect();
    assert!(!convex(&poly(&star, true), id), "a star");
    let mut two = poly(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0)], true);
    two.move_to((5.0, 5.0));
    two.line_to((6.0, 5.0));
    two.line_to((6.0, 6.0));
    assert!(!convex(&two, id), "two figures");
    let mut curve = BezPath::new();
    curve.move_to((0.0, 0.0));
    curve.quad_to((1.0, 1.0), (2.0, 0.0));
    assert!(!convex(&curve, id), "a curve");
    assert!(convex(&poly(&[(0.0, 0.0), (1.0, 1.0), (2.0, 2.0)], true), id), "on one line: fills nothing");
}

#[test]
fn repeated_and_collinear_points_are_dropped_round_the_figure() {
    // A rectangle with a repeated point, a point on a side, a spike, and its start on a side.
    let f = [[5, 0], [10, 0], [10, 0], [10, 5], [10, 8], [12, 8], [10, 8], [10, 10], [0, 10], [0, 0], [3, 0]];
    assert_eq!(reduced(&f), vec![[10, 0], [10, 10], [0, 10], [0, 0]]);
    assert_eq!(reduced(&[[0, 0], [5, 5], [9, 9]]), Vec::<[i32; 2]>::new(), "on one line: nothing");
    assert_eq!(reduced(&[[0, 0], [5, 5], [0, 0]]), Vec::<[i32; 2]>::new());
    assert_eq!(reduced(&[[0, 0], [4, 0], [4, 4], [0, 0]]), vec![[0, 0], [4, 0], [4, 4]], "the start repeated at the end");
}

#[test]
fn fixed_bytes_start_at_the_least_point_wind_the_largest_clockwise_and_sort_by_first_points() {
    // The outline as a stroker might give it: the hole first, wound clockwise, the outer edge counterclockwise from another corner.
    let hole = vec![[2510, 1070], [370, 1070], [370, 370], [2510, 370]];
    let outer = vec![[2530, 1090], [2530, 350], [350, 350], [350, 1090]];
    let got = fixed(vec![hole, outer]);
    assert_eq!(got, vec![vec![[350, 350], [2530, 350], [2530, 1090], [350, 1090]], vec![[370, 370], [370, 1070], [2510, 1070], [2510, 370]]]);
    assert!(area2(&got[0]) > 0 && area2(&got[1]) < 0);
    // Already clockwise: left as it is.
    assert_eq!(fixed(got.clone()), got);
    // Two figures with the same first point go by their points.
    let a = vec![[0, 0], [4, 0], [4, 4]];
    let b = vec![[0, 0], [2, 0], [2, -0], [0, 2]];
    let got = fixed(vec![a.clone(), b]);
    assert_eq!(got[0], vec![[0, 0], [2, 0], [0, 2]]);
    assert_eq!(got[1], a);
}

#[test]
#[expect(clippy::cast_precision_loss, reason = "the test's polygon area is far below 2^53")]
fn an_outline_is_flattened_rounded_and_capped() {
    let mut p = BezPath::new();
    p.move_to((0.4, 0.4));
    p.line_to((10.4, 0.4));
    p.line_to((10.4, 10.6));
    p.line_to((0.4, 10.6));
    p.close_path();
    assert_eq!(outline(&p, 0.25, 100), Outline::Figures(vec![vec![[0, 0], [10, 0], [10, 11], [0, 11]]]));
    assert_eq!(outline(&p, 0.25, 3), Outline::TooMany);
    let mut far = BezPath::new();
    far.move_to((0.0, 0.0));
    far.line_to((2.0e9, 0.0));
    far.line_to((0.0, 5.0));
    far.close_path();
    assert_eq!(outline(&far, 0.25, 100), Outline::OutOfRange);
    // A circle of radius 10 within a quarter of a twip: an inscribed polygon of about 14 sides, rounded to whole twips, its area within
    // 5 % of the disc's (the 14-gon's own is 3.3 % less).
    let c = kurbo::Circle::new((50.0, 50.0), 10.0);
    let Outline::Figures(f) = outline(&kurbo::Shape::to_path(&c, 0.01), 0.25, 1_000) else { panic!("figures") };
    let area = area2(&f[0]) as f64 / 2.0;
    assert!((area.abs() - std::f64::consts::PI * 100.0).abs() < 0.05 * std::f64::consts::PI * 100.0, "{area}");
    assert!(area > 0.0, "clockwise");
}

#[test]
fn flattening_stops_at_the_cap_and_not_after_the_last_curve() {
    // A hundred large circles: some 140 points each, 14,000 in all.
    let mut many = BezPath::new();
    for n in 0..100 {
        let circle = kurbo::Circle::new((f64::from(n) * 3_000.0, 0.0), 1_000.0);
        many.extend(kurbo::Shape::to_path(&circle, 0.1));
    }
    let (whole, all) = flattened(&many, 0.25, u64::MAX);
    assert!(matches!(whole, Outline::Figures(_)));
    assert!(all > 5_000, "{all}");
    let (cut, steps) = flattened(&many, 0.25, 3);
    assert_eq!(cut, Outline::TooMany);
    assert!(steps < 100, "no more than the curve under way: {steps} of {all}");
    // The same for a point out of range: nothing after it is flattened.
    let mut far = BezPath::new();
    far.move_to((2.0e9, 0.0));
    far.extend(many);
    let (out, steps) = flattened(&far, 0.25, u64::MAX);
    assert_eq!(out, Outline::OutOfRange);
    assert!(steps < 100, "{steps}");
}

#[test]
fn a_path_out_of_range_is_left_out() {
    let mut p = BezPath::new();
    p.move_to((0.0, 0.0));
    p.line_to((2.0e9, 0.0));
    assert_eq!(plan(p.iter(), Affine::IDENTITY), None);
    let mut q = BezPath::new();
    q.move_to((0.0, f64::NAN));
    q.line_to((1.0, 0.0));
    assert_eq!(plan(q.iter(), Affine::IDENTITY), None);
}

fn line_of(points: &[(f64, f64)]) -> BezPath {
    let mut p = BezPath::new();
    for (i, q) in points.iter().enumerate() {
        if i == 0 { p.move_to(*q) } else { p.line_to(*q) }
    }
    p
}

fn seen(path: &BezPath) -> Option<Vec<PathEl>> {
    dots_seen(path.elements(), Affine::IDENTITY, 2.0)
}

#[test]
fn a_dot_is_a_line_of_the_least_length_about_its_middle_and_along_its_direction() {
    let ends = |a, b| Some(vec![PathEl::MoveTo(Point::from(a)), PathEl::LineTo(Point::from(b))]);
    assert_eq!(seen(&line_of(&[(10.0, 10.0), (10.25, 10.0)])), ends((9.125, 10.0), (11.125, 10.0)));
    assert_eq!(seen(&line_of(&[(10.0, 10.25), (10.0, 10.0)])), ends((10.0, 11.125), (10.0, 9.125)));
    let mut curve = BezPath::new();
    curve.move_to((10.0, 10.0));
    curve.quad_to((10.25, 10.0), (10.25, 10.0));
    assert_eq!(seen(&curve), ends((9.125, 10.0), (11.125, 10.0)));
}

#[test]
fn a_figure_of_no_length_a_closed_one_and_one_of_two_points_stay_as_they_are() {
    assert_eq!(seen(&line_of(&[(10.0, 10.0), (10.0, 10.0)])), None);
    assert_eq!(seen(&line_of(&[(10.0, 10.0), (11.0, 10.0)])), None);
    let mut closed = line_of(&[(10.0, 10.0), (10.25, 10.0)]);
    closed.close_path();
    assert_eq!(seen(&closed), None);
    assert_eq!(seen(&BezPath::new()), None);
}

#[test]
fn a_dot_among_long_figures_and_after_a_close_is_stretched_alone() {
    let mut p = line_of(&[(0.0, 0.0), (10.0, 0.0)]);
    p.extend(line_of(&[(20.0, 20.0), (20.25, 20.0)]));
    p.extend(line_of(&[(30.0, 30.0), (40.0, 30.0)]));
    p.close_path();
    p.line_to((30.25, 30.0));
    let pts: Vec<(f64, f64)> = seen(&p).unwrap().iter().filter_map(|el| el.end_point()).map(Point::into).collect();
    assert_eq!(pts, [(0.0, 0.0), (10.0, 0.0), (19.125, 20.0), (21.125, 20.0), (30.0, 30.0), (40.0, 30.0), (29.125, 30.0), (31.125, 30.0)]);
}

#[test]
fn flat_caps_keep_a_dot_and_square_and_round_caps_lengthen_it() {
    let dot = line_of(&[(10.0, 10.0), (10.25, 10.0)]);
    assert_eq!(capped_dots(dot.clone(), Cap::Butt, 2.0), dot);
    for cap in [Cap::Square, Cap::Round] {
        assert_eq!(capped_dots(dot.clone(), cap, 2.0), line_of(&[(9.125, 10.0), (11.125, 10.0)]));
    }
}
