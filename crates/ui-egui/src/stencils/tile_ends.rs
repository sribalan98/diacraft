//! The line ends and the pattern of a tile.
//!
//! The tile of a one-dimensional master of DiaCraft's own is a short line with the marks its cells resolve to, as `stencil.list` gives
//! them ([`Ends`]); the window knows no master by name. What is drawn, and how, is:
//! each mark is the kind in the box, with its tip on the end vertex; the
//! line stops short of a solid or hollow mark, follows the pattern and never dashes a mark; a custom end is
//! number 4, and pattern 0 is drawn solid. On a tile the unit `S` is [`UNIT`] of the figure's longest side, whatever the line's
//! weight, made smaller when two marks would take more than `MARKS_SHARE` of a short line, and the colours are the stencil ink and fill
//! tokens alone.

mod mark;
mod piece;

use mark::Mark;
pub(crate) use piece::paint;
use piece::{Piece, mark};

use serde_json::Value;

use crate::edit::geom::{self, P};

/// A mark's unit `S` on a tile, as a share of the figure's longest side: the Triangle (number 4, 2 `S` long and 2 across) is 0.18 of the line long, as the head of the
/// Data Flow's tile always was.
pub const UNIT: f64 = 0.09;

/// The most of a line the two marks may take together; past it `S` is made smaller, so that a short line keeps a shaft between a long diamond and a crow's foot.
const MARKS_SHARE: f64 = 0.6;

/// How far inside the back of a solid mark the line stops, in units of `S` (the line runs under a solid mark, so that no seam shows).
const OVERLAP: f64 = 0.1;

/// The most open paths of a figure that get marks.
const MAX_LINES: usize = 16;

/// The ends and the pattern a one-dimensional master has: `stencil.list`'s `ends`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ends {
    /// `BeginArrow`: 0 for none, 1 to 45, or 254 for a master used as the end.
    pub begin: u8,
    /// `EndArrow`.
    pub end: u8,
    /// `LinePattern`: 1 solid, 2 to 23 the patterns of the table.
    pub pattern: u8,
}

// ---- the marks ------------------------------------------------------------------------------------------------------------------------------

// ---- the marks on a line ---------------------------------------------------------------------------------------------------------------

/// What the marks of a figure's lines are made of, in the figure's own units.
#[derive(Debug, Default, PartialEq)]
pub(crate) struct Decor {
    /// Solid marks: closed polygons (the first point repeated at the end, as a figure's areas have it) and the triangles that fill them.
    pub fills: Vec<(Vec<P>, Vec<[usize; 3]>)>,
    /// Hollow and open marks, as polylines; a hollow one repeats its first point at the end.
    pub strokes: Vec<Vec<P>>,
}

impl Ends {
    /// No marks and a solid line: what a one-dimensional master has when the list says nothing.
    pub(crate) const PLAIN: Ends = Ends { begin: 0, end: 0, pattern: 1 };

    /// The ends of a master in an answer of `stencil.list`; nothing in it is trusted. `None` for an entry that is not an object with the three numbers, a number
    /// that is no byte is 0 (no mark), and a pattern past 23 is a solid line.
    pub(crate) fn read(entry: &Value) -> Option<Ends> {
        let byte = |key: &str| entry.get(key).and_then(Value::as_u64).and_then(|n| u8::try_from(n).ok());
        entry.as_object()?;
        let pattern = byte("pattern").filter(|p| (1..=23).contains(p)).unwrap_or(1);
        Some(Ends { begin: byte("begin").unwrap_or(0), end: byte("end").unwrap_or(0), pattern })
    }
}

fn sub(a: P, b: P) -> P {
    (a.0 - b.0, a.1 - b.1)
}

fn length(v: P) -> f64 {
    v.0.hypot(v.1)
}

/// The unit vector from `from` toward the first of `others` that is not on it: the way the line runs from a vertex, which is where a mark's body lies. `None` for a line that
/// has no direction there, or whose points are not numbers.
fn direction<'a>(from: P, others: impl Iterator<Item = &'a P>) -> Option<P> {
    others.map(|p| sub(*p, from)).find(|v| length(*v) > 1.0e-9).filter(|v| length(*v).is_finite()).map(|v| (v.0 / length(v), v.1 / length(v)))
}

/// The two ends of an open path and the way it runs from each (toward the path): `((first, last), (from the first, from the last))`. `None` for a path that has no
/// direction at an end.
fn axes(line: &[P]) -> Option<((P, P), (P, P))> {
    let (first, last) = (line.first().copied()?, line.last().copied()?);
    Some(((first, last), (direction(first, line.iter().skip(1))?, direction(last, line.iter().rev().skip(1))?)))
}

/// The length of a polyline.
fn path_length(line: &[P]) -> f64 {
    line.windows(2).map(|w| w.first().zip(w.get(1)).map_or(0.0, |(a, b)| length(sub(*b, *a)))).sum()
}

/// `line` with `start` taken off its beginning and `end` off its finish, measured along it. Empty when they take it all.
fn trimmed(line: &[P], start: f64, end: f64) -> Vec<P> {
    let total = path_length(line);
    let (from, to) = (start.max(0.0), total - end.max(0.0));
    let room = to - from;
    if room.is_nan() || room <= 1.0e-9 {
        return Vec::new();
    }
    let mut out: Vec<P> = Vec::with_capacity(line.len());
    let mut walked = 0.0;
    for pair in line.windows(2) {
        let (Some(a), Some(b)) = (pair.first().copied(), pair.get(1).copied()) else { continue };
        let leg = length(sub(b, a));
        if leg <= 0.0 {
            continue;
        }
        let at = |d: f64| (a.0 + (b.0 - a.0) * (d / leg), a.1 + (b.1 - a.1) * (d / leg));
        let (lo, hi) = ((from - walked).clamp(0.0, leg), (to - walked).clamp(0.0, leg));
        if hi > lo {
            if out.is_empty() {
                out.push(at(lo));
            }
            out.push(at(hi));
        }
        walked += leg;
    }
    out
}

/// `mark` drawn with its tip at `tip`, its body lying back along `back` (a unit vector), `s` long to the unit: its pieces added to `decor`.
fn place(mark: &Mark, s: f64, tip: P, back: P, decor: &mut Decor) {
    let across = (-back.1, back.0);
    let map = |(x, y): (f64, f64)| (tip.0 + back.0 * x * s + across.0 * y * s, tip.1 + back.1 * x * s + across.1 * y * s);
    for piece in &mark.pieces {
        let mut points: Vec<P> = piece.points().iter().map(|p| map(*p)).collect();
        match piece {
            Piece::Open(_) => decor.strokes.push(points),
            Piece::Hollow(_) | Piece::Solid(_) => {
                if let Some(first) = points.first().copied() {
                    points.push(first);
                }
                if matches!(piece, Piece::Solid(_)) {
                    let triangles = geom::triangulate(&points);
                    decor.fills.push((points, triangles));
                } else {
                    decor.strokes.push(points);
                }
            }
        }
    }
}

/// Puts the marks `ends` names on the open paths of `lines`, and shortens each path where its line stops under a mark. A path with no direction (every point on
/// one) is left as it is, with no mark, and so is every path past the [`MAX_LINES`]th. The pattern is not the marks' business: [`paint`] draws it.
pub(crate) fn decorate(lines: &mut Vec<Vec<P>>, ends: Ends) -> Decor {
    let mut decor = Decor::default();
    let (begin, end) = (mark(ends.begin), mark(ends.end));
    if begin.is_none() && end.is_none() {
        return decor;
    }
    let (room_begin, room_end) = (begin.as_ref().map_or(0.0, Mark::room), end.as_ref().map_or(0.0, Mark::room));
    let mut out: Vec<Vec<P>> = Vec::with_capacity(lines.len());
    for (n, line) in std::mem::take(lines).into_iter().enumerate() {
        let Some(((first, last), (toward_begin, toward_end))) = axes(&line).filter(|_| n < MAX_LINES) else {
            out.push(line);
            continue;
        };
        // One unit for the path: the most that the marks may take of it, shared by their room.
        let room = room_begin + room_end;
        let s = if room > 0.0 { UNIT.min(MARKS_SHARE * path_length(&line) / room) } else { UNIT };
        let stop = |m: &Option<Mark>| m.as_ref().map_or(0.0, |m| (m.stop - if m.solid_back() { OVERLAP } else { 0.0 }).max(0.0) * s);
        if let Some(m) = &begin {
            place(m, s, first, toward_begin, &mut decor);
        }
        if let Some(m) = &end {
            place(m, s, last, toward_end, &mut decor);
        }
        let shaft = trimmed(&line, stop(&begin), stop(&end));
        if shaft.len() >= 2 {
            out.push(shaft);
        }
    }
    *lines = out;
    decor
}

// ---- the pattern -----------------------------------------------------------------------------------------------------------------------

#[cfg(test)]
#[path = "../../../../unit-tests/crates/ui-egui/src/stencils/tile_ends/tests.rs"]
mod tests;
