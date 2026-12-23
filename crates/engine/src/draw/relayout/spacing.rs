//! Auto Space and Spacing Options (Home, Arrange, Position; `docs/commands/diagrams.md` "Auto Space",
//! after a change). The reading is ours where the specifications are silent.
//!
//! What is spaced is the scope's (`scope::read_autospace`), each shape with its data graphic (`Piece::extent`), though a
//! column or a row is read from the shapes' own boxes. The shapes are taken in columns and rows; the gap between one column (row) and the next is
//! made the page's `AvenueSizeX` (`AvenueSizeY`) unless the call gives another, the first column and row stay, and which gaps close is
//! the ([`Close`], [`LINE`], [`TOUCH`]). With `AvoidPageBreaks` on a shape that would land across a break goes off it.
//! Connectors follow and are routed again, followers go with their shapes, and a shape on a locked layer is left.
//!
//! **Spacing Options** ([`set_spacing`]) writes `AvenueSizeX` and `AvenueSizeY`, lengths in the page's drawing units as the cells are.

use diacraft_doc::{CellAddr, CellEdit, Document, SheetRef, Value};
use diacraft_sort::SharedSort as _;

use super::breaks::{BREAK_MARGIN_INCHES, Breaks, delta_off, has_breaks, page_breaks};
use super::moving::carry_out;
use super::scope::{self, Closing, Piece};
use super::{Current, Problem, current};
use crate::draw::checked;
use crate::draw::page::written::write_and_settle;
use crate::draw::route::P;
use crate::stencil::number_text;

/// The tolerance of "overlap along an axis": boxes that only touch are in different columns. It is also how near a gap may be to [`LINE`] times the spacing and count as equal to it.
const TOUCH: f64 = 1.0e-9;

/// The widest gap, in spacings, that Auto Space closes with nothing selected ((i)): 4, the boundary included.
pub(super) const LINE: f64 = 4.0;

/// What [`autospace`] did.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Spaced {
    /// The shapes spaced.
    pub shapes: usize,
    /// The shapes that moved.
    pub moved: usize,
    /// The distances used between columns and between rows, in drawing units.
    pub gap: (f64, f64),
    /// How many columns and rows the shapes made.
    pub columns: usize,
    pub rows: usize,
    /// The shapes on a locked layer that were left (the first of them).
    pub locked: Vec<u32>,
    /// The containers on a locked layer that were passed over.
    pub passed: Vec<u32>,
    /// How many shapes named are inside a group, and so are left to it.
    pub inside_groups: usize,
    /// Whether the document changed.
    pub changed: bool,
}

/// Which of the groups after the first close their gap to the spacing; the others keep theirs. The first group always stays.
#[derive(Clone, Copy, Debug)]
pub(super) enum Close<'a> {
    /// Every gap closes (a selection of loose shapes, (iii)).
    Every,
    /// A gap of at most [`LINE`] times the spacing closes ([`within_line`]), a wider one is kept (nothing selected, (i)).
    UpToLine,
    /// A group that holds an interval marked `true` closes, however wide its gap, and any other keeps its gap (a selection that holds a joined shape, (ii)); `marks[i]` is for
    /// `spans[i]`, and a missing mark is `false`.
    Marked(&'a [bool]),
}

/// Whether a gap of `gap` closes with nothing selected at a spacing of `spacing` ((i)): it is at most [`LINE`] times the spacing, or above it by no more than [`TOUCH`].
/// A gap below zero (boxes that overlap) closes. Not a number never closes.
pub(super) fn within_line(gap: f64, spacing: f64) -> bool {
    gap <= LINE * spacing + TOUCH
}

/// How far each interval goes along its axis so that the gaps between the groups of overlapping intervals that `close` closes are `gap`: the groups are made of the `spans` that overlap
/// and taken in order of their first edge; the first stays, each next one that closes is put `gap` after the one before it, and each that does not goes as far as the one before it,
/// keeping its gap. **The gaps are measured by the `reach` of the intervals** (an interval's reach is its span joined with its data graphic's; `reach[i]` is taken as
/// `spans[i]` where it is missing), as they are before the move. → the distance of each interval (in the order given) and the number of groups.
pub(super) fn spread(spans: &[(f64, f64)], reach: &[(f64, f64)], gap: f64, close: Close<'_>) -> (Vec<f64>, usize) {
    let mut order: Vec<usize> = (0..spans.len()).collect();
    order.shared_sort_by(|&a, &b| spans[a].0.total_cmp(&spans[b].0).then(a.cmp(&b)));
    let mut delta = vec![0.0_f64; spans.len()];
    let mut groups = 0;
    // The group being read: the last edge of its spans as they are now, its members; and, for the group before it, the last edge of its reach as it is now and how far it went.
    let mut group: Vec<usize> = Vec::new();
    let mut hi = 0.0_f64;
    let mut before: Option<(f64, f64)> = None;
    let finish = |group: &mut Vec<usize>, before: &mut Option<(f64, f64)>, groups: &mut usize, delta: &mut [f64]| {
        if group.is_empty() {
            return;
        }
        // The group's reach: from the first edge of its members' reaches to the last.
        let (mut lo, mut hi) = (f64::INFINITY, f64::NEG_INFINITY);
        for &i in group.iter() {
            let (a, b) = reach.get(i).or_else(|| spans.get(i)).copied().unwrap_or((0.0, 0.0));
            (lo, hi) = (lo.min(a), hi.max(b));
        }
        let shift = match *before {
            None => 0.0,
            Some((last, went)) => {
                let closes = match close {
                    Close::Every => true,
                    Close::UpToLine => within_line(lo - last, gap),
                    Close::Marked(marks) => group.iter().any(|&i| marks.get(i).copied().unwrap_or(false)),
                };
                if closes { (last + went + gap) - lo } else { went }
            }
        };
        for &i in group.iter() {
            if let Some(d) = delta.get_mut(i) {
                *d = shift;
            }
        }
        *before = Some((hi, shift));
        *groups += 1;
        group.clear();
    };
    for i in order {
        let (a, b) = spans[i];
        if group.is_empty() {
            hi = b;
        } else if a < hi - TOUCH {
            hi = hi.max(b);
        } else {
            finish(&mut group, &mut before, &mut groups, &mut delta);
            hi = b;
        }
        group.push(i);
    }
    finish(&mut group, &mut before, &mut groups, &mut delta);
    (delta, groups)
}

/// The distance each shape goes: along x by its column, along y by its row (a row is read from the top, so the topmost stays), and off the page breaks when asked. The columns and
/// rows are made of the shapes' own boxes, the gaps are kept between their boxes joined with their data graphics' (`Piece::extent`), and `closing` says which gaps close,
/// on each axis with its own spacing.
fn plan(nodes: &[Piece], gap: (f64, f64), closing: &Closing, avoid: Option<(&Breaks, f64)>) -> (Vec<P>, usize, usize) {
    let across: Vec<(f64, f64)> = nodes.iter().map(|n| (n.bounds().0, n.bounds().2)).collect();
    let across_reach: Vec<(f64, f64)> = nodes.iter().map(|n| (n.extent().0, n.extent().2)).collect();
    // Along y the topmost row stays and the others go down: the intervals are mirrored, so that the first of them is the top.
    let down: Vec<(f64, f64)> = nodes.iter().map(|n| (-n.bounds().3, -n.bounds().1)).collect();
    let down_reach: Vec<(f64, f64)> = nodes.iter().map(|n| (-n.extent().3, -n.extent().1)).collect();
    let marks: Vec<bool> = match closing {
        Closing::Around(selected) => nodes.iter().map(|n| selected.contains(&n.id)).collect(),
        Closing::UpToLine | Closing::Every => Vec::new(),
    };
    let close = match closing {
        Closing::UpToLine => Close::UpToLine,
        Closing::Around(_) => Close::Marked(&marks),
        Closing::Every => Close::Every,
    };
    let (dx, columns) = spread(&across, &across_reach, gap.0, close);
    let (dy, rows) = spread(&down, &down_reach, gap.1, close);
    let mut moves: Vec<P> = dx.iter().zip(&dy).map(|(x, y)| (*x, -*y)).collect();
    if let Some((breaks, margin)) = avoid.filter(|(b, _)| has_breaks(b)) {
        for (node, d) in nodes.iter().zip(moves.iter_mut()) {
            let moved = Piece { centre: (node.centre.0 + d.0, node.centre.1 + d.1), ..node.clone() };
            if let Some(extra) = delta_off(&moved, breaks, margin) {
                *d = (d.0 + extra.0, d.1 + extra.1);
            }
        }
    }
    (moves, columns, rows)
}

/// Spaces the shapes `ids` (`None`: those of the page that connectors join; a selection that holds a joined shape: the chains of its joined shapes, `scope::read_autospace`)
/// as one edit; one that moves nothing leaves the document as it was. `gap` is the distance between columns and between rows in drawing units;
/// each is the page's `AvenueSizeX` or `AvenueSizeY` when it is `None`.
pub fn autospace(doc: &mut Document, page: u32, ids: Option<&[u32]>, gap: (Option<f64>, Option<f64>)) -> Result<Spaced, Problem> {
    let before = doc.clone();
    let (scope, closing) = scope::read_autospace(doc, page, ids)?;
    let layout = current(doc, page)?;
    let gap = gap_of(&layout, gap)?;
    let (moves, columns, rows) = moves(doc, page, &layout, &scope.nodes, gap, &closing);
    let mut paths = Vec::new();
    for (node, d) in scope.nodes.iter().zip(&moves) {
        if d.0.abs() > 1.0e-9 || d.1.abs() > 1.0e-9 {
            paths.push((node.id, node.at.clone(), *d));
        }
    }
    let out = Spaced {
        shapes: scope.nodes.len(),
        moved: paths.len(),
        gap,
        columns,
        rows,
        passed: Vec::new(),
        locked: scope.locked.clone(),
        inside_groups: scope.inside_groups,
        changed: false,
    };
    let passed = carry_out(doc, page, &before, &paths, &[], false)?;
    Ok(Spaced { changed: *doc != before, passed, ..out })
}

/// The distances between columns and between rows a call asks for, in drawing units: each is the page's when it is `None`.
pub(super) fn gap_of(layout: &Current, asked: (Option<f64>, Option<f64>)) -> Result<P, Problem> {
    let gap = (asked.0.unwrap_or(layout.avenue.0), asked.1.unwrap_or(layout.avenue.1));
    for (name, v) in [("horizontal", gap.0), ("vertical", gap.1)] {
        if !(v.is_finite() && v >= 0.0) {
            return Err(Problem::bad(format!("the {name} space must be a number of at least 0")));
        }
        checked(name, v)?;
    }
    Ok(gap)
}

/// How far Auto Space moves each of the shapes `nodes`, and the number of columns and of rows they make ([`plan`]), off the page breaks when the page says so.
pub(super) fn moves(doc: &Document, page: u32, layout: &Current, nodes: &[Piece], gap: P, closing: &Closing) -> (Vec<P>, usize, usize) {
    let breaks = breaks_to_avoid(doc, page, layout);
    plan(nodes, gap, closing, breaks.as_ref().map(|(b, margin)| (b, *margin)))
}

/// The page breaks that no shape is left across, with the room left to them, when the page's `AvoidPageBreaks` is on; `None` for a page that cannot be printed as it is.
pub(super) fn breaks_to_avoid(doc: &Document, page: u32, layout: &Current) -> Option<(Breaks, f64)> {
    let breaks = layout.avoid_page_breaks.then(|| page_breaks(doc, page).ok()).flatten()?;
    Some((breaks, BREAK_MARGIN_INCHES * crate::draw::units_per_inch(doc, page)))
}

/// The space between shapes the page holds, in drawing units: `AvenueSizeX` and `AvenueSizeY`, or the root style's where it holds none.
pub fn spacing_of(doc: &Document, page: u32) -> Result<(f64, f64), Problem> {
    Ok(current(doc, page)?.avenue)
}

/// Spacing Options: writes `AvenueSizeX` and/or `AvenueSizeY` (drawing units, more than 0) and works out what reads them. → whether a cell changed.
pub fn set_spacing(doc: &mut Document, page: u32, horizontal: Option<f64>, vertical: Option<f64>) -> Result<bool, Problem> {
    let have = current(doc, page)?.avenue;
    let sheet = SheetRef::Page(page);
    let mut writes: Vec<(SheetRef, CellAddr, CellEdit)> = Vec::new();
    for (name, wanted, held) in [("AvenueSizeX", horizontal, have.0), ("AvenueSizeY", vertical, have.1)] {
        let Some(v) = wanted else { continue };
        if !(v.is_finite() && v > 0.0) {
            return Err(Problem::bad("a space between shapes must be a number more than 0"));
        }
        checked(name, v)?;
        if (v - held).abs() > 1.0e-9 {
            writes.push((sheet.clone(), CellAddr::direct(name), CellEdit::Value(Value::from_text(&number_text(v)))));
        }
    }
    if writes.is_empty() {
        return Ok(false);
    }
    write_and_settle(doc, page, writes)?;
    Ok(true)
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/relayout/spacing/tests.rs"]
mod tests;
