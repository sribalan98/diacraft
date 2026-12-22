//! A connector's own geometry: its frame, which lies along the line from where it begins to where it ends, and the rows of its path in that frame.

use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Row, Rows, Shape, Value};
use kurbo::{BezPath, ParamCurve, ParamCurveArclen, PathSeg};

use super::cells::put;
use crate::draw::LABEL_BACKGROUND;
use crate::stencil::{length, length_formula, row};

/// Two points closer than this, in inches, are one.
pub(crate) const SAME: f64 = 1.0e-9;

/// How exactly the length of a path is found, in inches.
const LENGTH_ACCURACY: f64 = 1.0e-4;

/// The frame of a connector: along the line from where it begins to where it ends.
pub(crate) struct Frame {
    pub(crate) from: P,
    pub(crate) to: P,
    pub(crate) width: f64,
    angle: f64,
}

type P = (f64, f64);

impl Frame {
    pub(crate) fn between(from: P, to: P) -> Frame {
        let (dx, dy) = (to.0 - from.0, to.1 - from.1);
        Frame { from, to, width: dx.hypot(dy), angle: dy.atan2(dx) }
    }

    /// The point of the frame that the point `at` of the page is.
    pub(crate) fn local(&self, at: P) -> P {
        let (sin, cos) = self.angle.sin_cos();
        let (x, y) = (at.0 - self.from.0, at.1 - self.from.1);
        (cos * x + sin * y, cos * y - sin * x)
    }
}

/// Puts the middle of the text of `connector` at `at` on the page, on a ground that covers the line when `on_ground` says so, as the text of a connector DiaCraft routes has.
pub(crate) fn place_text(connector: &mut Shape, frame: &Frame, at: P, on_ground: bool) {
    let (x, y) = frame.local(at);
    let sheet = Arc::make_mut(&mut connector.sheet);
    put(sheet, "TxtPinX", length(x));
    put(sheet, "TxtPinY", length(y));
    if on_ground {
        put(sheet, "TextBkgnd", Cell::constant(Value::from_text(LABEL_BACKGROUND)));
    }
}

/// The point half way along `path`. `None` for a path with no length.
pub(crate) fn half_way(path: &BezPath) -> Option<P> {
    let pieces: Vec<(PathSeg, f64)> = path.segments().map(|piece| (piece, piece.arclen(LENGTH_ACCURACY))).collect();
    let mut left = pieces.iter().map(|(_, length)| length).sum::<f64>() / 2.0;
    for (piece, length) in pieces {
        if length > 0.0 && left <= length {
            let at = piece.eval(piece.inv_arclen(left, LENGTH_ACCURACY).clamp(0.0, 1.0));
            return Some((at.x, at.y));
        }
        left -= length;
    }
    None
}

/// The rows of the path of `connector`, which an importer fills.
pub(crate) fn rows(connector: &mut Shape) -> Option<&mut Rows> {
    let sheet = Arc::make_mut(&mut connector.sheet);
    let geometry = sheet.sections.iter_mut().find(|section| section.name.as_str() == "Geometry")?;
    Some(&mut Arc::make_mut(geometry).rows)
}

/// Adds a row of `kind` to the point (`x`, `y`) of the frame.
pub(crate) fn append(rows: &mut Rows, kind: &str, (x, y): P) {
    let ix = next_ix(rows);
    rows.push(row(ix, Some(kind), vec![("X", length(x)), ("Y", length(y))]));
}

/// The `IX` of the row after those of `rows`, which are numbered from 1.
pub(crate) fn next_ix(rows: &Rows) -> u32 {
    u32::try_from(rows.len().saturating_add(1)).unwrap_or(u32::MAX)
}

/// Ties the last row to the connector's end, so that the path stays on it when the glue moves the end.
pub(crate) fn follow_width(rows: &mut Rows, width: f64) {
    if let Some(last) = rows.len().checked_sub(1).and_then(|at| rows.get_mut(at)) {
        let last: &mut Row = Arc::make_mut(last);
        last.cells.insert(CellName::new("X"), length_formula("Width*1", width));
        last.cells.insert(CellName::new("Y"), length(0.0));
    }
}
