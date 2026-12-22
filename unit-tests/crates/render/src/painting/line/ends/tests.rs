use kurbo::Shape as _;

use super::*;

// ---- The boxes of the marks. ----

/// The base of each size class in points, typed from the table, with class 6 at the 18 (twice class 5's 9).
const POINTS: [f64; 7] = [1.44, 1.8, 2.52, 3.24, 3.96, 9.0, 18.0];

/// Number, then from the vertex back along the line, in `S`: where the mark starts (negative past the vertex), its reach, its spread, how far
/// the shaft stops, and whether the rearmost closed part is solid (an opaque line then overlaps it by the tenth). Typed
/// table; the numbers it does not measure (8, 18, 19, 31, 32, 34 to 38, 40, 44, 45) from the rule: a head of a kind no number measures
/// takes 4's box, so 8 does and 19 takes 8's; 18 takes 6's, 40 takes 39's, 34 and 38 take 22's diamond behind a disc of 1.5, a disc takes 1.5
/// along, a crossbar 1.5 long when it leads the mark and 0.75 behind a part, and a group's reach is the sum of its parts.
#[rustfmt::skip]
const BOXES: [(i64, f64, f64, f64, f64, bool); 45] = [
    (1, 0.0, 1.0, 2.00, 0.0, false), (2, 0.0, 1.0, 2.00, 1.0, true), (3, 0.0, 2.0, 2.00, 0.0, false), (4, 0.0, 2.0, 2.00, 2.0, true),
    (5, 0.0, 2.0, 1.99, 1.75, true), (6, 0.0, 2.25, 2.02, 2.25, true), (7, 0.08, 1.84, 1.92, 0.0, false), (8, 0.0, 2.0, 2.00, 1.5, true),
    (9, -1.0, 1.0, 2.00, 0.0, false), (10, -0.75, 0.75, 1.5, 0.75, true), (11, -0.75, 0.75, 1.5, 0.75, true), (12, 0.0, 3.0, 2.00, 0.0, false),
    (13, 0.0, 3.0, 2.00, 3.0, true), (14, 0.0, 3.0, 2.00, 3.0, false), (15, 0.0, 1.0, 2.00, 1.0, false), (16, 0.0, 2.0, 2.00, 2.0, false),
    (17, 0.0, 2.0, 2.00, 1.75, false), (18, 0.0, 2.25, 2.02, 2.25, false), (19, 0.0, 2.0, 2.00, 1.5, false), (20, -0.75, 0.75, 1.5, 0.75, false),
    (21, -0.75, 0.75, 1.5, 0.75, false), (22, 0.0, 4.5, 2.24, 4.5, false), (23, 1.5, 2.5, 2.00, 0.0, false), (24, 1.5, 1.5, 1.5, 0.0, false),
    (25, 1.5, 2.25, 1.5, 0.0, false), (26, 1.5, 3.0, 1.5, 0.0, false), (27, 0.0, 1.5, 1.5, 0.0, false), (28, 0.0, 2.0, 1.5, 0.0, false),
    (29, 0.0, 3.0, 1.5, 3.0, false), (30, 0.0, 3.0, 1.5, 3.0, false), (31, 0.0, 2.25, 1.5, 1.5, false), (32, 0.0, 3.0, 1.5, 1.5, false),
    (33, 0.0, 3.75, 1.5, 1.5, false), (34, 0.0, 6.0, 2.24, 6.0, false), (35, 0.0, 2.25, 1.5, 1.5, true), (36, 0.0, 3.0, 1.5, 1.5, true),
    (37, 0.0, 3.75, 1.5, 1.5, true), (38, 0.0, 6.0, 2.24, 6.0, false), (39, 0.0, 4.0, 2.00, 4.0, true), (40, 0.0, 4.0, 2.00, 4.0, false),
    (41, 0.0, 1.5, 1.5, 1.5, false), (42, -0.75, 0.75, 1.5, 0.75, true), (43, 0.0, 4.0, 2.00, 0.0, false), (44, 0.0, 2.75, 2.00, 0.0, false),
    (45, 0.0, 4.75, 2.00, 0.0, false),
];

fn path(build: impl FnOnce(&mut BezPath)) -> BezPath {
    let mut p = BezPath::new();
    build(&mut p);
    p
}

fn open(p: &BezPath) -> OpenEnds {
    match classify(&subpaths(p).remove(0)) {
        Course::Open(open) => open,
        Course::Closed => panic!("closed"),
        Course::Directionless => panic!("directionless"),
    }
}

fn near(v: Vec2, x: f64, y: f64) -> bool {
    (v.x - x).abs() < 1.0e-9 && (v.y - y).abs() < 1.0e-9
}

#[test]
fn the_walk_in_from_each_end_skips_segments_with_no_length() {
    // (0, 0) to (3, 0), the last vertex repeated twice and the first once: the tips stay on the vertices, and the directions are the real
    // segment's, pointing back along the path from each tip.
    let p = path(|p| {
        p.move_to((0.0, 0.0));
        p.line_to((0.0, 0.0));
        p.line_to((3.0, 0.0));
        p.line_to((3.0, 0.0));
        p.line_to((3.0, 0.0));
    });
    let ends = open(&p);
    assert_eq!((ends.begin, ends.end), (Point::new(0.0, 0.0), Point::new(3.0, 0.0)));
    assert!(near(ends.begin_back, 1.0, 0.0) && near(ends.end_back, -1.0, 0.0), "{:?} {:?}", ends.begin_back, ends.end_back);
}

#[test]
fn a_curve_before_a_repeated_vertex_gives_its_own_end_tangent() {
    // A cubic arriving at (3, 1) travelling along +x, then a LineTo onto (3, 1): the direction at the end is the cubic's.
    let p = path(|p| {
        p.move_to((0.0, 0.0));
        p.curve_to((0.0, 1.0), (2.0, 1.0), (3.0, 1.0));
        p.line_to((3.0, 1.0));
    });
    let ends = open(&p);
    assert!(near(ends.end_back, -1.0, 0.0) && near(ends.begin_back, 0.0, 1.0), "{:?} {:?}", ends.begin_back, ends.end_back);
}

#[test]
fn a_path_of_segments_with_no_length_has_no_direction_and_a_closed_one_is_closed_whatever_repeats() {
    let dot = path(|p| {
        p.move_to((1.0, 1.0));
        p.line_to((1.0, 1.0));
        p.line_to((1.0, 1.0));
    });
    assert!(matches!(classify(&subpaths(&dot).remove(0)), Course::Directionless));
    let square = path(|p| {
        p.move_to((0.0, 0.0));
        p.line_to((1.0, 0.0));
        p.line_to((1.0, 0.0));
        p.line_to((1.0, 1.0));
        p.line_to((0.0, 0.0));
        p.line_to((0.0, 0.0));
    });
    assert!(matches!(classify(&subpaths(&square).remove(0)), Course::Closed));
}

#[test]
fn the_walk_over_a_million_segments_with_no_length_is_linear_and_finds_the_real_one() {
    // Hostile: a path of a million repeated vertices with one real segment in the middle. The walk is linear and allocates nothing.
    let p = path(|p| {
        p.move_to((0.0, 0.0));
        for _ in 0..500_000 {
            p.line_to((0.0, 0.0));
        }
        p.line_to((2.0, 0.0));
        for _ in 0..500_000 {
            p.line_to((2.0, 0.0));
        }
    });
    // Counted, not timed: the walk asks about each segment at most once in all (from the start until a real segment, from the end until
    // one), 1,000,002 asks for the 1,000,001 segments. A walk that began again at each step would be the square of that.
    let segments = subpaths(&p).remove(0).len();
    crate::tally::reset_tangents();
    let ends = open(&p);
    assert!(near(ends.begin_back, 1.0, 0.0) && near(ends.end_back, -1.0, 0.0));
    let asked = crate::tally::tangents();
    assert!((segments..=segments + 2).contains(&asked), "{asked} segments asked about, of {segments}");
}

/// The line of the tests: 10 inches along x. Its two vertices are (0, 0), where a mark's back runs toward +x, and (10, 0), toward -x.
fn straight() -> BezPath {
    path(|p| {
        p.move_to((0.0, 0.0));
        p.line_to((10.0, 0.0));
    })
}

/// The marks of `number` on one end of the straight line, in paper inches.
fn marked(number: i64, at_begin: bool, size: i64, weight: f64, see_through: bool) -> Ends {
    let (begin, end) = if at_begin { (number, 0) } else { (0, number) };
    let request = Request { begin, end, begin_size: size, end_size: size, weight, see_through, begin_custom: None, end_custom: None };
    plan(&straight(), &request).ends.expect("a mark is drawn")
}

/// A point of a mark as (distance back from its vertex, across), in `S`.
fn in_s(p: Point, at_begin: bool, s: f64) -> (f64, f64) {
    let back = if at_begin { p.x } else { 10.0 - p.x };
    (back / s, (if at_begin { p.y } else { -p.y }) / s)
}

fn drawn_box(ends: &Ends) -> kurbo::Rect {
    [&ends.fill, &ends.strokes].iter().filter(|p| !p.elements().is_empty()).map(|p| p.bounding_box()).reduce(|a, b| a.union(b)).expect("ink")
}

/// Where a mark lies, from the geometry the renderer made: (start, reach, spread, how far the shaft stops), in `S`.
fn measure(ends: &Ends, at_begin: bool, s: f64) -> (f64, f64, f64, f64) {
    let (ink, shaft) = (drawn_box(ends), ends.shaft.bounding_box());
    let (start, reach, stop) =
        if at_begin { (ink.x0 / s, ink.x1 / s, shaft.x0 / s) } else { ((10.0 - ink.x1) / s, (10.0 - ink.x0) / s, (10.0 - shaft.x1) / s) };
    (start, reach, (ink.y1 - ink.y0) / s, stop)
}

fn close(a: (f64, f64, f64, f64), b: (f64, f64, f64, f64)) -> bool {
    [(a.0, b.0), (a.1, b.1), (a.2, b.2), (a.3, b.3)].iter().all(|(x, y)| (x - y).abs() < 2.0e-3)
}

/// Every vertex of a path as (back, across) in `S`, sorted, so that two polygons compare whatever vertex they start at.
fn vertices(path: &BezPath, at_begin: bool, s: f64) -> Vec<(f64, f64)> {
    let mut out: Vec<(f64, f64)> = path
        .elements()
        .iter()
        .filter_map(|el| match *el {
            PathEl::MoveTo(p) | PathEl::LineTo(p) => Some(in_s(p, at_begin, s)),
            _ => None,
        })
        .map(|(a, b)| ((a * 1.0e6).round() / 1.0e6, (b * 1.0e6).round() / 1.0e6))
        .collect();
    out.sort_by(|a, b| a.partial_cmp(b).expect("finite"));
    out
}

/// Where the crossbars of a mark lie, in `S` back from the vertex: the strokes of two points across the line, as long as 1.5.
fn crossbars(ends: &Ends, s: f64) -> Vec<f64> {
    let mut found = Vec::new();
    let mut pen = None;
    let mut start = None;
    for el in ends.strokes.elements() {
        match *el {
            PathEl::MoveTo(p) => (pen, start) = (Some(p), Some(p)),
            PathEl::LineTo(q) => {
                if let (Some(p), Some(first)) = (pen, start) {
                    // A bar is a subpath of exactly these two points.
                    if p == first && (p.x - q.x).abs() < 1.0e-12 && ((p.y - q.y).abs() / s - 1.5).abs() < 1.0e-9 {
                        found.push(((10.0 - p.x) / s * 1.0e6).round() / 1.0e6);
                    }
                }
                pen = Some(q);
                start = None;
            }
            _ => (pen, start) = (None, None),
        }
    }
    found.sort_by(|a, b| a.partial_cmp(b).expect("finite"));
    found
}

#[test]
fn every_line_end_fills_its_box_and_stops_the_shaft_where_the_rules_say_at_two_classes_and_two_weights() {
    // Both ends, classes 2 and 6 (6 at the 18 points), weights 0.01 and 0.05 inch, an opaque line and a
    // see-through one: the box is measured on what `plan` drew, against numbers typed from the spec.
    let mut wrong = Vec::new();
    for (number, front, reach, spread, stop, solid_back) in BOXES {
        for at_begin in [false, true] {
            for size in [2_i64, 6] {
                for weight in [0.01, 0.05] {
                    for see_through in [false, true] {
                        let s = POINTS[usize::try_from(size).expect("a small class")] / 72.0 + weight;
                        let got = measure(&marked(number, at_begin, size, weight, see_through), at_begin, s);
                        let overlap = if solid_back && !see_through && stop > 0.0 { 0.1 } else { 0.0 };
                        let want = (front, reach, spread, stop - overlap);
                        if !close(got, want) {
                            wrong.push(format!(
                                "{number} at_begin {at_begin} size {size} weight {weight} see_through {see_through}: got {got:?}, want {want:?}"
                            ));
                        }
                    }
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{} cases wrong, the first:\n{}", wrong.len(), wrong.iter().take(10).cloned().collect::<Vec<_>>().join("\n"));
}

#[test]
fn number_8_is_a_solid_head_with_its_back_hollowed_to_1_5_in_the_box_of_number_4() {
    // 8 is the solid `head(2, 1, 1.5)`: the tip, the two back corners at 2 back and 1 across, and the hollow's apex at 1.5.
    // The box is 4's (2 back, 2 across), and the shaft stops at 1.5, not at 5's 1.75.
    let s = 0.035 + 0.02;
    let ends = marked(8, false, 2, 0.02, false);
    assert!(ends.strokes.elements().is_empty(), "solid: nothing is stroked");
    assert_eq!(vertices(&ends.fill, false, s), vec![(0.0, 0.0), (1.5, 0.0), (2.0, -1.0), (2.0, 1.0)]);
    let four = marked(4, false, 2, 0.02, false);
    let (a, b) = (drawn_box(&ends), drawn_box(&four));
    assert!(
        (a.x0 - b.x0).abs() < 1.0e-9 && (a.x1 - b.x1).abs() < 1.0e-9 && (a.y0 - b.y0).abs() < 1.0e-9 && (a.y1 - b.y1).abs() < 1.0e-9,
        "{a:?} {b:?}"
    );
    // Opaque and solid: the shaft stops 0.1 S inside the apex.
    assert!((10.0 - ends.shaft.bounding_box().x1 - 1.4 * s).abs() < 1.0e-9);
}

#[test]
fn number_19_is_the_same_head_hollow_in_8s_box_which_is_4s() {
    // `ring(head(2, 1, 1.5))`, in 8's box, which is 4's. Hollow: the outline is stroked and nothing is filled, and the shaft stops
    // exactly at 1.5 whatever the line (nothing is overlapped, so nothing shows inside the ring).
    let s = 0.035 + 0.02;
    for see_through in [false, true] {
        let ends = marked(19, false, 2, 0.02, see_through);
        assert!(ends.fill.elements().is_empty(), "hollow: nothing is filled");
        assert_eq!(vertices(&ends.strokes, false, s), vec![(0.0, 0.0), (1.5, 0.0), (2.0, -1.0), (2.0, 1.0)]);
        assert!((10.0 - ends.shaft.bounding_box().x1 - 1.5 * s).abs() < 1.0e-9, "see_through {see_through}");
    }
    let (a, b) = (drawn_box(&marked(19, false, 2, 0.02, false)), drawn_box(&marked(8, false, 2, 0.02, false)));
    assert!((a.x0 - b.x0).abs() < 1.0e-9 && (a.x1 - b.x1).abs() < 1.0e-9 && (a.y0 - b.y0).abs() < 1.0e-9 && (a.y1 - b.y1).abs() < 1.0e-9);
}

#[test]
fn number_18_takes_6s_box_and_40_takes_39s_in_one_paint() {
    let s = 0.035 + 0.02;
    // 18 is 6's head hollow: the bulging back at 2.25 and the spread of 2 times 1.01.
    let eighteen = marked(18, false, 2, 0.02, false);
    assert!(eighteen.fill.elements().is_empty());
    assert_eq!(vertices(&eighteen.strokes, false, s), vec![(0.0, 0.0), (2.0, -1.01), (2.0, 1.01), (2.25, 0.0)]);
    // 40 is 39's two triangles, hollow: both outlined, none filled.
    let forty = marked(40, false, 2, 0.02, false);
    assert!(forty.fill.elements().is_empty());
    assert_eq!(forty.strokes.elements().iter().filter(|e| matches!(e, PathEl::ClosePath)).count(), 2);
}

#[test]
fn a_disc_with_a_hollow_long_diamond_is_a_solid_disc_and_an_outlined_diamond_and_the_shaft_stops_at_the_diamond_exactly() {
    // 38 is a solid `disc(0.75, 0.75)` and `ring(diamond(1.5, 6, 1.12))`. The rearmost part is hollow, so even an opaque line stops at the
    // back, not 0.1 S inside it.
    let s = 0.035 + 0.02;
    let ends = marked(38, false, 2, 0.02, false);
    assert!(!ends.fill.elements().is_empty() && !ends.strokes.elements().is_empty());
    let filled = ends.fill.bounding_box();
    assert!(((10.0 - filled.x1) / s).abs() < 1.0e-3 && ((10.0 - filled.x0) / s - 1.5).abs() < 1.0e-3, "the disc, 0 to 1.5: {filled:?}");
    assert!((10.0 - ends.shaft.bounding_box().x1 - 6.0 * s).abs() < 1.0e-9);
    // 34 is the same mark with a hollow disc: nothing filled.
    assert!(marked(34, false, 2, 0.02, false).fill.elements().is_empty());
}

#[test]
fn the_crossbars_sit_where_the_rule_puts_them() {
    // A bar leading a mark is 1.5 long to its back and lies at 1.5 (24, 25's first, 26's first); one behind a part or another
    // bar is 0.75 long, at the back of the part before it, plus 0.75 (25 at 2.25, 26 at 2.25 and 3, a disc and bars at 2.25, 3 and 3.75, an open
    // head's bar at 2.75, two open heads' at 4.75). 28 keeps its measured 2 and 30 its bar at the middle of its leading box, as R29 draws.
    let want: [(i64, &[f64]); 15] = [
        (24, &[1.5]),
        (25, &[1.5, 2.25]),
        (26, &[1.5, 2.25, 3.0]),
        (28, &[2.0]),
        (30, &[0.75]),
        (31, &[2.25]),
        (32, &[2.25, 3.0]),
        (33, &[2.25, 3.0, 3.75]),
        (35, &[2.25]),
        (36, &[2.25, 3.0]),
        (37, &[2.25, 3.0, 3.75]),
        (44, &[2.75]),
        (45, &[4.75]),
        (27, &[]),
        (43, &[]),
    ];
    let s = 0.035 + 0.02;
    for (number, bars) in want {
        assert_eq!(crossbars(&marked(number, false, 2, 0.02, false), s), bars.to_vec(), "number {number}");
    }
}

#[test]
fn number_7_bends_its_strokes_as_draws_them_and_5_and_6_take_their_measured_spreads() {
    let s = 0.035 + 0.02;
    let seven = marked(7, false, 2, 0.02, false);
    assert_eq!(vertices(&seven.strokes, false, s), vec![(0.08, 0.0), (0.5, -0.48), (0.5, 0.48), (1.84, -0.96), (1.84, 0.96)]);
    assert_eq!(vertices(&marked(5, false, 2, 0.02, false).fill, false, s), vec![(0.0, 0.0), (1.75, 0.0), (2.0, -0.995), (2.0, 0.995)]);
    assert_eq!(vertices(&marked(6, false, 2, 0.02, false).fill, false, s), vec![(0.0, 0.0), (2.0, -1.01), (2.0, 1.01), (2.25, 0.0)]);
}

#[test]
fn closed_parts_are_painted_by_number_solid_ones_filled_and_hollow_ones_stroked() {
    // The Paint column, by part: the pure solids fill only; 35 to 38 fill their disc and stroke what else they have; every other number
    // strokes only (open strokes, outlines of hollow parts).
    let pure_solid = [2, 4, 5, 6, 8, 10, 11, 13, 39, 42];
    let mixed = [35, 36, 37, 38];
    for (number, ..) in BOXES {
        let ends = marked(number, false, 2, 0.02, false);
        let (filled, stroked) = (!ends.fill.elements().is_empty(), !ends.strokes.elements().is_empty());
        let want = if pure_solid.contains(&number) {
            (true, false)
        } else if mixed.contains(&number) {
            (true, true)
        } else {
            (false, true)
        };
        assert_eq!((filled, stroked), want, "number {number}");
    }
}

#[test]
fn a_square_is_four_distinct_corners_a_half_side_of_0_75_from_the_vertex_solid_for_11_and_hollow_for_21() {
    // -0.75 to 0.75, spread 1.5: the box alone would pass a square with two corners on one another, so the corners are checked.
    let s = 0.035 + 0.02;
    let corners = vec![(-0.75, -0.75), (-0.75, 0.75), (0.75, -0.75), (0.75, 0.75)];
    let solid = marked(11, false, 2, 0.02, false);
    assert!(solid.strokes.elements().is_empty());
    assert_eq!(vertices(&solid.fill, false, s), corners);
    let hollow = marked(21, false, 2, 0.02, false);
    assert!(hollow.fill.elements().is_empty());
    assert_eq!(vertices(&hollow.strokes, false, s), corners);
}

#[test]
fn a_forms_back_is_how_far_it_reaches_and_the_rearmost_closed_part_decides_the_overlap() {
    // The helpers themselves: a polygon reaches to its farthest vertex, a disc or a square to its centre plus its radius.
    assert_eq!(Form::Poly(vec![(0.0, 0.0), (2.0, 1.0), (1.5, 0.0)]).back(), 2.0);
    assert_eq!(Form::Poly(vec![(-3.0, 0.0), (-1.0, 1.0)]).back(), -1.0);
    assert_eq!(Form::Disc(2.25, 0.75).back(), 3.0);
    assert_eq!(Form::Square(0.5, 0.75).back(), 1.25);
    // The part furthest back decides whether the overlap applies, whatever order the art lists its parts in.
    let made = |pieces: Vec<Piece>| Art { pieces, stop: 3.0 };
    let near = || Form::Poly(vec![(0.0, 0.0), (2.0, 1.0), (2.0, -1.0)]);
    let far = || Form::Disc(2.25, 0.75);
    assert!(!made(vec![solid(near()), ring(far())]).solid_back());
    assert!(!made(vec![ring(far()), solid(near())]).solid_back());
    assert!(made(vec![solid(far()), ring(near())]).solid_back());
    assert!(made(vec![ring(near()), solid(far())]).solid_back());
    // Open pieces have no back to stop at, and a mark with no closed part has no solid back.
    assert!(made(vec![bar(5.0), solid(near())]).solid_back());
    assert!(!made(vec![bar(5.0), open_head(0.0, 3.0)]).solid_back());
    // No mark has two closed parts that end at the same place, so that no tie is left to decide.
    for number in 1..=45 {
        let backs: Vec<f64> = art(number)
            .expect("an art")
            .pieces
            .iter()
            .filter_map(|p| if let Piece::Closed(form, _) = p { Some(form.back()) } else { None })
            .collect();
        for (i, a) in backs.iter().enumerate() {
            assert!(backs.iter().skip(i + 1).all(|b| (a - b).abs() > 1.0e-9), "number {number}: {backs:?}");
        }
    }
}

#[test]
fn the_numbers_no_source_measures_are_the_dashes_of_end_and_43_is_measured() {
    let listed: Vec<i64> = (-2..=300).filter(|n| is_unmeasured(*n)).collect();
    assert_eq!(listed, vec![8, 18, 19, 31, 32, 34, 35, 36, 37, 38, 40, 44, 45]);
}

/// The reach is the length of the box each mark is drawn in, in units of `S`; a number that draws none reaches nowhere.
#[test]
fn a_line_end_reaches_as_far_in_as_its_box_is_long() {
    let s = unit(4, 1.0 / 72.0);
    for (number, long) in [
        (4, 2.0),
        (5, 2.0),
        (16, 2.0),
        (10, 0.75),
        (21, 0.75),
        (22, 4.5),
        (24, 1.5),
        (27, 1.5),
        (39, 4.0),
        (40, 4.0),
        (45, 4.75),
        (0, 0.0),
        (99, 0.0),
    ] {
        assert!((line_end_reach(number, 4, 1.0 / 72.0) - long * s).abs() < 1.0e-12, "{number}");
    }
}

#[test]
fn a_size_class_is_its_base_plus_the_weight_class_6_is_18_points_and_other_numbers_read_as_class_2() {
    // The bases: class 6 is 18 points, twice class 5's, and a number outside 0 to 6 takes class 2's.
    for (class, points) in POINTS.iter().enumerate() {
        let class = i64::try_from(class).expect("small");
        for weight in [0.0, 0.01, 0.5] {
            assert!((unit(class, weight) - (points / 72.0 + weight)).abs() < 1.0e-12, "class {class} weight {weight}");
        }
    }
    assert!((COLOSSAL_BASE * 72.0 - 18.0).abs() < 1.0e-12 && (COLOSSAL_BASE - 2.0 * SIZE_BASE[5]).abs() < 1.0e-12);
    for outside in [-1, 7, 8, 254, i64::MAX, i64::MIN] {
        assert!((unit(outside, 0.02) - (2.52 / 72.0 + 0.02)).abs() < 1.0e-12, "class {outside}");
    }
    // A weight below 0 adds nothing.
    assert!((unit(2, -1.0) - 2.52 / 72.0).abs() < 1.0e-12);
    assert!(size_is_standin(-1) && size_is_standin(7) && size_is_standin(i64::MAX));
    assert!((0..=6).all(|class| !size_is_standin(class)));
}

#[test]
fn a_mark_is_drawn_for_the_numbers_1_to_45_and_for_no_other() {
    assert!((1..=45).all(is_drawn));
    for other in [0, 46, 47, 99, 253, 254, 255, 1000, -1, i64::MAX, i64::MIN] {
        assert!(!is_drawn(other), "{other}");
    }
}

// ---- A cut never goes past a corner. ----

/// The line that runs 3 inches along x and then turns a corner up by `rise`, its two vertices at (0, 0) and (3, `rise`); `at_begin` runs
/// it the other way round, so that the mark is at the other end.
fn bent(rise: f64, at_begin: bool) -> BezPath {
    path(|p| {
        if at_begin {
            p.move_to((3.0, rise));
            p.line_to((3.0, 0.0));
            p.line_to((0.0, 0.0));
        } else {
            p.move_to((0.0, 0.0));
            p.line_to((3.0, 0.0));
            p.line_to((3.0, rise));
        }
    })
}

/// The marks of `number` on `p` at the begin or the end, with no custom end.
fn marked_on(p: &BezPath, number: i64, at_begin: bool, size: i64, weight: f64, see_through: bool) -> Ends {
    let (begin, end) = if at_begin { (number, 0) } else { (0, number) };
    let request = Request { begin, end, begin_size: size, end_size: size, weight, see_through, begin_custom: None, end_custom: None };
    plan(p, &request).ends.expect("a mark is drawn")
}

/// The length of a path's pieces, in paper inches.
fn length(p: &BezPath) -> f64 {
    subpaths(p).iter().flatten().map(|seg| seg.arclen(1.0e-9)).sum()
}

/// A path of `steps` pieces, each `step` inches long, the direction turning by `turn` degrees at every joint.
fn stepped(steps: usize, step: f64, turn: f64) -> BezPath {
    path(|p| {
        p.move_to((0.0, 0.0));
        let (mut at, mut heading) = (Point::ZERO, 0.0);
        for _ in 0..steps {
            heading += turn.to_radians();
            at += Vec2::from_angle(heading) * step;
            p.line_to(at);
        }
    })
}

#[test]
fn a_solid_head_on_an_opaque_line_keeps_the_shaft_whole_when_the_cut_passes_a_corner() {
    // (0, 0) to (3, 0) to (3, 0.1), end 4 at class 5 and weight 0.025: the head is 0.3 inch long and the cut 0.285, longer than the last
    // piece. The solid head covers the corner, so the shaft is not cut at this end: it keeps the whole level piece and runs on to the
    // vertex. The same with a last piece 0.02 long, and both again with the head at the beginning.
    for rise in [0.1, 0.02] {
        for at_begin in [false, true] {
            let ends = marked_on(&bent(rise, at_begin), 4, at_begin, 5, 0.025, false);
            let got = length(&ends.shaft);
            assert!((got - (3.0 + rise)).abs() < 1.0e-9, "rise {rise} at_begin {at_begin}: shaft {got}");
        }
    }
}

#[test]
fn a_hollow_head_a_see_through_line_and_a_custom_end_stop_the_shaft_at_the_corner() {
    // The same line: a hollow head (19), a see-through line under 4 and a custom end all show the corner, so the shaft ends there: the
    // level piece whole and the last piece gone.
    for rise in [0.1, 0.02] {
        for at_begin in [false, true] {
            let p = bent(rise, at_begin);
            let hollow = marked_on(&p, 19, at_begin, 5, 0.025, false);
            assert!((length(&hollow.shaft) - 3.0).abs() < 1.0e-9, "hollow, rise {rise} at_begin {at_begin}");
            let clear = marked_on(&p, 4, at_begin, 5, 0.025, true);
            assert!((length(&clear.shaft) - 3.0).abs() < 1.0e-9, "see-through, rise {rise} at_begin {at_begin}");
            let custom = CustomEnd { fill: BezPath::new(), strokes: BezPath::new(), parts: Vec::new(), upright: false, trim: 0.285 };
            let request = Request {
                begin: 0,
                end: 0,
                begin_size: 5,
                end_size: 5,
                weight: 0.025,
                see_through: false,
                begin_custom: at_begin.then(|| custom.clone()),
                end_custom: (!at_begin).then_some(custom),
            };
            let custom = plan(&p, &request).ends.expect("a custom end is placed");
            assert!((length(&custom.shaft) - 3.0).abs() < 1.0e-9, "custom, rise {rise} at_begin {at_begin}");
        }
    }
}

#[test]
fn a_curve_made_of_five_degree_steps_is_cut_as_before() {
    // 36 pieces of 0.1 inch, each turned by 5 degrees: no joint turns by more than 15, so the cut is measured along the path as before,
    // 0.285 inch from the vertex, and a path shorter than the cut is left with nothing.
    let ends = marked_on(&stepped(36, 0.1, 5.0), 4, false, 5, 0.025, false);
    let got = length(&ends.shaft);
    assert!((got - (3.6 - 0.285)).abs() < 1.0e-6, "shaft {got}");
    let short = marked_on(&stepped(2, 0.1, 5.0), 4, false, 5, 0.025, false);
    assert!(short.shaft.elements().is_empty(), "a cut past the other end leaves nothing");
}
