//! Page breaks: where the drawing passes the printer paper (View, Show, Page Breaks; Move off Page Breaks; `docs/commands/diagrams.md` "Page
//! breaks").
//!
//! The breaks are where the next sheet of a print of the page begins: the tiles
//! `diacraft_render::print::plan_page` makes of the page's `Print Properties` cells, as Print Preview and Print do. Neighbours share a band as wide
//! as both margins, so a line stands at the start of the later sheet's strip. [`page_breaks`] gives their places in
//! drawing units. The reading is ours. [`move_off_breaks`] moves each shape a break runs
//! across to the side it is nearer, along that axis, until the break is [`BREAK_MARGIN_INCHES`] away. A shape too large for one sheet
//! ([`MovedOff::too_large`]) and one on a locked layer are left.

use diacraft_doc::{CellAddr, CellEdit, Document, SheetRef, Value};

use super::Problem;
use super::moving::carry_out;
use super::scope::{self, Piece};
use crate::draw::page::written::write_and_settle;
use crate::draw::route::P;
use crate::stencil::number_text;

/// How far from a break a shape is put when it is moved off it, in paper inches.
pub(crate) const BREAK_MARGIN_INCHES: f64 = 0.05;

/// The tolerance of "the break runs across the shape": a shape whose edge is this near a break only touches it, in drawing units.
pub(crate) const TOUCH: f64 = 1.0e-6;

/// The lines of the page breaks, in drawing units, each list in ascending order.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Breaks {
    /// The `x` of each vertical line.
    pub x: Vec<f64>,
    /// The `y` of each horizontal line.
    pub y: Vec<f64>,
    /// How far the sheets reach along x and along y: the outer edges of the first and the last (the walls a shape moved off a break may not pass).
    pub x_span: (f64, f64),
    pub y_span: (f64, f64),
}

/// What [`move_off_breaks`] did.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MovedOff {
    /// The shapes looked at.
    pub shapes: usize,
    /// The shapes that moved.
    pub moved: usize,
    /// The shapes a break runs across that are too large for one sheet, and were left.
    pub too_large: usize,
    /// The shapes on a locked layer that were left (the first of them).
    pub locked: Vec<u32>,
    /// The containers on a locked layer that were passed over.
    pub passed: Vec<u32>,
    /// How many shapes named are inside a group, and so are left to it.
    pub inside_groups: usize,
    /// Whether the document changed.
    pub changed: bool,
}

/// Sets the page's `AvoidPageBreaks` to `on` and works out in the same edit what reads it. → whether it changed: a page that holds the value already is written nothing.
pub fn set_avoid_page_breaks(doc: &mut Document, page: u32, on: bool) -> Result<bool, Problem> {
    if super::current(doc, page)?.avoid_page_breaks == on {
        return Ok(false);
    }
    let edit = CellEdit::Value(Value::from_text(&number_text(f64::from(u8::from(on)))));
    write_and_settle(doc, page, vec![(SheetRef::Page(page), CellAddr::direct("AvoidPageBreaks"), edit)])?;
    Ok(true)
}

/// Where the breaks of page `page` fall. `Err` in words for a page that cannot be printed as it is (it has no size, its margins leave no room on a sheet, or it needs more
/// sheets than a print takes): a window draws no break for it.
pub fn page_breaks(doc: &Document, page: u32) -> Result<Breaks, Problem> {
    let plan = diacraft_render::print::plan_page(doc, page).map_err(|e| Problem::failed(e.to_string()))?;
    let k = crate::draw::units_per_inch(doc, page);
    let mut breaks = Breaks { x_span: (f64::INFINITY, f64::NEG_INFINITY), y_span: (f64::INFINITY, f64::NEG_INFINITY), ..Breaks::default() };
    for sheet in &plan.sheets {
        let rect = sheet.clip_rect_in_page();
        breaks.x_span = (breaks.x_span.0.min(rect.x0 * k), breaks.x_span.1.max(rect.x1 * k));
        breaks.y_span = (breaks.y_span.0.min(rect.y0 * k), breaks.y_span.1.max(rect.y1 * k));
        if sheet.row == 0 && sheet.col > 0 {
            breaks.x.push(rect.x0 * k);
        }
        if sheet.col == 0 && sheet.row > 0 {
            breaks.y.push(rect.y1 * k);
        }
    }
    breaks.x.sort_by(f64::total_cmp);
    breaks.y.sort_by(f64::total_cmp);
    Ok(breaks)
}

/// How far an interval `[lo, hi]` must move along its axis to lie on one sheet (between two breaks, or a break and an outer edge in `span`, not across a break): 0 when no break
/// runs across it, the shorter way when two ways are open, and `None` when it cannot be (it is longer than the sheet it would go to). `margin` is the clear space left to the break.
pub(crate) fn off_breaks(lo: f64, hi: f64, breaks: &[f64], span: (f64, f64), margin: f64) -> Option<f64> {
    let across = |a: f64, b: f64| breaks.iter().any(|&c| a + TOUCH < c && c < b - TOUCH);
    let on_page = |a: f64, b: f64| a >= span.0 - TOUCH && b <= span.1 + TOUCH;
    let Some(&c) = breaks.iter().find(|&&c| lo + TOUCH < c && c < hi - TOUCH) else { return Some(0.0) };
    let (left, right) = ((c - margin) - hi, (c + margin) - lo);
    let mut best: Option<f64> = None;
    for d in [left, right] {
        if !across(lo + d, hi + d) && on_page(lo + d, hi + d) && best.is_none_or(|b| d.abs() < b.abs()) {
            best = Some(d);
        }
    }
    best
}

/// Moves the shapes `ids` (`None`: those of the page) that a page break runs across off it, as one edit: connectors glued to them follow, and callouts and
/// the members of a container go along.
pub fn move_off_breaks(doc: &mut Document, page: u32, ids: Option<&[u32]>) -> Result<MovedOff, Problem> {
    let before = doc.clone();
    let scope = scope::read(doc, page, ids)?;
    let breaks = page_breaks(doc, page)?;
    let margin = BREAK_MARGIN_INCHES * crate::draw::units_per_inch(doc, page);
    let mut out = MovedOff { shapes: scope.nodes.len(), locked: scope.locked.clone(), inside_groups: scope.inside_groups, ..MovedOff::default() };
    let mut paths: Vec<(u32, diacraft_doc::ShapeRef, P)> = Vec::new();
    for node in &scope.nodes {
        match delta_off(node, &breaks, margin) {
            Some(d) if d != (0.0, 0.0) => paths.push((node.id, node.at.clone(), d)),
            Some(_) => {}
            None => out.too_large += 1,
        }
    }
    out.moved = paths.len();
    out.passed = carry_out(doc, page, &before, &paths, &[], false)?;
    out.changed = *doc != before;
    Ok(out)
}

/// How far a shape goes along x and along y to be off the breaks, `None` when it is across one it cannot be moved off.
pub(super) fn delta_off(node: &Piece, breaks: &Breaks, margin: f64) -> Option<P> {
    let (x0, y0, x1, y1) = node.bounds();
    Some((off_breaks(x0, x1, &breaks.x, breaks.x_span, margin)?, off_breaks(y0, y1, &breaks.y, breaks.y_span, margin)?))
}

/// Whether the shapes were considered at all: when the page has no break, none moves.
pub(super) fn has_breaks(b: &Breaks) -> bool {
    !b.x.is_empty() || !b.y.is_empty()
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/relayout/breaks/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../kani-tests/crates/engine/src/draw/relayout/breaks/kani_proofs.rs"]
mod kani_proofs;
