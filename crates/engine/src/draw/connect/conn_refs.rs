//! Every reference to a shape's connection rows, kept when rows move or go:
//! the page's `Connect` rows (point glue, `ToPart` 100 plus `IX`, and a shape's own outward point,
//! `FromPart` 100 or more) and the formulas that name a row (`Sheet.9!Connections.DirY12`, `Connections.Row_3.X`).
//!
//! For a [`RowMap`], [`renumber_page`] walks every cell of the page once and rewrites each reference in the formula text (`diacraft_calc::row_refs`),
//! triggers and formulas with no `Connections` left alone, and [`renumber_connects`] renumbers the `Connect` rows; the marker
//! `User.DiaCraftAddedPoints` is renumbered by `conn_marker`. A removed row's references go to the successor the caller chose ([`RowMap::glue_end`]
//! for an end that chooses for itself); a row with no successor that something names is refused in words. The walk is bounded by a [`ScanWork`]
//! ([`MAX_SCAN_CELLS`], [`MAX_SCAN_BYTES`], [`MAX_RENUMBERED_ENDS`]), plans every edit before it makes one, and copies only what it changes.

mod at;
mod fate;
mod place;
mod scan_work;
mod walk;

pub use fate::Fate;
pub use place::Place;
pub use scan_work::{MAX_RENUMBERED_ENDS, MAX_SCAN_BYTES, MAX_SCAN_CELLS, ScanWork};

use std::cell::Cell as Flag;
use std::collections::HashMap;
use std::sync::Arc;

use diacraft_calc::row_refs::{self, CONNECTIONS, RowName, RowRefError, RowTarget};
use diacraft_doc::{Cell, CellName, Connect, Connects, Document, MAX_SHAPE_DEPTH, ShapeList, ShapeRef, Sheet};
use diacraft_sort::SharedSort as _;

use self::at::At;
use self::walk::Walk;
use crate::draw::conn_marker::{self, Found};
use crate::draw::connectors::TO_PART_BASE;
use crate::draw::{Problem, Which, page_mut, require_page, require_shape, shape_mut};

/// The most rows a [`RowMap`] holds: a section's rows at most.
pub const MAX_MAPPED_ROWS: usize = 65_536;

/// What a refusal of the walk says when it ran past its cells or its bytes.
const TOO_MANY: &str = "the page holds too many formulas to look through for references to the points";

/// One old row of the map: its `IX` (or its place, for a section keyed by name), its name if it has one, and its fate.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RowEntry {
    pub index: u32,
    pub name: Option<String>,
    pub fate: Fate,
}

/// What a reference to a row becomes.
enum Mapped {
    Leave,
    To(RowName),
    Gone,
}

/// What a glued end's row becomes.
enum Moved {
    Same,
    To(u32),
    Gone,
}

/// For every row of a shape's `Connection` section before a change, what became of it. Rows the map does not list are rows the shape never had.
#[derive(Clone, Debug)]
pub struct RowMap {
    /// The rows by old `IX`.
    entries: Vec<RowEntry>,
    /// The place in `entries` of the lowest row of each name as the row spells it, and (`folded`) of each name in lower case, so that a name is found in any case with the
    /// exact spelling and then the lower `IX` winning, by one look at each and not a scan of the rows that share the name.
    exact: HashMap<String, usize>,
    folded: HashMap<String, usize>,
    /// The row an end of a connector chose for itself when its own row goes: by connector and by the begin (true) or the end (false), the row's new `IX`.
    ends: HashMap<(u32, bool), u32>,
    identity: bool,
}

/// What [`renumber_page`] did.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Renumbered {
    /// The formula cells rewritten, not counting the marker.
    pub formulas: usize,
    /// Of those, the cells of a connector's end (`BeginX`, `BeginY`, `EndX`, `EndY`): the glue's own formulas, which a caller counts apart from the other references.
    pub end_cells: usize,
    /// The marker's terms renumbered.
    pub terms_moved: usize,
    /// The marker's terms dropped: those of removed rows, and those that named no row, a row twice or a generation of 0.
    pub terms_dropped: usize,
}

/// One end of a connector that went to another row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EndMoved {
    /// The connector (the `Connect` row's `FromSheet`).
    pub connector: u32,
    /// Which end, by the cell the row names; `None` for a row that names another.
    pub which: Option<Which>,
    /// The shape whose point it is glued to.
    pub shape: u32,
    /// The row's `IX` before and after.
    pub from: u32,
    pub to: u32,
}

/// What [`renumber_connects`] did.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Connected {
    /// The ends glued to a row of the shape that is now glued to another, in the page's order.
    pub ends: Vec<EndMoved>,
    /// The `Connect` rows of the shape's own outward points (`FromPart` 100 or more) that were rewritten.
    pub own_side: usize,
}

/// What a text became under a map.
enum Text {
    Same,
    New(String),
    Gone,
}

/// Where a cell is in a sheet, to find it again when it is written.
#[derive(Clone, Copy, Debug)]
enum Spot {
    Direct,
    Section(usize),
    Row(usize, usize),
}

/// A formula to write, and where.
struct Edit {
    spot: Spot,
    name: CellName,
    formula: String,
}

/// The edits of a whole page, found before any is made.
#[derive(Default)]
struct Plan {
    /// By the path of the shape.
    shapes: Vec<(Vec<u32>, Vec<Edit>)>,
    page: Vec<Edit>,
    formulas: usize,
    end_cells: usize,
}

/// One side of a `Connect` row that names a row of the shape, after it is renumbered: its part and its cell together, and the row's `IX` before and after.
struct Side {
    part: u32,
    cell: Option<Arc<str>>,
    from: u32,
    to: u32,
}

impl RowMap {
    /// A map of these rows. Refused in words for more than [`MAX_MAPPED_ROWS`] and for one row listed twice.
    pub fn new(mut entries: Vec<RowEntry>) -> Result<RowMap, Problem> {
        if entries.len() > MAX_MAPPED_ROWS {
            return Err(Problem::bad(format!("the row map holds more than {MAX_MAPPED_ROWS} rows")));
        }
        entries.shared_sort_by_key(|e| e.index);
        if let Some(twice) = entries.windows(2).find_map(|pair| match pair {
            [a, b] if a.index == b.index => Some(a.index),
            _ => None,
        }) {
            return Err(Problem::bad(format!("the row map names row {twice} twice")));
        }
        let identity = entries.iter().all(|e| matches!(e.fate, Fate::Kept(to) if to == e.index));
        // The rows are in `IX` order, so the first row of a name is the lowest.
        let (mut exact, mut folded): (HashMap<String, usize>, HashMap<String, usize>) = (HashMap::new(), HashMap::new());
        for (at, name) in entries.iter().enumerate().filter_map(|(at, e)| e.name.as_ref().map(|name| (at, name))) {
            exact.entry(name.clone()).or_insert(at);
            folded.entry(name.to_ascii_lowercase()).or_insert(at);
        }
        Ok(RowMap { entries, exact, folded, ends: HashMap::new(), identity })
    }

    /// Whether no row moves or goes: a doubling, which only appends. No reference changes, and the walk is not made.
    pub fn is_identity(&self) -> bool {
        self.identity
    }

    /// The rows of the map, by old `IX`.
    pub fn rows(&self) -> &[RowEntry] {
        &self.entries
    }

    /// The end `which` of connector `connector`, glued to a row that goes, is glued to the row now at `to` and not to the successor of the row (two connectors on
    /// one removed point, each to the neighbour on its own side). It says nothing of a row that stays.
    pub fn glue_end(&mut self, connector: u32, which: Which, to: u32) {
        self.ends.insert((connector, which == Which::Begin), to);
    }

    fn entry_at(&self, index: u32) -> Option<&RowEntry> {
        self.entries.binary_search_by_key(&index, |e| e.index).ok().and_then(|at| self.entries.get(at))
    }

    /// The row named `name` in any letter case: the exact spelling first, then the lowest `IX`. One look at the exact spellings, and one at the spellings in lower
    /// case, however many rows share the name: a section may hold 65,536 rows of one name, and a formula may name it in any case as often as its bytes allow.
    fn entry_named(&self, name: &str) -> Option<&RowEntry> {
        let exact = self.exact.get(name);
        crate::tally::draw::named_look();
        let at = match exact {
            Some(at) => Some(at),
            None => {
                crate::tally::draw::named_look();
                // A name with no capital is its own lower case; any other costs the copy of the name the formula's scan has just been charged for.
                if name.bytes().any(|b| b.is_ascii_uppercase()) { self.folded.get(&name.to_ascii_lowercase()) } else { self.folded.get(name) }
            }
        };
        at.and_then(|at| self.entries.get(*at))
    }

    /// The entry a reference to `row` names: by number, by name (a bare reference is row 1).
    fn entry_of(&self, row: &RowName) -> Option<&RowEntry> {
        match row {
            RowName::Number(n) => n.checked_sub(1).and_then(|ix| self.entry_at(ix)),
            RowName::Name(name) => self.entry_named(name),
            RowName::Default => self.entry_at(0),
        }
    }

    /// The row an end of connector `end.0` chose for itself, if it did.
    fn chosen(&self, end: Option<(u32, Which)>) -> Option<u32> {
        let (connector, which) = end?;
        self.ends.get(&(connector, which == Which::Begin)).copied()
    }

    /// What a reference in a formula to `row` becomes. A row that stays keeps its name when it moves; a row that goes takes the end's own choice if the formula is
    /// a cell of an end that made one, else its successor's.
    fn formula_row(&self, row: &RowName, end: Option<(u32, Which)>) -> Mapped {
        let Some(entry) = self.entry_of(row) else { return Mapped::Leave };
        match &entry.fate {
            Fate::Kept(to) if *to == entry.index => Mapped::Leave,
            Fate::Kept(to) => match (row, row_number(*to)) {
                (RowName::Name(_), _) | (_, None) => Mapped::Leave,
                (_, Some(number)) => Mapped::To(RowName::Number(number)),
            },
            Fate::Removed(successor) => match (self.chosen(end), successor) {
                (Some(to), _) => row_number(to).map_or(Mapped::Gone, |number| Mapped::To(RowName::Number(number))),
                (None, Some(place)) => Mapped::To(place.row_name()),
                (None, None) => Mapped::Gone,
            },
        }
    }

    /// What the row at `index` (a `ToPart` less 100) becomes for a glued end.
    fn part_row(&self, index: u32, end: Option<(u32, Which)>) -> Moved {
        let Some(entry) = self.entry_at(index) else { return Moved::Same };
        match &entry.fate {
            Fate::Kept(to) if *to == entry.index => Moved::Same,
            Fate::Kept(to) => Moved::To(*to),
            Fate::Removed(successor) => match (self.chosen(end), successor) {
                (Some(to), _) => Moved::To(to),
                (None, Some(place)) => Moved::To(place.index),
                (None, None) => Moved::Gone,
            },
        }
    }

    /// `row` as the marker's reading has it: the spelling the map has it in (a number as written, a name as the row spells it) and the row it is, by the `IX` the map gives
    /// it, so that `Connections.X1` and `Connections.Tally.X` are the one row when row 0 is named `Tally`.
    fn canonical(&self, row: &RowName) -> Option<Found> {
        let entry = self.entry_of(row)?;
        let spelling = match row {
            RowName::Number(n) => RowName::Number(*n),
            RowName::Name(_) => RowName::Name(entry.name.clone()?),
            RowName::Default => return None,
        };
        Some(Found { spelling, identity: entry.index })
    }

    /// The row a marker's term names after the change: the same row at its new number, or `None` for a row that goes (its term is dropped, never mapped).
    fn marker_row(&self, row: &RowName) -> Option<RowName> {
        let entry = self.entry_of(row)?;
        match (&entry.fate, row) {
            (Fate::Kept(_), RowName::Name(_)) => Some(row.clone()),
            (Fate::Kept(to), _) => row_number(*to).map(RowName::Number),
            (Fate::Removed(_), _) => None,
        }
    }
}

/// The number a formula gives the row at `index`: its `IX` plus one. `None` for the largest `IX`, whose number would not fit.
pub fn row_number(index: u32) -> Option<u32> {
    index.checked_add(1)
}

/// The `ToPart` of the row at `index`: 100 plus its `IX`. `None` where it would not fit.
pub fn part_of(index: u32) -> Option<u32> {
    TO_PART_BASE.checked_add(index)
}

/// The `IX` a part of 100 or more names: the inverse of [`part_of`]. `None` for a part below 100, which names no row.
pub fn index_of(part: u32) -> Option<u32> {
    part.checked_sub(TO_PART_BASE)
}

/// A text renumbered by `map` for `target`: the bytes it takes are charged to `work`.
fn renumber_text(map: &RowMap, work: &mut ScanWork, text: &str, target: RowTarget, end: Option<(u32, Which)>) -> Result<Text, RowRefError> {
    let gone = Flag::new(false);
    let rewrite = |row: &RowName| match map.formula_row(row, end) {
        Mapped::Leave => None,
        Mapped::To(row) => Some(row),
        Mapped::Gone => {
            gone.set(true);
            None
        }
    };
    let mut budget = work.bytes_left();
    let before = budget;
    let result = row_refs::renumber(text, CONNECTIONS, target, &rewrite, &mut budget);
    work.bytes = work.bytes.saturating_add(before.saturating_sub(budget));
    let renumbered = result?;
    Ok(match (gone.get(), renumbered) {
        (true, _) => Text::Gone,
        (false, Some(new)) => Text::New(new),
        (false, None) => Text::Same,
    })
}

/// The refusal of a row that goes with nothing to take its references.
fn last_point_words(shape: u32, named_by: &str) -> String {
    format!("halving would remove the last connection point of shape {shape}, which {named_by} names")
}

/// What a failed rewrite says, for the formula of `of`.
fn refused(error: RowRefError, shape: u32, of: &str) -> Problem {
    match error {
        RowRefError::BudgetSpent => Problem::failed(TOO_MANY),
        RowRefError::NumberTooLarge { .. } => {
            Problem::failed(format!("the formula of {of} names a connection point of shape {shape} by a number past {}", u32::MAX))
        }
        other => Problem::failed(format!("the formula of {of} cannot be renumbered: {other}")),
    }
}

/// The edits of the page's formulas, shapes in the order they stand (a group, then its members), then the page's own sheet.
fn plan_page(doc: &Document, page: u32, shape: u32, map: &RowMap, work: &mut ScanWork) -> Result<Plan, Problem> {
    let Some(p) = doc.page(page) else { return Err(Problem::bad(format!("there is no page {page}"))) };
    let mut walk = Walk { map, target: shape, work, end_cells: 0 };
    let mut plan = Plan::default();
    let mut frames: Vec<(usize, &ShapeList)> = vec![(0, &p.shapes)];
    // The indices of the groups the walk is in.
    let mut path: Vec<u32> = Vec::new();
    while let Some(frame) = frames.last_mut() {
        let (next, list) = (frame.0, frame.1);
        let Some(s) = list.get(next) else {
            frames.pop();
            path.pop();
            continue;
        };
        frame.0 = next.saturating_add(1);
        let here = u32::try_from(next).map_err(|_| Problem::failed("a page holds more shapes than a path can number"))?;
        let edits = walk.sheet(&s.sheet, Some(s.id))?;
        if !edits.is_empty() {
            let mut at = path.clone();
            at.push(here);
            plan.formulas = plan.formulas.saturating_add(edits.len());
            plan.shapes.push((at, edits));
        }
        if !s.children.is_empty() && frames.len() <= MAX_SHAPE_DEPTH {
            path.push(here);
            frames.push((0, &s.children));
        }
    }
    let edits = walk.sheet(&p.sheet, None)?;
    plan.formulas = plan.formulas.saturating_add(edits.len());
    plan.page = edits;
    plan.end_cells = walk.end_cells;
    Ok(plan)
}

/// Puts the rewritten formulas into a sheet, cell by cell and in place, keeping everything else of each cell: its value, unit, error and extras.
fn write_edits(sheet: &mut Sheet, edits: Vec<Edit>) {
    for edit in edits {
        let cell = match edit.spot {
            Spot::Direct => sheet.cells.get_mut(&edit.name),
            Spot::Section(si) => sheet.sections.get_mut(si).and_then(|s| Arc::make_mut(s).cells.get_mut(&edit.name)),
            Spot::Row(si, ri) => {
                sheet.sections.get_mut(si).and_then(|s| Arc::make_mut(s).rows.get_mut(ri)).and_then(|r| Arc::make_mut(r).cells.get_mut(&edit.name))
            }
        };
        if let Some(cell) = cell {
            cell.formula = Cell::with_formula(&edit.formula, None).formula;
        }
    }
}

/// Brings the formulas of the page that name rows of shape `shape` along with `map`, and the shape's marker. Every formula cell of every shape
/// of page `page`, members too, and the page's own sheet, is looked at once, and only a cell whose text names a row that moves is rewritten, by the number or name
/// of the row and no other byte. The shape's own unqualified references name its own rows; those of any other sheet name them by `Sheet.<id>!`.
///
/// A map that moves nothing costs nothing: the walk is not made, and the marker is left (a doubling writes its own terms: `Marker::with_terms` and `conn_marker::write`).
/// A refusal (a page past `work`'s caps, a row that goes and that a formula names with no successor to take it) is in words and changes nothing: nothing is written
/// before every cell has been looked at.
///
/// **The marker is read against the map, and not against the shape's rows**: a term stands when the map lists its row, so the call gives the same answer whether the
/// shape's `Connection` section has been rewritten already or not. A term that names no row of the map is void, as a term of a deleted row is.
pub fn renumber_page(doc: &mut Document, page: u32, shape: u32, map: &RowMap, work: &mut ScanWork) -> Result<Renumbered, Problem> {
    require_page(doc, page)?;
    let target = require_shape(doc, page, shape)?;
    if map.is_identity() {
        return Ok(Renumbered::default());
    }
    let plan = plan_page(doc, page, shape, map, work)?;
    let mut done = Renumbered { formulas: plan.formulas, end_cells: plan.end_cells, ..Renumbered::default() };
    for (path, edits) in plan.shapes {
        let changed = shape_mut(doc, page, &path).ok_or_else(|| Problem::failed("a shape went away while the page was renumbered"))?;
        write_edits(Arc::make_mut(&mut changed.sheet), edits);
    }
    if !plan.page.is_empty() {
        let changed = page_mut(doc, page).ok_or_else(|| Problem::failed("the page went away while it was renumbered"))?;
        write_edits(Arc::make_mut(&mut changed.sheet), plan.page);
    }
    renumber_marker(doc, &target, map, &mut done)?;
    Ok(done)
}

/// The marker of the shape as a list: moved rows' terms renumbered, removed rows' dropped, and the terms that were void to begin with dropped. A marker of another
/// form is left as it is: no reader takes it for ours.
fn renumber_marker(doc: &mut Document, at: &ShapeRef, map: &RowMap, done: &mut Renumbered) -> Result<(), Problem> {
    let Some(text) = doc.shape(at).and_then(|shape| conn_marker::local_formula(&shape.sheet)) else { return Ok(()) };
    let Some((marker, total)) = conn_marker::parse_counted(&text, &|row: &RowName| map.canonical(row)) else { return Ok(()) };
    let moved = Flag::new(0_usize);
    let renumbered = marker.renumbered(&|row: &RowName| {
        let new = map.marker_row(row);
        if new.as_ref().is_some_and(|n| n != row) {
            moved.set(moved.get().saturating_add(1));
        }
        new
    });
    if renumbered.text().as_deref() == Some(text.as_str()) {
        return Ok(());
    }
    done.terms_moved = moved.get();
    done.terms_dropped = total.saturating_sub(renumbered.len());
    conn_marker::write(doc, at, &renumbered)
}

/// Which end a `Connect` row is of, by the cell it names.
pub(in crate::draw::connect) fn which_of(from_cell: Option<&str>) -> Option<Which> {
    match from_cell {
        Some("BeginX" | "BeginY") => Some(Which::Begin),
        Some("EndX" | "EndY") => Some(Which::End),
        _ => None,
    }
}

/// One side of a `Connect` row renumbered by `map`: `None` when neither its part nor its cell changes.
fn move_side(
    part: u32,
    cell: Option<&Arc<str>>,
    shape: u32,
    map: &RowMap,
    end: Option<(u32, Which)>,
    work: &mut ScanWork,
    by: u32,
) -> Result<Option<Side>, Problem> {
    let named_by = || format!("a Connect row of shape {by}");
    let Some(from) = index_of(part) else { return Ok(None) };
    let to = match map.part_row(from, end) {
        Moved::Same => from,
        Moved::To(to) => to,
        Moved::Gone => return Err(Problem::failed(last_point_words(shape, &named_by()))),
    };
    let renumbered = match cell {
        Some(text) => match renumber_text(map, work, text, RowTarget::own(shape), end) {
            Ok(Text::New(new)) => Some(Arc::<str>::from(new)),
            Ok(Text::Same) => None,
            Ok(Text::Gone) => return Err(Problem::failed(last_point_words(shape, &named_by()))),
            Err(error) => return Err(refused(error, shape, &named_by())),
        },
        None => None,
    };
    if to == from && renumbered.is_none() {
        return Ok(None);
    }
    let part = part_of(to).ok_or_else(|| Problem::failed("a connection point's number is past what a part can hold"))?;
    Ok(Some(Side { part, cell: renumbered.or_else(|| cell.cloned()), from, to }))
}

/// Renumbers the `Connect` rows of page `page` that name a row of shape `shape`, the part and the cell together: a row whose `ToSheet` is the shape and whose
/// `ToPart` is 100 or more (a connector glued to one of its points), and a row whose `FromSheet` is the shape and whose `FromPart` is 100 or more (the glue of its own
/// outward point to another shape). The other side of such a row and every other row are left as they are. At most [`MAX_RENUMBERED_ENDS`] rows are rewritten
/// (`work`), and a row that goes with no successor is refused in words. A map that moves nothing is not looked at.
pub fn renumber_connects(doc: &mut Document, page: u32, shape: u32, map: &RowMap, work: &mut ScanWork) -> Result<Connected, Problem> {
    require_page(doc, page)?;
    let mut out = Connected::default();
    if map.is_identity() {
        return Ok(out);
    }
    let Some(p) = doc.page(page) else { return Err(Problem::bad(format!("there is no page {page}"))) };
    let mut changes: Vec<(usize, Connect)> = Vec::new();
    for (at, c) in p.connects.iter().enumerate() {
        let names_row = |part: Option<u32>| part.is_some_and(|part| part >= TO_PART_BASE);
        let (to_side, own_side) = (c.to_sheet == shape && names_row(c.to_part), c.from_sheet == shape && names_row(c.from_part));
        if !to_side && !own_side {
            continue;
        }
        let end = which_of(c.from_cell.as_deref()).map(|which| (c.from_sheet, which));
        let mut next: Option<Connect> = None;
        if to_side
            && let Some(part) = c.to_part
            && let Some(side) = move_side(part, c.to_cell.as_ref(), shape, map, end, work, c.from_sheet)?
        {
            let row = next.get_or_insert_with(|| c.clone());
            (row.to_part, row.to_cell) = (Some(side.part), side.cell);
            if side.from != side.to {
                out.ends.push(EndMoved { connector: c.from_sheet, which: end.map(|(_, which)| which), shape, from: side.from, to: side.to });
            }
        }
        if own_side
            && let Some(part) = c.from_part
            && let Some(side) = move_side(part, c.from_cell.as_ref(), shape, map, None, work, c.from_sheet)?
        {
            let row = next.get_or_insert_with(|| c.clone());
            (row.from_part, row.from_cell) = (Some(side.part), side.cell);
            out.own_side = out.own_side.saturating_add(1);
        }
        if let Some(row) = next {
            work.charge_end(shape)?;
            changes.push((at, row));
        }
    }
    if !changes.is_empty() {
        let changed = page_mut(doc, page).ok_or_else(|| Problem::failed("the page went away while it was renumbered"))?;
        let mut list: Vec<Connect> = changed.connects.iter().cloned().collect();
        for (at, next) in changes {
            if let Some(slot) = list.get_mut(at) {
                *slot = next;
            }
        }
        changed.connects = Connects::from_vec(list);
    }
    Ok(out)
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/connect/conn_refs/tests.rs"]
mod tests;
