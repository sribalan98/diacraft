//! Auto Size: a page that grows by itself, a tile of its printer paper at a time, when a shape is put or moved past its edge
//! (and its V1).
//!
//! [`fit_page`] is called inside the edit of a command that puts a shape somewhere or changes where it reaches, so the growth is part of its one undo
//! step, with the shapes the command named or made and no other. The rules are in `docs/commands/page.md`, "Auto Size": the growth by whole tiles,
//! the shapes carried when the page grows on the left or the bottom, as its origin is its lower-left corner
//! (`draw::settle::settle_kept`), and the limits ([`MAX_PAGE_INCHES`], [`MAX_COORD`], [`MAX_SHIFT_SHAPES`]). With Auto Size off
//! the hook reads two cells; with it on it finds the shapes (one by the session's index of the page, `page_index.rs`, several by one walk) and writes
//! two cells, three the first time.

use std::collections::HashSet;

use diacraft_calc::Changes;
use diacraft_doc::{CellAddr, CellEdit, CellWrite, Document, Owner, ShapeRef, SheetRef, Value, WriteOrigin, WriteOutcome};
use diacraft_render::print::{Cut, PrintSetup};

use crate::draw::group::glued_ends;
use crate::draw::lift::{Affine, Lift, lift};
use crate::draw::page_setup::{Geometry, MAX_PAGE_INCHES, auto_size_on, geometry};
use crate::draw::read::Reader;
use crate::draw::route::P;
use crate::draw::scan::scan;
use crate::draw::settle::settle_kept;
use crate::draw::{MAX_COORD, Problem};
use crate::stencil::number_text;

/// Most top-level shapes a growth on the left or the bottom carries.
pub const MAX_SHIFT_SHAPES: usize = 20_000;

/// A shape's box within this many drawing units of the page's edge is not past it.
const EDGE: f64 = 1.0e-6;

/// How many sheets to add on each side.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Sheets {
    left: u32,
    right: u32,
    bottom: u32,
    top: u32,
}

/// How many whole sheets of `sheet` take in `over` (drawing units past an edge): none for nothing, and `u32::MAX` for more than anything may have.
#[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "the sheets are a finite count from 0 to u32::MAX")]
fn sheets_for(over: f64, sheet: f64) -> u32 {
    if over.is_nan() || over <= EDGE {
        return 0;
    }
    let n = ((over - EDGE) / sheet).ceil();
    if n.is_finite() && n <= f64::from(u32::MAX) { n as u32 } else { u32::MAX }
}

/// The sheets to add before and after on one axis, none when the page would pass its limits.
fn axis(low: f64, high: f64, length: f64, (sheet, k): (f64, f64), may_shift: bool) -> (u32, u32) {
    let before = if may_shift { sheets_for(-low, sheet) } else { 0 };
    let after = sheets_for(high - length, sheet);
    if before == 0 && after == 0 {
        return (0, 0);
    }
    let total = length + (f64::from(before) + f64::from(after)) * sheet;
    if total / k > MAX_PAGE_INCHES || total > MAX_COORD { (0, 0) } else { (before, after) }
}

/// The box that holds the boxes of the shapes in `found` on the page: (lowest x, lowest y) and (highest x, highest y). `None` for none.
fn bounds<'a>(reader: &Reader<'_>, found: impl Iterator<Item = &'a ShapeRef>) -> Option<(P, P)> {
    let mut out: Option<(P, P)> = None;
    for at in found {
        let corners = reader.corners(at);
        if corners.iter().any(|(x, y)| !(x.is_finite() && y.is_finite())) {
            continue;
        }
        for (x, y) in corners {
            out = Some(match out {
                None => ((x, y), (x, y)),
                Some((lo, hi)) => ((lo.0.min(x), lo.1.min(y)), (hi.0.max(x), hi.1.max(y))),
            });
        }
    }
    out
}

/// The strip of the page, in drawing units, that each sheet of a print takes across and down: the paper (`PaperKind`) held the way
/// `PrintPageOrientation` says, less both margins (margins that leave no room are left out), at the print scale, or at 100% for a print that fits
/// sheets, whose scale follows the size, times the page's drawing units per paper inch.
fn tile(g: &Geometry, setup: &PrintSetup) -> (f64, f64) {
    let cut = Cut::new((g.paper.width, g.paper.height), setup).usable();
    let scale = if setup.fit { 1.0 } else { setup.scale_x };
    (cut.across.step() / scale * g.k, cut.down.step() / scale * g.k)
}

/// What the page needs to take in the shapes `ids`: the tiles to add on each side and one tile's size. `None` when Auto Size is off
/// or the page needs nothing.
fn plan(doc: &Document, page: u32, ids: &[u32], whatever_auto_size_says: bool) -> Option<(Sheets, (f64, f64))> {
    if ids.is_empty() {
        return None;
    }
    let reader = Reader::new(doc);
    if !whatever_auto_size_says && !auto_size_on(&reader, &SheetRef::Page(page)) {
        return None;
    }
    let g = geometry(doc, &reader, page).ok()?;
    let (sheet_w, sheet_h) = tile(&g, &PrintSetup::of(doc, page)?);
    if !(sheet_w.is_finite() && sheet_h.is_finite() && sheet_w > 0.0 && sheet_h > 0.0) {
        return None;
    }
    // One shape (a drop's) is asked of the index of the page, which reads the chunk it is in; many are found in one walk of the page.
    let found: Vec<ShapeRef> = match ids {
        [one] => crate::draw::page_index::find_shape(doc, page, *one).into_iter().collect(),
        _ => scan(doc, page, &ids.iter().copied().collect::<HashSet<u32>>()).ok()?.found.into_values().collect(),
    };
    let (low, high) = bounds(&reader, found.iter())?;
    let may_shift = doc.page(page)?.shapes.len() <= MAX_SHIFT_SHAPES;
    let (left, right) = axis(low.0, high.0, g.width, (sheet_w, g.k), may_shift);
    let (bottom, top) = axis(low.1, high.1, g.height, (sheet_h, g.k), may_shift);
    let sheets = Sheets { left, right, bottom, top };
    (sheets != Sheets { left: 0, right: 0, bottom: 0, top: 0 }).then_some((sheets, (sheet_w, sheet_h)))
}

/// Carries every top-level shape of the page by (`dx`, `dy`). → the cells written, for the recalculation.
pub(in crate::draw) fn shift_contents(doc: &mut Document, page: u32, (dx, dy): P) -> Result<Vec<(SheetRef, CellAddr)>, Problem> {
    let tops = doc.page(page).ok_or_else(|| Problem::failed("the page went away"))?.shapes.len();
    if tops > MAX_SHIFT_SHAPES {
        return Err(Problem::failed("the page holds too many shapes to be carried"));
    }
    // A shape held to guides is carried by its guides, which are carried: its pins are left to them.
    let (held, mut changed) = crate::snap::hold::shift_holds(doc, page, (dx, dy))?;
    let mut items: Vec<Lift> = Vec::with_capacity(tops);
    if let Some(p) = doc.page(page) {
        for (place, shape) in p.shapes.iter().enumerate() {
            let place = u32::try_from(place).map_err(|_| Problem::failed("too many shapes"))?;
            if held.contains(&shape.id) {
                continue;
            }
            items.push(Lift { id: shape.id, at: ShapeRef { owner: Owner::Page(page), path: vec![place] }, by: Affine::translation(dx, dy) });
        }
    }
    let mut moving: Vec<(u32, ShapeRef, Affine)> = items.into_iter().map(|item| (item.id, item.at, item.by)).collect();
    crate::draw::data_graphic::drop_followers(doc, &mut moving);
    let items: Vec<Lift> = moving.into_iter().map(|(id, at, by)| Lift { id, at, by }).collect();
    let ids: HashSet<u32> = items.iter().map(|item| item.id).collect();
    let glued = glued_ends(doc, page, &ids);
    let written = lift(doc, &items, &glued)?;
    for (item, names) in items.iter().zip(&written) {
        let sheet = SheetRef::Shape(item.at.clone());
        changed.extend(names.iter().map(|name| (sheet.clone(), CellAddr::direct(name))));
    }
    Ok(changed)
}

/// Makes the growth `sheets` of sheets `sheet` big. → whether the page grew (not when its size is protected by `GUARD`).
fn grow(doc: &mut Document, page: u32, sheets: Sheets, sheet: (f64, f64)) -> Result<bool, Problem> {
    let g = geometry(doc, &Reader::new(doc), page)?;
    let across = f64::from(sheets.left) + f64::from(sheets.right);
    let down = f64::from(sheets.bottom) + f64::from(sheets.top);
    let size = SheetRef::Page(page);
    let write = |name: &str, value: f64| {
        let edit = CellEdit::Value(Value::from_text(&number_text(value)));
        (size.clone(), CellWrite { addr: CellAddr::direct(name), edit, origin: WriteOrigin::Drawing })
    };
    let mut writes = vec![("PageWidth", g.width + across * sheet.0), ("PageHeight", g.height + down * sheet.1)];
    // **The way the sheet is held is fixed by the first growth**: a page whose sheet is held "the way the page is" would otherwise turn its
    // sheets as it grows (11 by 8.5 becomes 11 by 17, which is taller than wide, and its sheets would be 8.5 by 11).
    if !g.paper.orientation_set {
        writes.push(("PrintPageOrientation", g.paper.orientation.print_code()));
    }
    let outcomes = doc.write_batch(writes.iter().map(|(name, value)| write(name, *value)).collect())?;
    if outcomes.contains(&WriteOutcome::KeptGuarded) {
        return Ok(false);
    }
    let mut changed: Vec<(SheetRef, CellAddr)> = writes.iter().map(|(name, _)| (size.clone(), CellAddr::direct(name))).collect();
    let carry = (f64::from(sheets.left) * sheet.0, f64::from(sheets.bottom) * sheet.1);
    if carry != (0.0, 0.0) {
        changed.extend(shift_contents(doc, page, carry)?);
    }
    settle_kept(doc, page, &Changes { cells: changed, ..Changes::default() })?;
    Ok(true)
}

/// Grows the page for the shapes `ids` if it has Auto Size on and they pass its edge. → whether it grew.
///
/// A growth that cannot be made does not fail the command that asked: the page is as it was, and the shape sits off the page as it does when
/// Auto Size is off. That is the one place an error here is let go, and it is right: refusing a drop because a shape elsewhere on the page is
/// protected from moving would be worse than a shape off the page.
pub fn fit_page(doc: &mut Document, page: u32, ids: &[u32]) -> Result<bool, Problem> {
    Ok(grow_for(doc, page, ids, false))
}

/// Enlarges the page to take in the shapes `ids` whatever Auto Size says (ours: `ResizePage` 1 makes a layout "enlarge the page to enclose the drawing when it's
/// done", and the page grows as Auto Size grows it, by whole tiles of its printer paper). → whether it grew.
pub fn enlarge_page(doc: &mut Document, page: u32, ids: &[u32]) -> bool {
    grow_for(doc, page, ids, true)
}

fn grow_for(doc: &mut Document, page: u32, ids: &[u32], whatever_auto_size_says: bool) -> bool {
    let Some((sheets, sheet)) = plan(doc, page, ids, whatever_auto_size_says) else { return false };
    let backup = doc.clone();
    let grew = grow(doc, page, sheets, sheet).unwrap_or(false);
    if !grew {
        *doc = backup;
    }
    grew
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/page/page_fit/tests.rs"]
mod tests;
