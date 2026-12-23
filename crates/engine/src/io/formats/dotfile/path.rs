//! The path a file gives an edge, as the connector's own geometry: one clamped cubic `NURBSTo` row a curve, in the connector's frame, which holds the curve exactly.

use diacraft_doc::{Cell, Rows, Shape, Value};
use diacraft_dot::Point;
use kurbo::BezPath;

use crate::graphpage::parted::parted_end;
use crate::graphpage::path::{self, Frame, SAME, append, follow_width, half_way, next_ix};
use crate::stencil::{length, number_text, plain, row};

/// A path on the page, in inches: where the connector starts and ends, and the curves between.
pub(super) struct PagePath {
    pub(super) begin: P,
    pub(super) end: P,
    /// The start of the first curve, then the two control points and the end of each.
    curves: Vec<P>,
}

type P = (f64, f64);

impl PagePath {
    /// The point half way along the path.
    pub(super) fn middle(&self) -> P {
        let mut drawn = BezPath::new();
        drawn.move_to(self.begin);
        if let Some(first) = self.curves.first() {
            drawn.line_to(*first);
        }
        for [first, second, end] in self.curves.get(1..).unwrap_or_default().as_chunks::<3>().0 {
            drawn.curve_to(*first, *second, *end);
        }
        drawn.line_to(self.end);
        half_way(&drawn).unwrap_or(self.end)
    }

    /// Keeps the ends of a path that ends where it begins apart ([`parted_end`]), `from` and `to` being where the ends of its connector are. → where the path ends now, when it moved.
    pub(super) fn keep_apart(&mut self, from: P, to: P) -> Option<P> {
        let (curves, end) = parted_end(from, &self.curves, to)?;
        (self.curves, self.end) = (curves, end);
        Some(end)
    }
}

/// `path` on the page, its points carried there by `carry`.
pub(super) fn on_page(path: &diacraft_dot::Path, carry: impl Fn(Point) -> P) -> PagePath {
    let curves: Vec<P> = path.points.iter().map(|point| carry(*point)).collect();
    let at = |point: Option<Point>| point.map_or((0.0, 0.0), &carry);
    PagePath { begin: at(path.begin()), end: at(path.finish()), curves }
}

/// A curve from the pen through the control points `first` and `second` to `to`.
fn append_curve(rows: &mut Rows, first: P, second: P, to: P) {
    let numbers = [first.0, first.1, second.0, second.1].map(number_text);
    let [ax, ay, bx, by] = numbers;
    let spline = Cell::constant(Value::from_text(&format!("NURBS(1,3,1,1,{ax},{ay},0,1,{bx},{by},0,1)"))).with_unit("NURBS");
    let cells =
        vec![("X", length(to.0)), ("Y", length(to.1)), ("A", plain(0.0)), ("B", plain(1.0)), ("C", plain(0.0)), ("D", plain(1.0)), ("E", spline)];
    let ix = next_ix(rows);
    rows.push(row(ix, Some("NURBSTo"), cells));
}

/// Draws `connector` from one end of `frame` to the other: along `path`, or straight until it is routed. An end that a connection point holds elsewhere than the file's path ends
/// is joined to the path by a straight leg.
pub(super) fn draw(connector: &mut Shape, frame: &Frame, path: Option<PagePath>) {
    let &Frame { from, to, width, .. } = frame;
    let local = |at: P| frame.local(at);
    let Some(rows) = path::rows(connector) else { return };
    append(rows, "MoveTo", (0.0, 0.0));
    let apart = |a: P, b: P| (a.0 - b.0).hypot(a.1 - b.1) > SAME;
    let mut pen = from;
    if let Some(path) = path {
        for leg in [Some(path.begin), path.curves.first().copied()].into_iter().flatten() {
            if apart(pen, leg) {
                append(rows, "LineTo", local(leg));
                pen = leg;
            }
        }
        for [first, second, end] in path.curves.get(1..).unwrap_or_default().as_chunks::<3>().0 {
            append_curve(rows, local(*first), local(*second), local(*end));
            pen = *end;
        }
        if apart(pen, path.end) {
            append(rows, "LineTo", local(path.end));
            pen = path.end;
        }
    }
    if apart(pen, to) || rows.len() < 2 {
        append(rows, "LineTo", (width, 0.0));
    }
    follow_width(rows, width);
}
