//! A connector's end glued to another connector or a line, at a place on it.
//!
//! The rules are in `docs/commands/connectors.md`, "Glue to a connector or a line": the place on the target's drawn path, the
//! `Connection` row appended to the target's own section, the refusals, [`MAX_ROWS`] points among them
//! and the following. An edit that changes the target's route or frame places each glued row of plain values
//! again at its share of the path, before the connectors glued to it are routed, in rounds.

mod drawn_path;

pub(crate) use drawn_path::DrawnPath;

use std::collections::{BTreeSet, HashMap, HashSet};
use std::sync::Arc;

use diacraft_calc::Changes;
use diacraft_doc::{
    Cell, CellAddr, CellEdit, CellName, Document, FormulaSlot, Owner, Row, RowKey, Rows, Section, SectionKey, ShapeRef, SheetRef, Source, Value,
    section_class,
};

use crate::draw::connectors::TO_PART_BASE;
use crate::draw::read::Reader;
use crate::draw::reroute::ToRoute;
use crate::draw::route::{P, distance};
use crate::draw::scan::{Located, find_named, scan_every};
use crate::draw::{Problem, page_index, require_shape, shape_mut, write_cells};
use crate::stencil::number_text;

/// The most rows a connector's or a line's `Connection` section holds, added ones and its master's together: the draw.io reader's own limit.
pub(crate) const MAX_ROWS: usize = 4_096;

/// The most rounds of followers one edit makes: a chain longer than this is routed in its last round together.
pub(in crate::draw) const MAX_ROUNDS: usize = 64;

/// How far a place may be from a connection point and be at it, in inches.
const SAME_POINT: f64 = 1.0e-6;

/// How far a row may be from where it should be and be left where it is, in inches.
const SAME_PLACE: f64 = 1.0e-9;

// ------------------------------------------------------------------------------------------------------------------------------------------------ following

/// How far an end may be from where it was and be there: a ten-millionth of an inch.
const SAME_END: f64 = 1.0e-7;

/// A place on a one-dimensional shape that an end is glued to: where it is on the page, the connection point it is (if the shape has one there), and else the place in the shape's frame
/// that a row is added at.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(in crate::draw) struct Spot {
    pub at: P,
    pub index: Option<u32>,
    pub local: P,
}

/// What placing the rows of a round did: the cells written, the shapes whose rows were looked at (the followers glued to them are routed after), and those whose rows were written.
pub(in crate::draw) struct Placed {
    pub changed: Cells,
    pub targets: BTreeSet<u32>,
    pub moved: BTreeSet<u32>,
}

/// How the rows of a connector or a line that ends are glued to are placed again after an edit, and the order its followers are routed in.
pub(in crate::draw) struct Follow {
    /// The ends glued to a point of each shape: target, then the connectors that hold an end on it.
    on: HashMap<u32, Vec<u32>>,
    /// The shapes each connector's ends are glued to by a point.
    from: HashMap<u32, Vec<u32>>,
    /// The one-dimensional shapes the edit changed, whose rows are placed in the first round.
    changed: BTreeSet<u32>,
    /// The connectors routed or placed in the rounds so far, and those that wait for a round.
    pub done: HashSet<u32>,
    /// The connectors that follow a shape the edit changed, through any number of connectors: the ones whose ends may move after they are routed.
    affected: HashSet<u32>,
    /// The ends each of them had when it was routed last: begin x and y, end x and y.
    routed_ends: HashMap<u32, [f64; 4]>,
}

/// The cells an edit wrote.
type Cells = Vec<(SheetRef, CellAddr)>;

impl Follow {
    /// The follower pass of an edit that changed the shapes `interest` (the shapes it named and every connector it tries to route), or `None` when no connector is glued to a
    /// point of a one-dimensional shape among them: one pass over the page's `Connect` rows asks, and builds nothing until one is found.
    pub(in crate::draw) fn new(doc: &Document, page: u32, located: &Located, interest: &BTreeSet<u32>) -> Option<Follow> {
        let p = doc.page(page)?;
        let reader = Reader::new(doc);
        let one_d: BTreeSet<u32> = interest.iter().copied().filter(|id| located.get(id).is_some_and(|at| takes_places(&reader, at))).collect();
        let glued = |c: &diacraft_doc::Connect| {
            c.to_part.is_some_and(|part| part >= TO_PART_BASE) && matches!(c.from_cell.as_deref(), Some("BeginX" | "BeginY" | "EndX" | "EndY"))
        };
        if one_d.is_empty() || !p.connects.iter().any(|c| glued(c) && one_d.contains(&c.to_sheet)) {
            return None;
        }
        let mut on: HashMap<u32, Vec<u32>> = HashMap::new();
        let mut from: HashMap<u32, Vec<u32>> = HashMap::new();
        for c in p.connects.iter().filter(|c| glued(c) && c.from_sheet != c.to_sheet) {
            let ons = on.entry(c.to_sheet).or_default();
            if !ons.contains(&c.from_sheet) {
                ons.push(c.from_sheet);
            }
            let froms = from.entry(c.from_sheet).or_default();
            if !froms.contains(&c.to_sheet) {
                froms.push(c.to_sheet);
            }
        }
        // The connectors that hang, on a point of a connector that hangs, on a point of a changed one: a round routes each after what it hangs on, and the end of one can still move once a later
        // round has moved a connector it hangs on through (a frame that moves moves its rows).
        let mut affected: HashSet<u32> = HashSet::new();
        let mut queue: Vec<u32> = one_d.iter().copied().collect();
        while let Some(target) = queue.pop() {
            for follower in on.get(&target).into_iter().flatten() {
                if affected.insert(*follower) {
                    queue.push(*follower);
                }
            }
        }
        Some(Follow { on, from, changed: one_d, done: HashSet::new(), affected, routed_ends: HashMap::new() })
    }

    /// Notes the ends the connectors of `ids` that follow the edit have now: they were just routed.
    pub(in crate::draw) fn note_routed(&mut self, doc: &Document, page: u32, ids: &[u32]) {
        for id in ids.iter().filter(|id| self.affected.contains(*id)) {
            if let Some(ends) = ends_of(doc, page, *id) {
                self.routed_ends.insert(*id, ends);
            }
        }
    }

    /// The connectors for the round that comes next: the followers of the shapes whose rows were looked at ([`Follow::followers_of`]), and those routed before whose ends are not where they
    /// were when they were routed (a shape they hang on moved after, with no row of it written).
    pub(in crate::draw) fn next_round(&self, doc: &Document, page: u32, targets: &BTreeSet<u32>, moved: &BTreeSet<u32>) -> BTreeSet<u32> {
        let mut out = self.followers_of(targets, moved);
        out.extend(
            self.routed_ends
                .iter()
                .filter(|(id, was)| ends_of(doc, page, **id).is_some_and(|now| now.iter().zip(was.iter()).any(|(a, b)| (a - b).abs() > SAME_END)))
                .map(|(id, _)| *id),
        );
        out
    }

    /// Whether any connector has an end on a point of shape `id`.
    fn has_followers(&self, id: u32) -> bool {
        self.on.contains_key(&id)
    }

    /// `pending` split into the connectors to route in this round and those that wait: one waits while a shape its ends are glued to is itself waiting (or is to be routed in this round
    /// too). When every one waits (a loop a file holds) all are routed together.
    pub(in crate::draw) fn split(&self, pending: Vec<ToRoute>) -> (Vec<ToRoute>, Vec<ToRoute>) {
        let ids: HashSet<u32> = pending.iter().map(|next| next.id).collect();
        let waits = |next: &ToRoute| {
            self.from.get(&next.id).is_some_and(|targets| targets.iter().any(|t| *t != next.id && ids.contains(t) && !self.done.contains(t)))
        };
        let (ready, later): (Vec<ToRoute>, Vec<ToRoute>) = pending.into_iter().partition(|next| !waits(next));
        if ready.is_empty() { (later, Vec::new()) } else { (ready, later) }
    }

    /// The connectors whose ends are on a point of a shape of `targets`, for the follower round that comes next: those not routed yet, and **those routed already when the rows of the shape
    /// they are on moved** (`moved`, the shapes whose rows the placing wrote): a connector that an earlier round routed because its other end moved has its end elsewhere now.
    pub(in crate::draw) fn followers_of(&self, targets: &BTreeSet<u32>, moved: &BTreeSet<u32>) -> BTreeSet<u32> {
        let mut out = BTreeSet::new();
        for t in targets {
            for g in self.on.get(t).into_iter().flatten() {
                if g != t && (!self.done.contains(g) || moved.contains(t)) {
                    out.insert(*g);
                }
            }
        }
        out
    }

    /// Places the rows of the connectors and lines in `routed` (and, in the first round, the shapes the edit changed) again: each row of plain values that an end is
    /// glued to goes to the same share of the new path that it had of the old, in `before`. → the cells written, the shapes whose rows were looked at, which the followers glued to
    /// them are routed after, and those whose rows were written.
    pub(in crate::draw) fn place(
        &mut self,
        doc: &mut Document,
        before: &Document,
        page: u32,
        routed: &[u32],
        first: bool,
    ) -> Result<Placed, Problem> {
        let mut targets: BTreeSet<u32> = routed.iter().copied().filter(|id| self.has_followers(*id)).collect();
        if first {
            targets.extend(self.changed.iter().copied().filter(|id| self.has_followers(*id)));
        }
        self.done.extend(routed.iter().copied());
        let (changed, moved) = place_rows(doc, before, page, &targets)?;
        Ok(Placed { changed, targets, moved })
    }
}

/// The lines a one-dimensional shape at `at` is held on by the formulas line glue writes: the one its begin is held on and the one its end is.
fn held_lines(reader: &Reader<'_>, at: &ShapeRef) -> [Option<u32>; 2] {
    let sheet = SheetRef::Shape(at.clone());
    let formula = |name: &str| {
        reader
            .resolver()
            .resolve(&sheet, &CellAddr::direct(name))
            .and_then(|found| found.formula.cell)
            .and_then(|cell| cell.formula.text())
            .map(str::to_owned)
    };
    [("BeginX", "BeginY"), ("EndX", "EndY")].map(|(x, y)| crate::draw::line_glue::held_on(&formula(x)?, &formula(y)?))
}

/// Whether the ends of connector `target` are glued, directly or through other connectors, to `connector`: a loop, if `connector` were glued to `target`. One pass over the page's `Connect`
/// rows builds the map, and the formulas of line glue hold an end on a line as a row does; the walk visits each shape once. The target is looked for by itself, and a walk that goes on asks
/// one walk of the page for every shape by its `ID`: a search from the top of the page for each would cost the shapes walked times the shapes of the page.
pub(in crate::draw) fn hangs_on(doc: &Document, page: u32, target: u32, connector: u32) -> bool {
    let Some(p) = doc.page(page) else { return false };
    let reader = Reader::new(doc);
    let mut next: HashMap<u32, Vec<u32>> = HashMap::new();
    for c in p.connects.iter() {
        next.entry(c.from_sheet).or_default().push(c.to_sheet);
    }
    let mut seen: HashSet<u32> = HashSet::new();
    let mut stack = vec![target];
    // Made when a second shape is looked for. `None` in it for a page past the model's limit, where each shape is looked for by itself.
    let mut every: Option<Option<HashMap<u32, ShapeRef>>> = None;
    while let Some(id) = stack.pop() {
        if id == connector {
            return true;
        }
        if seen.insert(id) {
            stack.extend(next.get(&id).into_iter().flatten().copied());
            let at = if seen.len() == 1 {
                reader.find(page, id)
            } else {
                match every.get_or_insert_with(|| scan_every(doc, page).ok()) {
                    Some(all) => all.get(&id).cloned(),
                    None => reader.find(page, id),
                }
            };
            if let Some(at) = at {
                stack.extend(held_lines(&reader, &at).into_iter().flatten());
            }
        }
    }
    false
}

/// Whether the shape at `at` is one that an end is glued to at a place of its path: a connector or another one-dimensional shape, or **a line the Line tool drew** (and an arc or a stroke,
/// which are open paths too): a shape with no members whose first path is open. `NoFill` is only a hint: an outline with no fill may still be closed. A box, a group and any shape whose path
/// is closed are refused.
pub(in crate::draw) fn takes_places(reader: &Reader<'_>, at: &ShapeRef) -> bool {
    let sheet = SheetRef::Shape(at.clone());
    if reader.is_one_d(&sheet) {
        return true;
    }
    if !reader.doc().shape(at).is_some_and(|shape| shape.children.is_empty())
        || reader.addr_number(&sheet, &CellAddr::in_section("Geometry", Some(0), "NoFill")) == 0.0
    {
        return false;
    }
    DrawnPath::of(reader, at, 1.0).is_some_and(|path| path.pieces.first().is_some_and(|piece| piece.first() != piece.last()))
}

/// Refuses, in words, to glue connector `connector` to the connector or line `id` when that is itself or hangs on it: the two would hang on each other.
fn loop_refused(reader: &Reader<'_>, page: u32, id: u32, connector: Option<u32>) -> Result<(), Problem> {
    let Some(connector) = connector else { return Ok(()) };
    if connector == id {
        return Err(Problem::bad("a connector's end is not glued to its own line"));
    }
    if hangs_on(reader.doc(), page, id, connector) {
        return Err(Problem::bad(format!(
            "shape {id} hangs on connector {connector} (an end of it is glued to it, directly or through other connectors): gluing connector {connector} to it would make a loop"
        )));
    }
    Ok(())
}

/// What bars every new end of connector `except` from shape `id` (at `at`), before a place on it is looked for: its layers allow no glue, or it
/// is a connector or a line that would hang on itself ([`loop_refused`]).
pub(in crate::draw) fn barred(reader: &Reader<'_>, page: u32, id: u32, at: &ShapeRef, except: Option<u32>) -> Result<(), Problem> {
    if let Some(layer) = crate::draw::layers::glue_barred(reader.worked(), page, at) {
        return Err(Problem::bad(crate::draw::layers::glue_words(id, &layer)));
    }
    if takes_places(reader, at) { loop_refused(reader, page, id, except) } else { Ok(()) }
}

/// The place of the one-dimensional shape `id` (at `at`) that an end let go near `toward` is glued to: the point of its path nearest `toward` (its middle when there is
/// nothing to face), or the connection point it has there. `connector` is the connector being glued, which T may not be and may not hang on.
pub(in crate::draw) fn spot(
    reader: &Reader<'_>,
    page: u32,
    id: u32,
    at: &ShapeRef,
    toward: Option<P>,
    connector: Option<u32>,
) -> Result<Spot, Problem> {
    let sheet = SheetRef::Shape(at.clone());
    if !takes_places(reader, at) {
        return Err(Problem::bad(format!("shape {id} is not a connector or a line: a place is glued to on a connector or a line only")));
    }
    loop_refused(reader, page, id, connector)?;
    let k = crate::draw::units_per_inch(reader.doc(), page);
    let path = DrawnPath::of(reader, at, k)
        .ok_or_else(|| Problem::failed(format!("the path of shape {id} cannot be read, so no place on it is glued to")))?;
    let middle = path.at(path.length() / 2.0);
    let wanted =
        toward.filter(|p| p.0.is_finite() && p.1.is_finite()).or(middle).ok_or_else(|| Problem::failed(format!("shape {id} has no path")))?;
    let (place, _) = path.nearest(wanted).ok_or_else(|| Problem::failed(format!("shape {id} has no path")))?;
    let points = reader.connection_points(at);
    if let Some(held) = points.iter().find(|p| distance((p.x, p.y), place) <= SAME_POINT * k) {
        return Ok(Spot { at: (held.x, held.y), index: Some(held.index), local: (0.0, 0.0) });
    }
    if points.len() >= MAX_ROWS {
        return Err(Problem::bad(format!("shape {id} holds {MAX_ROWS} connection points already: no more is added to it")));
    }
    let local = reader.pose(&sheet).down(reader.point_from_page(at, place));
    if !(local.0.is_finite() && local.1.is_finite()) {
        return Err(Problem::failed(format!("shape {id} has no frame to put a point in")));
    }
    Ok(Spot { at: place, index: None, local })
}

fn length_cell(n: f64) -> Cell {
    Cell::constant(Value::from_text(&number_text(n))).with_unit("IN")
}

fn zero_cell() -> Cell {
    Cell::constant(Value::from_text("0"))
}

/// The number the next row of the `Connection` section of the shape at `at` takes: past every row the section holds, its own and those a master or a style gives, a
/// row that marks an inherited point as deleted among them (a row written over such a number is not read). And, when the sheet deleted the section it is given, the rows
/// that keep the given ones deleted while the section holds a row of the sheet's own again.
fn next_row(reader: &Reader<'_>, at: &ShapeRef) -> (u32, Vec<Arc<Row>>) {
    let sheet = SheetRef::Shape(at.clone());
    let key = SectionKey::new("Connection", None);
    let layers = reader.resolver().lookup_layers(&sheet, section_class("Connection")).unwrap_or_default();
    let sections = layers.iter().filter_map(|(source, layer)| Some((matches!(source, Source::Local), layer.section(&key)?)));
    let (mut deleted, mut last, mut given) = (false, None, Vec::new());
    for (local, section) in sections {
        deleted |= local && section.del;
        for row in section.rows.iter() {
            last = last.max(row.ix);
            if !local {
                given.push(Arc::new(Row { del: true, ix: row.ix, name: row.name.clone(), ..Row::default() }));
            }
        }
    }
    let points = reader.connection_points(at).iter().map(|p| p.index).max();
    let next = last.max(points).map_or(0, |last| last.saturating_add(1));
    (next, if deleted { given } else { Vec::new() })
}

/// The row an end is glued to, added to shape `id`'s own `Connection` section at `local` (the form: plain values, `DirX`, `DirY`, `Type` and `AutoGen` 0). `gone` are
/// the rows that stand deleted in a section the sheet takes back ([`next_row`]).
fn append_row(doc: &mut Document, page: u32, path: &[u32], ix: u32, local: P, gone: Vec<Arc<Row>>) -> Result<(), Problem> {
    let mut row = Row { ix: Some(ix), ..Row::default() };
    for (name, cell) in [
        ("X", length_cell(local.0)),
        ("Y", length_cell(local.1)),
        ("DirX", zero_cell()),
        ("DirY", zero_cell()),
        ("Type", zero_cell()),
        ("AutoGen", zero_cell()),
    ] {
        row.put_cell(&CellName::new(name), cell).map_err(|e| Problem::failed(format!("the connection point cannot be put on the connector: {e}")))?;
    }
    let shape = shape_mut(doc, page, path).ok_or_else(|| Problem::failed("the connector went away"))?;
    let mut counted = shape.counted_sheet();
    let held = counted.sheet.sections.iter().position(|s| s.name.as_str() == "Connection" && s.ix.is_none());
    let mut section = match held.and_then(|i| counted.sheet.sections.get(i)) {
        Some(section) if !section.del => Section::clone(section),
        _ => Section::new("Connection", None),
    };
    let mut rows: Vec<Arc<Row>> = section.rows.iter().cloned().chain(gone).collect();
    rows.push(Arc::new(row));
    section.replace_rows(Rows::from(rows));
    let section = Arc::new(section);
    match held.and_then(|i| counted.sheet.sections.get_mut(i)) {
        Some(slot) => *slot = section,
        None => {
            counted.push_section(section);
        }
    }
    Ok(())
}

/// The connection point of shape `shape` that an end at `at` (on the page) is glued to: the one the shape has there already (within 1E-6 inch), else a row appended at `local`, with
/// the next number. For an end whose row was not there when its spot was worked out (a second end of one connector, let go at the place of the first).
pub(in crate::draw) fn point_at(doc: &mut Document, page: u32, shape: u32, at: P, local: P) -> Result<u32, Problem> {
    let path = require_shape(doc, page, shape)?;
    let k = crate::draw::units_per_inch(doc, page);
    let (next, gone) = {
        let reader = Reader::new(doc);
        let points = reader.connection_points(&path);
        if let Some(held) = points.iter().find(|p| distance((p.x, p.y), at) <= SAME_POINT * k) {
            return Ok(held.index);
        }
        if points.len() >= MAX_ROWS {
            return Err(Problem::bad(format!("shape {shape} holds {MAX_ROWS} connection points already: no more is added to it")));
        }
        next_row(&reader, &path)
    };
    append_row(doc, page, &path.path, next, local, gone)?;
    Ok(next)
}

/// The begin and the end of the connector `id` on `page`, as its cells hold them: `None` for a shape that is not there.
fn ends_of(doc: &Document, page: u32, id: u32) -> Option<[f64; 4]> {
    let sheet = SheetRef::Shape(doc.find_shape(Owner::Page(page), id)?);
    let reader = Reader::new(doc);
    Some(["BeginX", "BeginY", "EndX", "EndY"].map(|name| reader.number(&sheet, name)))
}

/// Whether the cell holds a plain value: no formula of its own and no marker for an inherited one.
fn plain(cell: &Cell) -> bool {
    matches!(cell.formula, FormulaSlot::Absent) && cell.value.is_some()
}

/// The `IX`es of the rows of the shape at `at` that hold plain values in `X` and `Y` in the shape's own `Connection` section.
fn own_plain_rows(doc: &Document, at: &ShapeRef) -> BTreeSet<u32> {
    let Some(shape) = doc.shape(at) else { return BTreeSet::new() };
    let Some(section) = shape.sheet.sections.iter().find(|s| s.name.as_str() == "Connection" && s.ix.is_none()) else { return BTreeSet::new() };
    section
        .rows
        .iter()
        .filter(|row| !row.del)
        .filter_map(|row| {
            let ix = row.ix?;
            let held = |name: &str| row.cells.get(&CellName::new(name)).is_some_and(plain);
            (held("X") && held("Y")).then_some(ix)
        })
        .collect()
}

/// The `IX`es of the points of shape `id` that an end is glued to, from the page's `Connect` rows.
fn glued_rows(doc: &Document, page: u32, ids: &BTreeSet<u32>) -> HashMap<u32, BTreeSet<u32>> {
    let mut out: HashMap<u32, BTreeSet<u32>> = HashMap::new();
    if let Some(p) = doc.page(page) {
        for c in p.connects.iter() {
            if let Some(index) = c.to_part.and_then(|part| part.checked_sub(TO_PART_BASE))
                && ids.contains(&c.to_sheet)
            {
                out.entry(c.to_sheet).or_default().insert(index);
            }
        }
    }
    out
}

/// Whether the ends of the shape `at` are where `old` has them swapped: the edit reversed it.
fn reversed(reader: &Reader<'_>, at: &ShapeRef, old: &Reader<'_>, was: &ShapeRef, tolerance: f64) -> bool {
    let (now, then) = (SheetRef::Shape(at.clone()), SheetRef::Shape(was.clone()));
    let ends = |r: &Reader<'_>, s: &SheetRef| ((r.number(s, "BeginX"), r.number(s, "BeginY")), (r.number(s, "EndX"), r.number(s, "EndY")));
    let ((begin, end), (was_begin, was_end)) = (ends(reader, &now), ends(old, &then));
    distance(was_begin, was_end) > tolerance && distance(begin, was_end) <= tolerance && distance(end, was_begin) <= tolerance
}

/// Places again the rows of plain values that an end is glued to, on each of `targets` that is a one-dimensional shape on the page before and now. → the cells written, and the shapes they
/// belong to.
fn place_rows(doc: &mut Document, before: &Document, page: u32, targets: &BTreeSet<u32>) -> Result<(Cells, BTreeSet<u32>), Problem> {
    if targets.is_empty() || before.page(page).is_none() {
        return Ok((Vec::new(), BTreeSet::new()));
    }
    let k = crate::draw::units_per_inch(doc, page);
    let rows = glued_rows(doc, page, targets);
    let mut writes: Vec<(SheetRef, CellAddr, CellEdit)> = Vec::new();
    let mut moved: BTreeSet<u32> = BTreeSet::new();
    {
        let (now, then) = (Reader::new(doc), Reader::new(before));
        let wanted: HashSet<u32> = targets.iter().copied().collect();
        let old = find_named(before, page, &wanted)?;
        for id in targets {
            let (Some(at), Some(was)) = (page_index::find_shape(doc, page, *id), old.get(id).cloned()) else { continue };
            let sheet = SheetRef::Shape(at.clone());
            if !takes_places(&now, &at) {
                continue;
            }
            let own = own_plain_rows(doc, &at);
            let wanted: Vec<u32> = rows.get(id).into_iter().flatten().copied().filter(|ix| own.contains(ix)).collect();
            if wanted.is_empty() {
                continue;
            }
            let (Some(old_path), Some(new_path)) = (DrawnPath::of(&then, &was, k), DrawnPath::of(&now, &at, k)) else { continue };
            let swapped = reversed(&now, &at, &then, &was, SAME_POINT * k);
            let (was_points, now_points) = (then.connection_points(&was), now.connection_points(&at));
            let pose = now.pose(&sheet);
            for ix in wanted {
                let (Some(was_row), Some(now_row)) = (was_points.iter().find(|p| p.index == ix), now_points.iter().find(|p| p.index == ix)) else {
                    continue;
                };
                let Some(share) = old_path.share((was_row.x, was_row.y)) else { continue };
                let share = if swapped { 1.0 - share } else { share };
                let Some(place) = new_path.at(share * new_path.length()) else { continue };
                if distance(place, (now_row.x, now_row.y)) <= SAME_PLACE * k {
                    continue;
                }
                let local = pose.down(now.point_from_page(&at, place));
                if !(local.0.is_finite() && local.1.is_finite()) {
                    continue;
                }
                for (name, value) in [("X", local.0), ("Y", local.1)] {
                    writes.push((sheet.clone(), CellAddr::in_row("Connection", None, RowKey::Ix(ix), name), CellEdit::Cell(length_cell(value))));
                }
                moved.insert(*id);
            }
        }
    }
    if writes.is_empty() {
        return Ok((Vec::new(), BTreeSet::new()));
    }
    let changed: Vec<(SheetRef, CellAddr)> = writes.iter().map(|(sheet, addr, _)| (sheet.clone(), addr.clone())).collect();
    write_cells(doc, writes)?;
    Ok((changed, moved))
}

/// Places again the rows of plain values that ends are glued to, on each of `targets` that is a connector or a line on the page before and now (Reverse Ends, which routes its own followers).
pub(in crate::draw) fn place_again(
    doc: &mut Document,
    before: &Document,
    page: u32,
    targets: &BTreeSet<u32>,
) -> Result<Vec<(SheetRef, CellAddr)>, Problem> {
    place_rows(doc, before, page, targets).map(|(changed, _)| changed)
}

/// The changes a placing of rows made, for the recalculation that brings the ends glued to them up to date.
pub(in crate::draw) fn changes_of(changed: Vec<(SheetRef, CellAddr)>) -> Changes {
    Changes { cells: changed, only_if_read: true, ..Changes::default() }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/connect/connector_glue/tests.rs"]
mod tests;
