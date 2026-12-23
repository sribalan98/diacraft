//! **A segment written as the outline it draws**: what its carried cells draw, against the polyline the markup has.

use std::sync::Arc;

use diacraft_doc::Sheet;

use super::{FRAME_TOLERANCE, OUTLINE_SECTION, markup_turned, number};
use crate::ext::payload::Tier2;

/// What a carried segment draws, on the page (inches, y up): the end of each of its rows, and the box of its outline (its centre and its size, the control points of a curve in the box).
struct SegmentDraws {
    ends: Vec<(f64, f64)>,
    centre: (f64, f64),
    size: (f64, f64),
}

/// What the cells of a carried segment and the one `Geometry` section it carries draw, by the map the writer placed the polyline by (`write::splice::shapes::poly::segs_of`). `None` for a carried frame or
/// geometry that draws nothing the writer says: no section or more than one, a cell that holds no number, a row the writer does not say.
fn segment_draws(t: &Tier2) -> Option<SegmentDraws> {
    let mut sheet = Sheet::default();
    for name in crate::write::elements::own::POSE_CELLS {
        if let Some(cell) = t.cells.get(name) {
            sheet.cells.insert(diacraft_doc::CellName::new(name), cell.clone());
        }
    }
    let mut found = t.sections.iter().filter(|s| s.name.as_str() == OUTLINE_SECTION);
    let section = found.next()?;
    if found.next().is_some() {
        return None;
    }
    sheet.sections.push(Arc::clone(section));
    let route = crate::write::splice::shapes::poly::segs_of(&sheet, &crate::read::Affine::IDENTITY, &mut 0)?;
    let [x0, y0, x1, y1] = crate::write::splice::shapes::poly::extent(&route)?;
    let ends = crate::write::splice::shapes::poly::ends_of(&route);
    Some(SegmentDraws { ends, centre: ((x0 + x1) / 2.0, (y0 + y1) / 2.0), size: (x1 - x0, y1 - y0) })
}

/// The end of each row of the outline the markup's polyline has, on the page (inches, y up): the rows the reader made of its points, which are shares of its box, taken through the box. `None`
/// for a markup that has not one section of numbers, or no box.
fn markup_ends(native: &Sheet) -> Option<Vec<(f64, f64)>> {
    let n = |name: &str| number(native.cells.get(name));
    let (w, h) = (n("Width")?, n("Height")?);
    let (left, bottom) = (n("PinX")? - n("LocPinX")?, n("PinY")? - n("LocPinY")?);
    let mut found = native.sections.iter().filter(|s| s.name.as_str() == OUTLINE_SECTION);
    let section = found.next()?;
    if found.next().is_some() {
        return None;
    }
    section.rows.iter().map(|row| Some((left + number(row.cells.get("X"))? * w, bottom + number(row.cells.get("Y"))? * h))).collect()
}

/// Whether the polyline of a carried segment is not the one the writer wrote: **the markup says the frame of an outline by its box and its points**, and the box and the points of the outline
/// the carried cells draw are worked out again (the same way a line's frame is) and compared with the box and the points the markup has now, to the grid of the file. A polyline another
/// program moved, resized, turned or edited is not the segment's; one it only saved is (it writes the points on its own grid and a view box one unit wider: the points differ by a unit of
/// 0.01 mm, which the tolerance of the file's grid is). A carried frame that draws nothing is stale as well: it is no frame to rely on.
pub(super) fn segment_stale(t: &Tier2, native: &Sheet) -> bool {
    if markup_turned(native) {
        return true;
    }
    let Some(draws) = segment_draws(t) else { return true };
    let n = |name: &str| number(native.cells.get(name));
    let (Some(nw), Some(nh), Some(px), Some(py), Some(lx), Some(ly)) = (n("Width"), n("Height"), n("PinX"), n("PinY"), n("LocPinX"), n("LocPinY"))
    else {
        return true;
    };
    let close = |a: f64, b: f64| (a - b).abs() <= FRAME_TOLERANCE;
    if !(close(nw, draws.size.0) && close(nh, draws.size.1) && close(px - lx + nw / 2.0, draws.centre.0) && close(py - ly + nh / 2.0, draws.centre.1))
    {
        return true;
    }
    match markup_ends(native) {
        Some(markup) => markup.len() != draws.ends.len() || markup.iter().zip(&draws.ends).any(|(a, b)| !(close(a.0, b.0) && close(a.1, b.1))),
        None => true,
    }
}
