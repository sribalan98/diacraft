//! The frame a connector's rows are in, and which of its `Geometry` sections is its route.
//!
//! The reader of an `.odg` lays a connector along its two ends: its frame begins at the begin point and runs toward the end point, so a row's `X` is a distance
//! along the line. A connector of a VSDX file has a frame of its own, most often an upright one as wide and as high as its run (`Angle` 0, `Width`
//! `EndX-BeginX`, `Height` `EndY-BeginY`), and the same rows in it are other places on the page.

use std::borrow::Cow;

use diacraft_doc::{Section, Sheet};

use super::super::super::super::elements::deletions::{rows_left, says_a_deletion};
use super::super::super::super::elements::own;
use super::drawn_path::draws_a_line;
use crate::read::Affine;

/// The cells of the frame the reader gives a segment, each with its formula.
const BY_THE_ENDS: [(&str, &str); 5] = [
    ("PinX", "(BeginX+EndX)/2"),
    ("PinY", "(BeginY+EndY)/2"),
    ("Width", "SQRT((EndX-BeginX)^2+(EndY-BeginY)^2)"),
    ("Angle", "ATAN2(EndY-BeginY,EndX-BeginX)"),
    ("LocPinX", "Width*0.5"),
];

/// The map that takes a point of a connector's own frame to the page, inches, y up.
#[derive(Clone, Copy, Debug)]
pub(crate) enum LineFrame {
    /// The frame lies along the ends: it begins at `begin`, turned by the angle whose sine and cosine are `turn`, in a group whose map to the page is `outer`.
    ByTheEnds { begin: (f64, f64), turn: (f64, f64), outer: Affine },
    /// The frame is the connector's own cells' (`PinX` to `FlipY`).
    Own(Affine),
}

impl LineFrame {
    /// The frame of the connector whose own sheet is `sheet`, in a group whose map to the page is `outer`. `None` for a cell that is not a number and for a sheet with no ends.
    pub(crate) fn of(sheet: &Sheet, outer: &Affine) -> Option<LineFrame> {
        if !lies_along_the_ends(sheet) {
            return Some(LineFrame::Own(own::compose(outer, &own::local_to_parent(sheet)?)));
        }
        let number = |name: &str| sheet.cell(name)?.value.as_ref()?.number();
        let (bx, by, ex, ey) = (number("BeginX")?, number("BeginY")?, number("EndX")?, number("EndY")?);
        let angle = (ey - by).atan2(ex - bx);
        let turn = if angle.is_finite() { angle.sin_cos() } else { (0.0, 1.0) };
        Some(LineFrame::ByTheEnds { begin: (bx, by), turn, outer: *outer })
    }

    /// Where the point (`u`, `v`) of the frame is on the page.
    pub(crate) fn on_page(&self, u: f64, v: f64) -> (f64, f64) {
        match self {
            LineFrame::ByTheEnds { begin: (bx, by), turn: (s, c), outer } => outer.apply(bx + u * c - v * s, by + u * s + v * c),
            LineFrame::Own(map) => map.apply(u, v),
        }
    }

    /// The frame as one map.
    pub(crate) fn map(&self) -> Affine {
        match *self {
            LineFrame::ByTheEnds { begin: (bx, by), turn: (s, c), ref outer } => {
                own::compose(outer, &Affine { a: c, b: s, c: -s, d: c, e: bx, f: by })
            }
            LineFrame::Own(map) => map,
        }
    }
}

/// Whether the frame of a connector is the one the reader gives a segment: worked out from its ends by the reader's own formulas, with the pin on the line. **The formulas are asked and not the
/// values**, since the values follow them. A sheet with no pin has no frame of its own, and is read the same way.
fn lies_along_the_ends(sheet: &Sheet) -> bool {
    if sheet.cell("PinX").is_none() {
        return true;
    }
    let holds = |(name, formula): &(&str, &str)| sheet.cell(name).is_some_and(|cell| cell.formula.text() == Some(*formula));
    BY_THE_ENDS.iter().all(holds) && own::cell_number(sheet, "LocPinY") == Some(0.0)
}

/// The one `Geometry` section that draws a line, without its deleted rows: the connector's route. `None` when none does, or more than one.
pub(super) fn drawn_section(sheet: &Sheet) -> Option<Cow<'_, Section>> {
    let mut drawn = sheet.sections.iter().filter(|s| s.name.as_str() == "Geometry" && draws_a_line(s));
    let first = drawn.next()?;
    drawn.next().is_none().then(|| rows_left(first))
}

/// Whether the reader gives back the rows of a route that is written as its path: they are in the frame the reader makes, in the one section it makes, and none is deleted. The rows of any other connector ride in
/// DiaCraft's data.
pub(crate) fn rows_read_back(sheet: &Sheet) -> bool {
    let mut sections = sheet.sections.iter().filter(|s| s.name.as_str() == "Geometry");
    let only = matches!((sections.next(), sections.next()), (Some(first), None) if first.ix == Some(0) && !says_a_deletion(first));
    only && lies_along_the_ends(sheet)
}

#[cfg(test)]
#[path = "../../../../../../../unit-tests/crates/odg/src/write/splice/shapes/route/line_frame/tests.rs"]
mod tests;
