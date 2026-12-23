//! A line in a frame of its own whose ends another program moved.

use std::collections::HashSet;
use std::sync::Arc;

use diacraft_doc::{Row, Section, Sheet};

use super::saved_bend::FRAME_CELLS;
use super::{number_of, put};
use crate::error::OdgError;
use crate::ext::names::Gone;
use crate::ext::payload::Tier2;
use crate::ext::tier3::FRAME_TOLERANCE;
use crate::read::{Affine, Reader, cost};
use crate::write::splice::shapes::route;

/// The cells that place the words of a line in its frame.
const LABEL_CELLS: [&str; 5] = ["TxtPinX", "TxtPinY", "TxtLocPinX", "TxtLocPinY", "TxtAngle"];

type Point = (f64, f64);

/// **The path of the file stands where DiaCraft's data no longer ends where the line does**. The rows of a line in a frame of its own ride in the data with the frame, as numbers for the most part,
/// so a line whose shape another program moved would be drawn where it was. The writer makes the path from those rows, so the two begin and end at one place while nobody changes the line. When they do not, and
/// the path runs from the begin of the line to its end, the rows of the path are taken in the reader's frame, and the frame, the rows and the place of the words that the data holds are left out. The section
/// keeps its flags, and a row the master has past the ones of the path is deleted. Returns whether they were taken.
pub(super) fn take_the_path(r: &mut Reader, native: &mut Sheet, tier2: &mut Tier2, words: bool) -> Result<bool, OdgError> {
    r.take_items(tier2.sections.len().saturating_add(native.sections.len()).saturating_add(tier2.gone.len()))?;
    let (Some(at), Some(public)) = (only_route(&tier2.sections), only_route(&native.sections)) else { return Ok(false) };
    let Some(saved) = tier2.sections.get(at).cloned() else { return Ok(false) };
    let Some(path) = native.sections.get(public).cloned() else { return Ok(false) };
    r.take_items(saved.rows.len().saturating_add(path.rows.len()))?;
    let mut held = Sheet::default();
    for name in FRAME_CELLS {
        let gone = tier2.gone.iter().any(|g| matches!(g, Gone::Cell(cell) if cell == name));
        if let Some(cell) = tier2.cells.get(name).or_else(|| native.cells.get(name).filter(|_| !gone)) {
            held.cells.insert(diacraft_doc::CellName::new(name), cell.clone());
        }
    }
    held.sections.push(Arc::clone(&saved));
    let mut steps = 0;
    let ends = (route::path_ends(&held, &Affine::IDENTITY, &mut steps), route::path_ends(native, &Affine::IDENTITY, &mut steps));
    r.take_items(usize::try_from(steps).unwrap_or(usize::MAX))?;
    let (Some(was), Some(now)) = ends else { return Ok(false) };
    let line = |x: &str, y: &str| Some((number_of(native, x)?, number_of(native, y)?));
    let (Some(begin), Some(end)) = (line("BeginX", "BeginY"), line("EndX", "EndY")) else { return Ok(false) };
    let same = |a: (Point, Point), b: (Point, Point)| near(a.0, b.0) && near(a.1, b.1);
    if same(was, now) || !same(now, (begin, end)) {
        return Ok(false);
    }
    rows_of_the_path(r, native, tier2, (at, public))?;
    leave_out_frame(r, native, tier2, words)?;
    r.warn("diacraft_stale", || "a line that another program moved is read with the path of the drawing; the place it had is left out".to_owned());
    Ok(true)
}

/// The rows of the path (`native`, the section at `public`) in place of the ones carried (the section at `at`), which keeps its flags. A row the carried section has past them,
/// on a shape that takes rows from a master, is deleted.
pub(super) fn rows_of_the_path(r: &mut Reader, native: &Sheet, tier2: &mut Tier2, (at, public): (usize, usize)) -> Result<(), OdgError> {
    let (Some(saved), Some(path)) = (tier2.sections.get(at).cloned(), native.sections.get(public)) else { return Ok(()) };
    let mut rows = path.rows.clone();
    if tier2.master.is_some() || tier2.master_shape.is_some() {
        r.take_items(path.rows.len())?;
        let drawn: HashSet<_> = path.rows.iter().map(|row| row.ix).collect();
        for row in saved.rows.iter().filter(|row| !drawn.contains(&row.ix)) {
            r.take_items(cost::ROW)?;
            rows.push(Arc::new(Row { ix: row.ix, del: true, ..Row::default() }));
        }
    }
    if let Some(section) = tier2.sections.get_mut(at) {
        Arc::make_mut(section).rows = rows;
    }
    Ok(())
}

/// Leaves the frame and the place of the words that the data holds out, and stands the words (`words`) upright in the reader's frame. Gives the names of the cells left out.
pub(super) fn leave_out_frame(r: &mut Reader, native: &mut Sheet, tier2: &mut Tier2, words: bool) -> Result<Vec<&'static str>, OdgError> {
    let left_out = |name: &str| FRAME_CELLS.contains(&name) || LABEL_CELLS.contains(&name);
    let mut names = Vec::new();
    for name in FRAME_CELLS.into_iter().chain(LABEL_CELLS) {
        if tier2.cells.remove(name).is_some() {
            names.push(name);
        }
    }
    tier2.gone.retain(|g| !matches!(g, Gone::Cell(name) if left_out(name)));
    if words && let Some(turn) = number_of(native, "Angle") {
        let angle = r.forms.cell(super::UPRIGHT_LABEL, -turn, Some("DEG"));
        put(r, native, "TxtAngle", angle)?;
    }
    Ok(names)
}

/// The place in `sections` of the one `Geometry` section, when it is the first and is not deleted.
pub(super) fn only_route(sections: &[Arc<Section>]) -> Option<usize> {
    let mut found = sections.iter().enumerate().filter(|(_, s)| s.name.as_str() == "Geometry");
    let (at, section) = found.next()?;
    (found.next().is_none() && section.ix == Some(0) && !section.del).then_some(at)
}

fn near(a: Point, b: Point) -> bool {
    (a.0 - b.0).abs() <= FRAME_TOLERANCE && (a.1 - b.1).abs() <= FRAME_TOLERANCE
}

#[cfg(test)]
#[path = "../../../../../../../unit-tests/crates/odg/src/read/elements/shapes/frame_shows/moved_line/tests.rs"]
mod tests;
