//! An end that LibreOffice glued to another connector.
//!
//! A `draw:connector` whose `draw:start-shape` or `draw:end-shape` names another `draw:connector` is glued to it by LibreOffice, which puts the end
//! at the connector's own end or middle whatever the file says. The reference application never glues to the whole of a connector but to a
//! connection point it adds, so the reader does the same: the end is **point glue to a row at the place the file draws the end** (the form: plain
//! values in the target's frame, `DirX`, `DirY`, `Type` and `AutoGen` 0), in place of the whole-shape glue for a one-dimensional target.
//! [`resolve`] finds both of a pair in pass 1, takes a standard point at the end's place, else adds a row (at most [`MOST_ROWS`] to a connector), and
//! leaves the ends round a ring of connectors free. A connector with a `draw:transform` or `draw:glue-point` elements of its own is no target, and
//! the ends of a connector with a transform are not converted: they are glued to the whole of the shape.

use std::collections::{HashMap, HashSet};

/// How near a place may be to a point and be at it: a millionth of an inch.
const SAME: f64 = 1.0e-6;

/// The most rows one connector is given for the ends that name it: the model's own limit of rows in a `Connection` section. An end that would add a row past it is left to the whole of the
/// connector, as a reader that knew nothing of CONN-GLUE reads it (a file that names one connector from more places than that is no drawing, and the work stays in step with the file's size).
const MOST_ROWS: usize = 4_096;

/// What pass 1 saw of a modelled `draw:connector`.
#[derive(Clone, Debug)]
pub(crate) struct Seen<'t> {
    /// The element's address, as the walk numbers it.
    pub key: usize,
    /// Where the connector begins and ends in the file (y down), in inches.
    pub ends: [At; 2],
    /// The shapes the begin and the end name, if they do.
    pub names: [Option<&'t str>; 2],
    /// Whether the connector's frame is the line between its ends and its points are the four standard ones: no `draw:transform`, no `draw:glue-point` of its own.
    pub plain: bool,
}

/// The glue an end has instead of the whole of the connector it names: the target's model `ID` and the row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Row {
    pub target: u32,
    pub row: u32,
}

/// What pass 1's results make of the ends that name a connector.
#[derive(Debug, Default)]
pub(crate) struct Onto {
    /// The glue of each end that names a plain connector, by the address of the connector element and `true` for its begin.
    pub assigned: HashMap<(usize, bool), Row>,
    /// The places each target connector gets a row at, in the order of the file: the first is row 4.
    pub rows: HashMap<usize, Vec<At>>,
    /// The ends left free: they name a connector that, through its own ends, names the connector they belong to.
    pub free: HashSet<(usize, bool)>,
    /// The steps the search for rings took ([`crate::ReadWork::ring_steps`]).
    pub steps: u64,
}

/// What the search for rings found, and what it cost.
struct Rings {
    /// The connectors that lie on a ring, each with the number of its ring.
    on: HashMap<usize, usize>,
    /// How many rings the search has found: the number of the next one.
    rings: usize,
    /// The search's steps: each connector's visit once, each of its edges once, and each connector taken off the search's stack once.
    steps: u64,
}

/// What the search keeps of a connector it has entered.
#[derive(Clone, Copy)]
struct Entered {
    /// The place in the order the connectors were entered in.
    order: usize,
    /// The lowest `order` that this connector, or one entered from it, has an edge to while that one is still on the stack.
    low: usize,
    /// Where the connector sits on the stack of connectors not yet put in a part.
    place: usize,
    /// Whether the connector is still on that stack.
    open: bool,
}

/// A place in inches as the file gives it (y down).
pub(crate) type At = (f64, f64);

fn same(a: At, b: At) -> bool {
    (a.0 - b.0).abs() <= SAME && (a.1 - b.1).abs() <= SAME
}

/// The first standard row of a connector `from` the place `at` is at: 1 at the begin, 0 at the middle, 3 at the end.
fn standard_row(seen: &Seen<'_>, at: At) -> Option<u32> {
    let [begin, end] = seen.ends;
    let middle = ((begin.0 + end.0) / 2.0, (begin.1 + end.1) / 2.0);
    if same(at, middle) {
        Some(0)
    } else if same(at, begin) {
        Some(1)
    } else if same(at, end) {
        Some(3)
    } else {
        None
    }
}

/// The glue of every end of `seen` that names a plain connector. `by_name` finds an element by the name an end gives, and `id_of` the model `ID` of
/// an element that the page models.
///
/// The end keeps the place its `svg:x1` or `svg:x2` and `svg:y1` or `svg:y2` give, on the connector or off it. A connector read from a file has the
/// four standard points of its frame (rows 0 to 3, which for its line are its begin (row 1), its middle (rows 0 and 2) and its end (row 3)): an
/// end within [`SAME`] inch of one takes the first, and an end at the place of a row an earlier end added takes that row. Any other place adds a row,
/// numbered from 4 in the order of the file, and no connector is given more than [`MOST_ROWS`]: an end past that is glued to the whole of the
/// connector. Both of a pair are found here, in pass 1, so that the connector read first holds the row's number and the target, read before or after,
/// holds the row. Ends that name each other round a ring of connectors would make cells that read each other: they are left free at the file's place,
/// with a warning; the rings are the strongly connected parts of the connectors that name each other, found in one search that looks at each
/// connector and each end once.
#[expect(clippy::cast_possible_truncation, reason = "a finite coordinate's rounded value saturates at i64's range")]
pub(crate) fn resolve<'t>(seen: &[Seen<'t>], by_name: &HashMap<&'t str, usize>, id_of: impl Fn(usize) -> Option<u32>) -> Onto {
    let mut out = Onto::default();
    if seen.is_empty() {
        return out;
    }
    // Where each added row is, by the connector and the place to a millionth of an inch: one look finds an end's row, whatever the number of ends (a list searched for each end would be quadratic).
    let mut placed: HashMap<(usize, i64, i64), usize> = HashMap::new();
    let plain: HashMap<usize, &Seen<'t>> = seen.iter().map(|s| (s.key, s)).collect();
    // Which connector each connector's ends hang on: the edges of the graph a loop is looked for in.
    let mut edges: HashMap<usize, Vec<usize>> = HashMap::new();
    for g in seen.iter().filter(|s| s.plain) {
        for (at, begin) in [(g.ends[0], true), (g.ends[1], false)] {
            let Some(name) = g.names[usize::from(!begin)] else { continue };
            let Some(&key) = by_name.get(name) else { continue };
            let Some(target) = plain.get(&key).filter(|t| t.plain && t.key != g.key) else { continue };
            let Some(target_id) = id_of(target.key) else { continue };
            let row = match standard_row(target, at) {
                Some(row) => row,
                None => {
                    if !(at.0.is_finite() && at.1.is_finite()) {
                        continue;
                    }
                    let cell = (target.key, (at.0 / SAME).round() as i64, (at.1 / SAME).round() as i64);
                    let at_row = match placed.get(&cell) {
                        Some(row) => *row,
                        None => {
                            let held = out.rows.entry(target.key).or_default();
                            if held.len() >= MOST_ROWS {
                                continue;
                            }
                            held.push(at);
                            placed.insert(cell, held.len().saturating_sub(1));
                            held.len().saturating_sub(1)
                        }
                    };
                    4u32.saturating_add(u32::try_from(at_row).unwrap_or(u32::MAX))
                }
            };
            out.assigned.insert((g.key, begin), Row { target: target_id, row });
            let list = edges.entry(g.key).or_default();
            if !list.contains(&target.key) {
                list.push(target.key);
            }
        }
    }
    // A connector that is on a ring of connectors: its ends that name a connector of the same ring are free.
    let Rings { on: rings, steps, .. } = on_a_ring(&edges);
    out.steps = steps;
    if !rings.is_empty() {
        for g in seen {
            for begin in [true, false] {
                let Some(name) = g.names[usize::from(!begin)] else { continue };
                let Some(&target) = by_name.get(name) else { continue };
                let same_ring = rings.get(&g.key).zip(rings.get(&target)).is_some_and(|(a, b)| a == b);
                if same_ring && out.assigned.remove(&(g.key, begin)).is_some() {
                    out.free.insert((g.key, begin));
                }
            }
        }
    }
    out
}

/// The connectors that lie on a ring of `edges` (a connector that reaches itself): the connectors of each strongly connected part of two or more, and one that has an edge to itself,
/// found by Tarjan's search with its own stack, so that each connector and each edge is looked at once and no input makes it recurse.
fn on_a_ring(edges: &HashMap<usize, Vec<usize>>) -> Rings {
    let mut found = Rings { on: HashMap::new(), rings: 0, steps: 0 };
    let mut entered: HashMap<usize, Entered> = HashMap::new();
    let mut open: Vec<usize> = Vec::new();
    for &start in edges.keys() {
        if entered.contains_key(&start) {
            continue;
        }
        // Each entry of the path is a connector and the next of its edges to follow.
        let mut path: Vec<(usize, usize)> = Vec::new();
        enter(start, &mut entered, &mut open, &mut path);
        while let Some(&(node, at)) = path.last() {
            found.steps = found.steps.saturating_add(1);
            let Some(next) = edges.get(&node).and_then(|list| list.get(at)).copied() else {
                path.pop();
                let low = close(node, edges, &mut entered, &mut open, &mut found);
                if let Some(&(parent, _)) = path.last() {
                    lower(&mut entered, parent, low);
                }
                continue;
            };
            if let Some(top) = path.last_mut() {
                top.1 = top.1.saturating_add(1);
            }
            match entered.get(&next).copied() {
                None => enter(next, &mut entered, &mut open, &mut path),
                Some(seen) if seen.open => lower(&mut entered, node, seen.order),
                Some(_) => {}
            }
        }
    }
    found
}

/// The search enters `node`: it is the next in the order, on top of the stack and of the path.
fn enter(node: usize, entered: &mut HashMap<usize, Entered>, open: &mut Vec<usize>, path: &mut Vec<(usize, usize)>) {
    let order = entered.len();
    entered.insert(node, Entered { order, low: order, place: open.len(), open: true });
    open.push(node);
    path.push((node, 0));
}

/// Brings the `low` of `node` down to `to`, if that is lower.
fn lower(entered: &mut HashMap<usize, Entered>, node: usize, to: usize) {
    if let Some(e) = entered.get_mut(&node) {
        e.low = e.low.min(to);
    }
}

/// The search has followed every edge of `node`: if nothing it reached is entered before it, the connectors above it on the stack and it are one part, taken off the stack, and the part
/// is a ring when it holds two or more or `node` has an edge to itself. Gives the `low` of `node`.
fn close(node: usize, edges: &HashMap<usize, Vec<usize>>, entered: &mut HashMap<usize, Entered>, open: &mut Vec<usize>, found: &mut Rings) -> usize {
    let Some(me) = entered.get(&node).copied() else { return usize::MAX };
    if me.low == me.order {
        let part = open.split_off(me.place.min(open.len()));
        found.steps = found.steps.saturating_add(part.len() as u64);
        for member in &part {
            if let Some(e) = entered.get_mut(member) {
                e.open = false;
            }
        }
        if part.len() >= 2 || edges.get(&node).is_some_and(|list| list.contains(&node)) {
            let number = found.rings;
            found.rings = found.rings.saturating_add(1);
            for member in part {
                found.on.insert(member, number);
            }
        }
    }
    me.low
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/read/elements/onto/tests.rs"]
mod tests;
