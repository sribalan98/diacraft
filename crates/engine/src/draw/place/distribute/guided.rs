//! The guides that hold a distribution: one for each shape, the inner ones following the two outer ones (`docs/commands/shapes.md`
//! "Distributing"; ours for the formulas).
//!
//! Each shape is held to its guide by the cells of `snap/hold.rs`, and a hold it had on that axis is let go of. The first and the
//! last guide have numbers for their places and each guide between them a formula of those two, so moving an outermost guide moves, by recalculation,
//! every guide between and the shape held to it. A shape that cannot be held (turned or flipped, a line, a member of a group, a guarded pin, or one a
//! move lock kept off its guide) stays where it is and is listed, and its guide is still made.

use std::collections::HashSet;
use std::sync::Arc;

use diacraft_doc::{CellAddr, CellEdit, Document, Owner, SheetRef, Value};

use super::{Along, Done, Layout, Way, spread};
use crate::draw::{Problem, ShapesMoved, units_per_inch, write_cells};
use crate::snap::guides::{GuideInfo, add_guides};
use crate::snap::hold::{hold_each, holds_across};
use crate::snap::{Anchor, Axis, Hold};
use crate::stencil::number_text;

/// What a distribution with guides did.
#[derive(Debug, Default, Clone, PartialEq)]
pub(crate) struct Guided {
    /// How many shapes moved, and the shapes the move locks held.
    pub moved: ShapesMoved,
    /// The `ID`s of the guides made, in the order of the shapes along the axis.
    pub guides: Vec<u32>,
    /// The `ID`s of the shapes held to their guides.
    pub held: Vec<u32>,
    /// The `ID`s of the shapes that took part and are not held.
    pub loose: Vec<u32>,
}

/// Distributes the shapes `ids` of a page along `along` by `way` (see [`super::distribute_shapes`]) and adds the guides that hold them, their `ID`s above
/// `above` (the session's floor, `Session::id_floor`). Nothing is added when the page cannot take a guide for each shape.
pub(crate) fn distribute_with_guides(doc: &mut Document, page: u32, ids: &[u32], along: Along, way: Way, above: u32) -> Result<Guided, Problem> {
    let axis = if along == Along::Horizontal { Axis::X } else { Axis::Y };
    // Down the page the measuring is turned over: the guides' places are the keys with their sign changed, and the low edge is the top one.
    let sign = if along == Along::Horizontal { 1.0 } else { -1.0 };
    // What holds the shapes across the axis stays: the move may release a shape whole, and the holds are made again with the new ones.
    let across = if axis == Axis::X { Axis::Y } else { Axis::X };
    let kept = holds_across(doc, page, &ids.iter().copied().collect(), across);
    let Done { moved, layout } = spread(doc, page, ids, along, way)?;
    let anchor = match (way, along) {
        (Way::Low, Along::Horizontal) | (Way::High, Along::Vertical) => Anchor::Low,
        (Way::Middle | Way::Spacing, _) => Anchor::Middle,
        (Way::High, Along::Horizontal) | (Way::Low, Along::Vertical) => Anchor::High,
    };
    let k = units_per_inch(doc, page);
    let (lines, behind) = guide_lines(&layout, way);
    let ats: Vec<f64> = lines.iter().map(|line| sign * line / k).collect();
    let made = add_guides(doc, page, axis, &ats, above)?;
    follow_the_outer_two(doc, page, axis, sign, (lines.as_slice(), behind.as_slice()), &made)?;
    let mut pairs: Vec<(u32, Hold)> = layout.order.iter().zip(&made).map(|(s, g)| (s.id, Hold { guide: g.id, axis, anchor, line: g.at })).collect();
    let taking: HashSet<u32> = layout.order.iter().map(|s| s.id).collect();
    pairs.extend(kept.into_iter().filter(|(id, _)| taking.contains(id)));
    let held = hold_each(doc, page, &pairs)?.held;
    let loose = layout.order.iter().map(|s| s.id).filter(|id| !held.contains(id)).collect();
    Ok(Guided { moved, guides: made.iter().map(|g| g.id).collect(), held, loose })
}

/// Where the guides stand, in drawing units and in the turned-over measure of the layout, and what each inner guide's formula adds before its own share: along the edges
/// and the middles the guides stand at the lines the shapes were put on and nothing is added; for equal gaps they stand at the middles of the boxes, and what is added before guide `k`
/// is half the size of each box and half the size of its neighbour, over the pairs before it.
fn guide_lines(layout: &Layout, way: Way) -> (Vec<f64>, Vec<f64>) {
    if way != Way::Spacing {
        return (layout.keys.clone(), layout.before.clone());
    }
    let lines = layout.order.iter().zip(&layout.keys).map(|(shape, low)| low + shape.size() / 2.0).collect();
    let mut behind = Vec::with_capacity(layout.order.len());
    let mut added = 0.0;
    for (i, shape) in layout.order.iter().enumerate() {
        if let Some(before) = i.checked_sub(1).and_then(|j| layout.order.get(j)) {
            added += (before.size() + shape.size()) / 2.0;
        }
        behind.push(added);
    }
    (lines, behind)
}

/// Gives each inner guide of `made` its pin as a formula of the first and the last, with the value it holds. `places` is where the guides stand and what the formula
/// adds before each ([`guide_lines`]).
fn follow_the_outer_two(doc: &mut Document, page: u32, axis: Axis, sign: f64, places: (&[f64], &[f64]), made: &[GuideInfo]) -> Result<(), Problem> {
    let (Some(first), Some(last)) = (made.first(), made.last()) else { return Ok(()) };
    let (lines, behind) = places;
    let cell = if axis == Axis::X { "PinX" } else { "PinY" };
    let steps = made.len().saturating_sub(1);
    let sizes = sign * behind.last().copied().unwrap_or(0.0);
    let mut writes = Vec::with_capacity(made.len());
    for (i, ((guide, line), added)) in made.iter().zip(lines).zip(behind).enumerate() {
        if i == 0 || i + 1 == made.len() {
            continue;
        }
        let at = doc.find_shape(Owner::Page(page), guide.id).ok_or_else(|| Problem::failed("the guide went away"))?;
        let (f, l) = (first.id, last.id);
        let text =
            format!("Sheet.{f}!{cell}{}+{i}*(Sheet.{l}!{cell}-Sheet.{f}!{cell}{})/{steps}", length_term(sign * *added, '+'), length_term(sizes, '-'));
        let edit = CellEdit::Formula { formula: Arc::new(diacraft_formula::parse(&text)), value: Some(Value::from_text(&number_text(sign * *line))) };
        writes.push((SheetRef::Shape(at), CellAddr::direct(cell), edit));
    }
    write_cells(doc, writes)
}

/// The term of a formula that adds (`sign` is `+`) or takes off (`-`) the length `n` in drawing units, as `+1.5 DL`; nothing for a length of 0.
fn length_term(n: f64, sign: char) -> String {
    let (sign, n) = if n < 0.0 { (if sign == '+' { '-' } else { '+' }, -n) } else { (sign, n) };
    if n == 0.0 { String::new() } else { format!("{sign}{} DL", number_text(n)) }
}
