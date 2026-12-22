//! The arithmetic of a doubling and a halving: portions, places, generations, the rows after a halving, the formulas of a new point and the successor
//! of a removed one (`docs/commands/draw.md`, "Connection points:
//! double and halve"). Nothing here reads a document: the functions take numbers and give numbers or text, so each can be checked on its own.
//!
//! * Portions and places: [`new_places`] puts a point in the middle, by arc length, of every portion of an edge; [`doubling_adds`] counts them and
//!   [`fits`] holds the sum to the cap.
//! * Generations: [`next_generation`] for a doubling, and [`halving_picks`] for a halving, which never takes an original (generation 0).
//! * Rows and formulas: [`close_gaps`] after a halving; [`blend`] gives a new point's formula over the ends of its edge, and [`share_text`] writes a
//!   share as the masters do.

use super::MAX_POINTS_PER_SHAPE;
use crate::stencil::number_text;

/// How close two distances may be to be as near: a removed point's successor then goes by the connector's other end, then by the lower row.
const TIE: f64 = 1.0e-9;

/// One end of a straight edge on one axis, as the formula of its cell says.
#[derive(Clone, Debug, PartialEq)]
pub struct EndAxis {
    /// The end as a share of the box, where it is one: the formula `Width` or `Width*k` (`Height` on the other axis), the constant 0, a constant share of a relative row.
    pub share: Option<f64>,
    /// The end as a plain length, where its cell holds no formula.
    pub plain: Option<f64>,
    /// How a formula names the cell the end is read from (`Geometry1.X2`), where it is a cell of a row, and whether that row is relative (its cells are shares of the box).
    pub cell: Option<(String, bool)>,
    /// What the end is now, in the shape's own units.
    pub value: f64,
}

/// What a new point's cell holds: the formula (none for a constant) and its value.
#[derive(Clone, Debug, PartialEq)]
pub struct Blended {
    pub formula: Option<String>,
    pub value: f64,
}

/// A point that may take the connectors of a removed point.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Candidate {
    /// The row, by its number before the halving.
    pub ix: u32,
    /// Where it is in the shape's own frame.
    pub place: (f64, f64),
    /// Where it is on the page.
    pub page: (f64, f64),
}

impl EndAxis {
    /// An end read from the cell `name` of a row: its formula text (none for a constant), its value, whether the row is relative (its cell is a share of the box), `of` the
    /// box's size name on this axis and `size` that size.
    pub fn of_cell(formula: Option<&str>, value: f64, relative: bool, of: &str, size: f64, name: String) -> EndAxis {
        let cell = Some((name, relative));
        match (formula.map(str::trim), relative) {
            // A relative row's cell is a share of the box; a constant is the share.
            (None, true) => EndAxis { share: Some(value), plain: None, cell, value: value * size },
            (Some(text), true) => EndAxis { share: text.parse::<f64>().ok().filter(|k| k.is_finite()), plain: None, cell, value: value * size },
            (None, false) => EndAxis { share: (value == 0.0).then_some(0.0), plain: Some(value), cell, value },
            (Some(text), false) => EndAxis { share: share_of(text, of), plain: None, cell, value },
        }
    }

    /// An end that is a number the row's constructor holds: a share of the box when `is_share`, else a plain length.
    pub(crate) fn of_number(number: f64, is_share: bool, size: f64) -> EndAxis {
        if is_share {
            EndAxis { share: Some(number), plain: None, cell: None, value: number * size }
        } else {
            EndAxis { share: (number == 0.0).then_some(0.0), plain: Some(number), cell: None, value: number }
        }
    }
}

/// How many points a doubling of an edge with `points` of them makes (§3.2): the middle of every portion, so an open edge's N become 2N + 1 (it gains N + 1), a closed edge's N
/// become 2N (it gains N), and a closed edge with none gets two, its start and halfway round.
pub fn doubling_adds(closed: bool, points: u32) -> u32 {
    match (closed, points) {
        (false, n) => n.saturating_add(1),
        (true, 0) => 2,
        (true, n) => n,
    }
}

/// Whether a shape with `points` points can take `adds` more without passing [`MAX_POINTS_PER_SHAPE`].
pub fn fits(points: u32, adds: u32) -> bool {
    points.checked_add(adds).is_some_and(|total| total <= MAX_POINTS_PER_SHAPE)
}

/// The generation of the points a doubling makes on an edge whose newest is `newest` (0 when all its points are originals): one more, never 0, and `None` past 255.
pub fn next_generation(newest: u8) -> Option<u8> {
    newest.checked_add(1)
}

/// The newest generation among `gens` (0 is an original and is never newest): `None` when every point is an original.
pub fn newest_generation(gens: &[u8]) -> Option<u8> {
    gens.iter().copied().filter(|g| *g > 0).max()
}

/// For each of `gens`, whether a halving takes it: exactly the points of the newest generation, **never an original**, and none when every point is one.
pub fn halving_picks(gens: &[u8]) -> Vec<bool> {
    let newest = newest_generation(gens);
    gens.iter().map(|g| newest.is_some_and(|n| *g == n)).collect()
}

/// The middle of the portion from `a` to `b` along an edge.
pub fn portion_middle(a: f64, b: f64) -> f64 {
    a + (b - a) / 2.0
}

/// The middle of the gap round a closed edge of `length` from `a` forward to `b` (past the start when `b` is not after `a`; a gap from a place to itself is the whole curve), in
/// `[0, length)`.
pub fn closed_middle(a: f64, b: f64, length: f64) -> f64 {
    let gap = if b > a { b - a } else { b - a + length };
    let middle = a + gap / 2.0;
    if middle >= length { middle - length } else { middle }
}

/// How far along an edge of `length` each point a doubling makes goes, in the order of the portions: `alongs` are the places of the edge's points in their order along it. An
/// open edge gives the middle of each of the N + 1 portions, a closed edge with points the middle of each of its N gaps (the last past the start), and a closed edge with none
/// its start and halfway round.
pub fn new_places(length: f64, closed: bool, alongs: &[f64]) -> Vec<f64> {
    if closed {
        if alongs.is_empty() {
            return vec![0.0, length / 2.0];
        }
        return (0..alongs.len())
            .filter_map(|i| {
                let a = *alongs.get(i)?;
                let b = *alongs.get((i + 1) % alongs.len())?;
                Some(closed_middle(a, b, length))
            })
            .collect();
    }
    let mut bounds = Vec::with_capacity(alongs.len() + 2);
    bounds.push(0.0);
    bounds.extend_from_slice(alongs);
    bounds.push(length);
    bounds.windows(2).filter_map(|pair| if let [a, b] = pair { Some(portion_middle(*a, *b)) } else { None }).collect()
}

/// The row a row takes once the rows of `removed` (sorted, each once) are taken away and the rows after them move up: `ix` less the removed rows before it, and `None` for a removed
/// row. A section numbered from 0 with no gap stays so.
pub fn close_gaps(removed: &[u32], ix: u32) -> Option<u32> {
    let before = removed.partition_point(|r| *r < ix);
    if removed.get(before) == Some(&ix) {
        return None;
    }
    ix.checked_sub(u32::try_from(before).ok()?)
}

/// `k` rounded to the nine places a written share has.
pub fn rounded(k: f64) -> f64 {
    let r = (k * 1.0e9).round() / 1.0e9;
    if r.is_finite() { r } else { 0.0 }
}

/// A share `k` of the box (`of` is `Width` or `Height`) as a cell's formula, written as the masters write one: `None` for 0 (the cell is the constant 0), `of` for 1, else
/// `of*<k>` with nine places.
pub fn share_text(of: &str, k: f64) -> Option<String> {
    let k = rounded(k);
    if k == 0.0 {
        None
    } else if k == 1.0 {
        Some(of.to_owned())
    } else {
        Some(format!("{of}*{}", number_text(k)))
    }
}

/// `text` as a share of `of`: `Width` is 1 and `Width*<number>` that number (a plain decimal, no other form).
fn share_of(text: &str, of: &str) -> Option<f64> {
    if text == of {
        return Some(1.0);
    }
    let number = text.strip_prefix(of)?.strip_prefix('*')?;
    let plain = number.bytes().all(|b| b.is_ascii_digit() || b == b'.' || b == b'-');
    plain.then(|| number.parse::<f64>().ok()).flatten().filter(|k| k.is_finite())
}

/// The cell of a new point at the share `t` of a straight edge from the end `a` to the end `b` on one axis: both ends shares of the box `of` (of size `size`)
/// give a share, both plain lengths a constant, and anything else a formula over the cells of the two ends (`Geometry1.X2+(Geometry1.X3-Geometry1.X2)*0.25`, inside
/// `Width*(...)` where both ends are cells of relative rows).
pub fn blend(a: &EndAxis, b: &EndAxis, t: f64, of: &str, size: f64) -> Blended {
    let mix = |x: f64, y: f64| (1.0 - t) * x + t * y;
    if let (Some(ka), Some(kb)) = (a.share, b.share) {
        let k = rounded(mix(ka, kb));
        return Blended { formula: share_text(of, k), value: k * size };
    }
    if let (Some(pa), Some(pb)) = (a.plain, b.plain) {
        return Blended { formula: None, value: mix(pa, pb) };
    }
    let value = mix(a.value, b.value);
    // One end that is not a cell of a row (a vertex of a constructor) is written as its number.
    let term = |end: &EndAxis, absolute: bool| match &end.cell {
        Some((name, relative)) if *relative && absolute => format!("({of}*{name})"),
        Some((name, _)) => name.clone(),
        None => number_text(end.value),
    };
    let both_relative = [a, b].iter().all(|e| e.cell.as_ref().is_some_and(|(_, relative)| *relative));
    let t_text = number_text(t);
    if both_relative {
        let (ta, tb) = (term(a, false), term(b, false));
        return Blended { formula: Some(format!("{of}*({ta}+({tb}-{ta})*{t_text})")), value };
    }
    let (ta, tb) = (term(a, true), term(b, true));
    Blended { formula: Some(format!("{ta}+({tb}-{ta})*{t_text}")), value }
}

/// The way out and the type of the points a doubling makes: the way out the edge's points all share (an edge with none, or whose ways differ, has none to take),
/// and the type they share, else 0.
pub(super) fn common_way_out(ways: &[(f64, f64)]) -> Option<(f64, f64)> {
    let first = *ways.first()?;
    ways.iter().all(|w| (w.0 - first.0).abs() <= TIE && (w.1 - first.1).abs() <= TIE).then_some(first)
}

/// The type the points of an edge share, else 0.
pub fn common_kind(kinds: &[f64]) -> f64 {
    match kinds.first() {
        Some(first) if kinds.iter().all(|k| (k - first).abs() <= TIE) => *first,
        _ => 0.0,
    }
}

/// The unit normal that points away from what a run encloses, at a place where the run goes `tangent` (a unit vector): to the right of the way it goes when the run turns
/// counterclockwise (`area` above 0), to the left when it turns clockwise.
pub fn outward(tangent: (f64, f64), area: f64) -> (f64, f64) {
    if area >= 0.0 { (tangent.1, -tangent.0) } else { (-tangent.1, tangent.0) }
}

/// The successor of a removed point at `removed` (in the shape's frame) among `candidates`: the nearest; of two as near, the one nearer the connector's other end `toward` on
/// the page (when there is one to weigh); then the lower row.
pub fn successor(removed: (f64, f64), candidates: &[Candidate], toward: Option<(f64, f64)>) -> Option<Candidate> {
    let far = |c: &Candidate| (c.place.0 - removed.0).hypot(c.place.1 - removed.1);
    let best = candidates.iter().map(far).fold(f64::INFINITY, f64::min);
    if !best.is_finite() {
        return None;
    }
    let near: Vec<&Candidate> = candidates.iter().filter(|c| far(c) <= best + TIE).collect();
    let away = |c: &Candidate| toward.map_or(0.0, |w| (c.page.0 - w.0).hypot(c.page.1 - w.1));
    let closest = near.iter().map(|c| away(c)).fold(f64::INFINITY, f64::min);
    near.into_iter().filter(|c| away(c) <= closest + TIE).min_by_key(|c| c.ix).copied()
}

/// A length in inches as the millimetres a refusal tells: whole when it is, else one place.
pub fn millimetres(inches: f64) -> String {
    let mm = inches * 25.4;
    if (mm - mm.round()).abs() < 0.05 { format!("{}", mm.round()) } else { format!("{mm:.1}") }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/draw/connect/conn_points/layout/tests.rs"]
mod tests;
