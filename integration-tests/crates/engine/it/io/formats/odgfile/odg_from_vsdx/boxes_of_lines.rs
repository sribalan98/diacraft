//! A line written as a connector (it is glued, or has the cells of a route) whose box is not the plain box of its two ends: the box is as high as the way is long but has the other sign, it is flat, it runs
//! past the end of the line, or it has a turn of its own. Its rows are places in that box, and they come back as they were, with their formulas.

use super::{Trip, page, rect, root_style};
use diacraft_testkit::package::VsdxBuilder;

/// A line of a box of its own: its frame, its ends and its rows, each row's `X` and `Y` as a value and a formula (empty for none).
struct Line {
    what: &'static str,
    /// `Width` and `Height`.
    size: Point,
    /// `LocPinX` and `LocPinY`.
    pin: Point,
    angle: f64,
    begin: Point,
    end: Point,
    rows: Vec<[(f64, &'static str); 2]>,
}

type Point = (f64, f64);

impl Line {
    /// An upright line with the pin in the middle of its box.
    fn upright(what: &'static str, size: Point, begin: Point, end: Point, rows: &[Point]) -> Line {
        let rows = rows.iter().map(|(x, y)| [(*x, ""), (*y, "")]).collect();
        Line { what, size, pin: (size.0 / 2.0, size.1 / 2.0), angle: 0.0, begin, end, rows }
    }

    /// The shape 3: `more` is its cells beside those of the frame and the ends.
    fn shape(&self, more: &str) -> String {
        let cell = |name: &str, value: f64| format!(r#"<Cell N="{name}" V="{value}"/>"#);
        let row = |i: usize, [x, y]: &[(f64, &str); 2]| {
            let said = |name: &str, (value, formula): (f64, &str)| {
                let formula = if formula.is_empty() { String::new() } else { format!(r#" F="{formula}""#) };
                format!(r#"<Cell N="{name}" V="{value}"{formula}/>"#)
            };
            let kind = if i == 0 { "MoveTo" } else { "LineTo" };
            format!(r#"<Row T="{kind}" IX="{}">{}{}</Row>"#, i + 1, said("X", *x), said("Y", *y))
        };
        let (sin, cos) = self.angle.sin_cos();
        // The first row is at the begin point of the line: the pin is where that puts it.
        let [(x, _), (y, _)] = self.rows[0];
        let (u, v) = (x - self.pin.0, y - self.pin.1);
        let place = (self.begin.0 - (cos * u - sin * v), self.begin.1 - (sin * u + cos * v));
        let cells = [
            ("PinX", place.0),
            ("PinY", place.1),
            ("Width", self.size.0),
            ("Height", self.size.1),
            ("LocPinX", self.pin.0),
            ("LocPinY", self.pin.1),
            ("Angle", self.angle),
            ("BeginX", self.begin.0),
            ("BeginY", self.begin.1),
            ("EndX", self.end.0),
            ("EndY", self.end.1),
        ];
        let rows: String = self.rows.iter().enumerate().map(|(i, r)| row(i, r)).collect();
        format!(
            r#"<Shape ID="3" Type="Shape" LineStyle="0" FillStyle="0" TextStyle="0">{}{more}<Section N="Geometry" IX="0"><Cell N="NoFill" V="1"/>{rows}</Section></Shape>"#,
            cells.map(|(name, value)| cell(name, value)).concat()
        )
    }

    /// The drawing of the line between two rectangles, glued to the first at its begin, and to the second at its end when `both` says so.
    fn glued(&self, both: bool) -> Vec<u8> {
        let glue = |cell: &str, part: u32, to: u32| {
            format!(r#"<Connect FromSheet="3" FromCell="{cell}" FromPart="{part}" ToSheet="{to}" ToCell="PinX" ToPart="3"/>"#)
        };
        let end = if both { glue("EndX", 12, 2) } else { String::new() };
        let shapes = [rect(1, self.begin.0, self.begin.1), rect(2, self.end.0, self.end.1), self.shape("")].concat();
        VsdxBuilder::new().styles(&root_style("")).page(page("", &shapes).connects(&[glue("BeginX", 9, 1), end].concat())).build()
    }

    /// The drawing of the line alone, with the cells of a right-angled route.
    fn routed(&self) -> Vec<u8> {
        let shapes = [rect(1, 1.0, 1.0), self.shape(r#"<Cell N="ShapeRouteStyle" V="1"/><Cell N="ConLineRouteExt" V="1"/>"#)].concat();
        VsdxBuilder::new().styles(&root_style("")).page(page("", &shapes)).build()
    }
}

/// The lines whose last row is on the x axis of their own box.
fn lines() -> Vec<Line> {
    let up = |what, size, begin, end, rows: &[Point]| Line::upright(what, size, begin, end, rows);
    let by_formulas = [
        [(0.0, "Width*0"), (3.0, "Height*1")],
        [(0.0, "Width*0"), (1.5, "Height*0.5")],
        [(2.5, "Width*1"), (1.5, "Height*0.5")],
        [(2.5, "Width*1"), (0.0, "Height*0")],
    ];
    vec![
        up("down, in a box of a positive height", (2.5, 3.0), (2.75, 8.0), (5.25, 5.0), &[(0.0, 3.0), (0.0, 1.5), (2.5, 1.5), (2.5, 0.0)]),
        up("up, in a box of a negative height", (2.5, -3.0), (2.75, 5.0), (5.25, 8.0), &[(0.0, -3.0), (0.0, -1.5), (2.5, -1.5), (2.5, 0.0)]),
        Line { rows: by_formulas.to_vec(), ..up("rows by formulas of the box", (2.5, 3.0), (2.75, 8.0), (5.25, 5.0), &[]) },
        up("flat, to the left", (-2.5, 0.0), (5.25, 8.0), (2.75, 8.0), &[(0.0, 0.0), (-2.5, 0.0)]),
        up("in a flat box, with its ends at two heights", (0.6, 0.0), (2.75, 8.0), (3.35, 7.5), &[(0.0, 0.5), (0.3, 0.5), (0.6, 0.0)]),
        up(
            "level, in a box that it runs over the top of",
            (1.625, 0.5),
            (2.75, 8.0),
            (4.375, 8.0),
            &[(0.0, 0.0), (0.0, 0.5), (1.625, 0.5), (1.625, 0.0)],
        ),
        Line {
            pin: (0.0, -1.5),
            angle: 1.0,
            ..up("in a turned box", (-1.25, -1.5), (4.75, 8.0), (2.8124, 7.7586), &[(0.0, -1.5), (0.0, -0.9), (-1.25, -0.6), (-1.25, 0.0)])
        },
    ]
}

/// **A line that is glued has its rows, and their formulas, after the save**, whatever its box is.
#[test]
fn a_glued_line_in_a_box_of_its_own_keeps_its_rows() {
    for line in lines() {
        for both in [true, false] {
            let trip = Trip::try_of(&line.glued(both)).unwrap_or_else(|words| panic!("{} (glued at both ends: {both}): {words}", line.what));
            trip.same();
        }
    }
}

/// **So has a line that no shape holds and that has the cells of a right-angled route**, which is written as a connector as well.
#[test]
fn a_line_with_the_cells_of_a_route_in_a_box_of_its_own_keeps_its_rows() {
    for line in lines() {
        let trip = Trip::try_of(&line.routed()).unwrap_or_else(|words| panic!("{}: {words}", line.what));
        trip.same();
    }
}

/// **A line whose box has the sign of its way is saved as it was before**: its last row is at the far corner of the box, or in the middle of a low one.
#[test]
fn a_glued_line_in_the_box_of_its_way_keeps_its_rows() {
    for line in [
        Line::upright(
            "down, in a box of a negative height",
            (2.5, -3.0),
            (2.75, 8.0),
            (5.25, 5.0),
            &[(0.0, 0.0), (0.0, -1.5), (2.5, -1.5), (2.5, -3.0)],
        ),
        Line::upright("level, in the middle of a low box", (2.5, 0.25), (2.75, 8.0), (5.25, 8.0), &[(0.0, 0.125), (2.5, 0.125)]),
        Line::upright("flat, to the right", (2.5, 0.0), (2.75, 8.0), (5.25, 8.0), &[(0.0, 0.0), (2.5, 0.0)]),
    ] {
        Trip::of(&line.glued(true)).same();
    }
}
