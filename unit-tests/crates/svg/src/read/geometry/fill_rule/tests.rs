use super::*;
use crate::read::geometry::{Segments, path_data};
use kurbo::flatten;
use proptest::prelude::*;

const SAMPLES: &[&str] = &[
    "M0 0 L10 0 10 10 Z",
    "M0 0 A5 5 0 0 1 10 0",
    "M0 0 A1e9 1e-4 45 1 1 1e8 1",
    "m1 1 c1 1 2 2 3 3 s1 1 2 2 q1 1 2 2 t3 3",
    "M0 0 H10 V10 H0 Z M2 2 H8 V8 H2 Z",
    "M0 0 a0 0 0 0 0 0 0",
    "M0 0 L50 0 L50 10",
    "M10 10 L90 10 L90 50 Z",
    "M0 0 H100 V100 H0 Z M25 25 V75 H75 V25 Z M200 0 L300 0",
    "M0 0 A5 5 0 0 1 10 10 Z",
    "M0 0 H100 V100 H0 Z M20 20 H80 V80 H20 Z",
    "M0 0 L100 0 L100 20 Z",
    "M0 0 H10 V10 H0 Z M2 2 H8 V8 H2 Z",
    "M0 0 h20 v20 h-20 z M5 5 v10 h10 v-10 z",
    "M0 0 L5 50 L10 0 ",
    "m10 10 h20 v20 h-20 z m40 0 q10 -20 20 0 t20 0 c0 10 10 10 10 0 s10 -10 10 0",
    "M5 5 L10 5 Z L5 10",
    "M0 0 A50 50 0 0 1 100 0",
    "M0 0 A50 50 0 0 0 100 0",
    "M50 0 A50 50 0 1 1 0 50",
    "M0 0 A1 1 0 0 1 100 0",
    "M0 0 A40 10 90 1 1 0 0.001",
    "M0 0 A0 50 0 0 1 100 0",
    "M100 100 L200 130 L100 160",
    "M200 130 L100 160 L100 100",
    "M200 130 L100 160 L100 100 Z",
    "M100 100 C100 100 200 130 200 130 L100 160",
    "M100 100 L200 130 L200 130 L100 160",
    "M50 50 L100 65 L50 80",
    "M100 100 L200 105 L100 110",
    "M100 100 L150 100 L200 100",
    "M100 100 L200 200 L110 100",
    "M0 0 L400 400 L0 400 L400 0 Z",
    "M0 0 L1 1 L0 1 L1 0 Z",
    "M0 0 L400 0 M400 400 L0 400 Z",
    "M0 0 H400 V400 H0 Z",
    "M400 0 L400 400 L0 400 L0 0 L400 0",
    "M0 0 V1 H1 V0 z",
    "M0 0 l1 1 l1 -1 z",
    "M0 0 L100 0",
    "M0 0 L200 130 L100 160",
];

#[derive(Clone, Debug)]
enum Step {
    Line(f64, f64),
    Quad(f64, f64, f64, f64),
    Cubic(f64, f64, f64, f64, f64, f64),
}

#[derive(Clone, Copy)]
struct Line {
    from: Point,
    to: Point,
    dx: f64,
    dy: f64,
    length_squared: f64,
    min_x: f64,
    max_x: f64,
    min_y: f64,
    max_y: f64,
}

impl Line {
    fn new(from: Point, to: Point, near: f64) -> Self {
        let (dx, dy) = (to.x - from.x, to.y - from.y);
        Self {
            from,
            to,
            dx,
            dy,
            length_squared: dx * dx + dy * dy,
            min_x: from.x.min(to.x) - near,
            max_x: from.x.max(to.x) + near,
            min_y: from.y.min(to.y) - near,
            max_y: from.y.max(to.y) + near,
        }
    }

    fn too_near(&self, px: f64, py: f64, near_squared: f64) -> bool {
        let (wx, wy) = (px - self.from.x, py - self.from.y);
        let dot = wx * self.dx + wy * self.dy;
        if dot <= 0.0 {
            wx * wx + wy * wy < near_squared
        } else if dot >= self.length_squared {
            let (ex, ey) = (wx - self.dx, wy - self.dy);
            ex * ex + ey * ey < near_squared
        } else {
            let cross = wx * self.dy - wy * self.dx;
            cross * cross < near_squared * self.length_squared
        }
    }
}

/// The winding numbers at the grid of points, as the rule was first tested. The reference the crossing rows are checked against.
fn by_winding_numbers(path: &BezPath) -> Option<bool> {
    const GRID: u32 = 24;
    const MOST_LOOKS: u64 = 4_000_000;
    let segments = path.elements().len() as u64;
    if segments.saturating_mul(u64::from(GRID * GRID)) > MOST_LOOKS {
        return None;
    }
    // A subpath is filled as if closed.
    let mut closed = BezPath::new();
    let mut open = false;
    for el in path.elements() {
        if matches!(el, PathEl::MoveTo(_)) && open {
            closed.close_path();
        }
        open = !matches!(el, PathEl::ClosePath);
        closed.push(*el);
    }
    if open {
        closed.close_path();
    }
    let b = closed.bounding_box();
    if !(b.width() > 0.0 && b.height() > 0.0 && b.is_finite()) {
        return Some(false);
    }
    let tolerance = 1e-8 * b.width().max(b.height());
    let near = 10.0 * tolerance;
    let lines = lines_of(&closed, tolerance, near);
    let step = (b.width() / f64::from(GRID), b.height() / f64::from(GRID));
    let columns: Vec<f64> = (0..GRID).map(|i| b.x0 + (f64::from(i) + 0.4999) * step.0).collect();
    let rows: Vec<f64> = (0..GRID).map(|j| b.y0 + (f64::from(j) + 0.5003) * step.1).collect();
    if a_grid_point_lies_too_near(&lines, &columns, &rows, near * near) {
        return None;
    }
    Some(winding_differs_at_grid(&lines, &columns, &rows))
}

fn lines_of(path: &BezPath, tolerance: f64, near: f64) -> Vec<Line> {
    let mut lines = Vec::new();
    let mut start = None;
    let mut last = None;
    flatten(path.iter(), tolerance, |el| match el {
        PathEl::MoveTo(p) => {
            start = Some(p);
            last = Some(p);
        }
        PathEl::LineTo(p) => {
            if let Some(a) = last {
                lines.push(Line::new(a, p, near));
            }
            last = Some(p);
        }
        PathEl::ClosePath => {
            if let (Some(a), Some(s)) = (last, start) {
                lines.push(Line::new(a, s, near));
            }
            start = None;
            last = None;
        }
        PathEl::QuadTo(..) | PathEl::CurveTo(..) => {}
    });
    lines
}

fn a_grid_point_lies_too_near(lines: &[Line], columns: &[f64], rows: &[f64], near_squared: f64) -> bool {
    for line in lines {
        let left = columns.partition_point(|x| *x < line.min_x);
        let right = columns.partition_point(|x| *x <= line.max_x);
        let top = rows.partition_point(|y| *y < line.min_y);
        let bottom = rows.partition_point(|y| *y <= line.max_y);
        for &py in &rows[top..bottom] {
            for &px in &columns[left..right] {
                if line.too_near(px, py, near_squared) {
                    return true;
                }
            }
        }
    }
    false
}

fn winding_differs_at_grid(lines: &[Line], columns: &[f64], rows: &[f64]) -> bool {
    for &py in rows {
        let crossings: Vec<(f64, i32)> = lines
            .iter()
            .filter(|line| (line.from.y <= py) != (line.to.y <= py))
            .map(|line| {
                let x = line.from.x + (py - line.from.y) * line.dx / line.dy;
                (x, if line.dy > 0.0 { 1 } else { -1 })
            })
            .collect();
        for &px in columns {
            let winding: i32 = crossings.iter().filter(|(x, _)| *x > px).map(|(_, turn)| *turn).sum();
            if (winding != 0) != (winding % 2 != 0) {
                return true;
            }
        }
    }
    false
}

fn parsed(d: &str) -> BezPath {
    path_data(d, 0.01, &mut Segments::new(10_000)).expect("a path")
}

#[test]
fn nonzero_and_even_odd_differ_for_a_star_and_a_doubled_square_and_agree_for_a_ring() {
    let cases = [
        ("M0 0 H10 V10 H0 Z M2 2 H8 V8 H2 Z", Some(true), "two squares wound the same way"),
        ("M0 0 H10 V10 H0 Z M2 2 V8 H8 V2 Z", Some(false), "a ring wound against itself"),
        ("M50 0 L79 90 L2 35 L98 35 L21 90 Z", Some(true), "a five-pointed star's middle"),
        ("M0 0 H10 V10 Z", Some(false), "one triangle"),
    ];
    for (d, want, why) in cases {
        let path = parsed(d);
        assert_eq!(rules_differ(&path), want, "{why}");
        assert_eq!(rules_differ(&path), by_winding_numbers(&path), "{why}");
    }
}

#[test]
fn the_crossing_rows_agree_with_winding_numbers_on_the_test_samples() {
    for d in SAMPLES {
        let Ok(path) = path_data(d, 0.01, &mut Segments::new(10_000)) else { continue };
        assert_eq!(rules_differ(&path), by_winding_numbers(&path), "{d}");
    }
}

#[test]
fn a_path_with_no_extent_or_too_many_elements_has_no_difference() {
    assert_eq!(rules_differ(&BezPath::new()), Some(false));
    assert_eq!(by_winding_numbers(&BezPath::new()), Some(false));
    let mut point = BezPath::new();
    point.move_to((5.0, 5.0));
    assert_eq!(rules_differ(&point), Some(false));
    let mut vertical = BezPath::new();
    vertical.move_to((0.0, 0.0));
    vertical.line_to((0.0, 10.0));
    assert_eq!(rules_differ(&vertical), Some(false));
    let mut horizontal = BezPath::new();
    horizontal.move_to((0.0, 0.0));
    horizontal.line_to((10.0, 0.0));
    assert_eq!(rules_differ(&horizontal), Some(false));
    let mut many = BezPath::new();
    many.move_to((0.0, 0.0));
    for i in 1..=MOST_ELEMENTS {
        many.line_to((f64::from(u32::try_from(i % 10).unwrap_or(0)), 1.0));
    }
    assert_eq!(many.elements().len(), MOST_ELEMENTS + 1);
    assert_eq!(rules_differ(&many), None);
    assert_eq!(by_winding_numbers(&many), None);
}

#[test]
fn an_open_path_whose_curves_cross_back_agrees_with_the_winding_numbers() {
    let path = parsed("M 0,0 L 77,63 L -55,6 C 44,28 90,90 32,-15 C -59,57 89,89 -30,81 M 37,-37 L 0,-88");
    assert_eq!(rules_differ(&path), Some(false));
    assert_eq!(rules_differ(&path), by_winding_numbers(&path), "path = {path:?}");
}

#[test]
fn the_rules_agree_on_a_closed_path_whose_closing_line_is_the_box_diagonal() {
    let mut path = BezPath::new();
    path.move_to((12.0, -48.0));
    path.quad_to((0.0, 0.0), (-43.0, 59.0));
    path.curve_to((-48.0, -60.0), (21.0, -33.0), (-81.0, 80.0));
    path.close_path();
    assert_eq!(rules_differ(&path), by_winding_numbers(&path), "path = {path:?}");
}

#[test]
fn the_rules_agree_on_an_open_path_with_a_quadratic_returning_to_the_origin() {
    let mut path = BezPath::new();
    path.move_to((80.97886424768325, -97.84788239259562));
    path.line_to((-96.99938490007528, 83.07121785228972));
    path.quad_to((42.46287432863192, -34.691358155207254), (0.0, -75.05842940415093));
    path.line_to((-89.52347504618301, 0.0));
    path.quad_to((0.0, 0.0), (0.0, 0.0));
    assert_eq!(rules_differ(&path), by_winding_numbers(&path), "path = {path:?}");
}

fn coordinate() -> impl Strategy<Value = f64> {
    -100.0f64..=100.0
}

fn step() -> impl Strategy<Value = Step> {
    prop_oneof![
        (coordinate(), coordinate()).prop_map(|(x, y)| Step::Line(x, y)),
        (coordinate(), coordinate(), coordinate(), coordinate()).prop_map(|(x1, y1, x2, y2)| Step::Quad(x1, y1, x2, y2)),
        (coordinate(), coordinate(), coordinate(), coordinate(), coordinate(), coordinate())
            .prop_map(|(x1, y1, x2, y2, x3, y3)| Step::Cubic(x1, y1, x2, y2, x3, y3)),
    ]
}

proptest! {
    #![proptest_config(ProptestConfig {
        cases: 2_000,
        failure_persistence: Some(Box::new(proptest::test_runner::FileFailurePersistence::WithSource("proptest-regressions"))),
        ..ProptestConfig::default()
    })]

    #[test]
    fn the_crossing_rows_agree_with_winding_numbers_on_many_paths(
        whole in any::<bool>(),
        (start_x, start_y) in (coordinate(), coordinate()),
        subpaths in prop::collection::vec((any::<bool>(), prop::collection::vec(step(), 1..=6)), 1..=4),
    ) {
        let round = |x: f64| if whole { x.round() } else { x };
        let mut path = BezPath::new();
        for (index, (closed, steps)) in subpaths.iter().enumerate() {
            let shift = 37.0 * f64::from(u32::try_from(index).unwrap_or(0));
            let x = round(((start_x + shift + 100.0).rem_euclid(200.0)) - 100.0);
            let y = round(((start_y - shift + 100.0).rem_euclid(200.0)) - 100.0);
            path.move_to((x, y));
            for step in steps {
                match *step {
                    Step::Line(x, y) => path.line_to((round(x), round(y))),
                    Step::Quad(x1, y1, x2, y2) => path.quad_to((round(x1), round(y1)), (round(x2), round(y2))),
                    Step::Cubic(x1, y1, x2, y2, x3, y3) => {
                        path.curve_to((round(x1), round(y1)), (round(x2), round(y2)), (round(x3), round(y3)));
                    }
                }
            }
            if *closed {
                path.close_path();
            }
        }
        let oracle = by_winding_numbers(&path);
        prop_assume!(oracle.is_some());
        prop_assert_eq!(rules_differ(&path), oracle, "path = {:?}", path);
    }
}
