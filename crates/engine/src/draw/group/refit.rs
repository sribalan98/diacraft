//! A group's frame after an edit of its members (`docs/commands/shapes.md`, "A group fits its members"): a group that was the box of
//! its members before the edit is that box again, in the step of the edit, unless `LockCalcWH` is set or the group is on a locked layer. The box is one rule: a
//! one-dimensional member counts by its two ends and nothing else (`group::parent_points`), here, in the gate that tells whether a group was the box,
//! in `shape.group` and in the `.odg` writer.
//!
//! `Session::edit_if` calls [`refit_groups`] once on the document an edit made, with the document as it was, so undo and redo hold a group and its
//! members in one step. The groups changed are found by comparing the two documents' lists by the pointer each shape is behind, and are refitted
//! innermost first: members carried as carries them, their ties written again for the new size, and the connectors glued
//! to a moved frame routed again ([`crate::draw::settle::route_after_within`]). Every cap is one for the edit, summed over its groups and its pages
//! ([`Allowance`]).

mod allowance;
mod frame;
mod left;
mod phases;
mod text;

pub use allowance::MAX_REROUTED;
pub use left::Left;

use allowance::Allowance;
pub(crate) use allowance::{MAX_OWN_POINT_ROWS, MAX_REFIT_MEMBERS};
use frame::Frame;
use phases::shown_members;
use text::{contains_ci, is_half_of};

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_calc::{Budget, Changes};
use diacraft_doc::{
    Cell, CellAddr, Document, FormulaSlot, MAX_SHAPE_DEPTH, Owner, Page, Shape, ShapeList, ShapeRef, Sheet, SheetRef, Value, WriteOrigin,
};

use crate::draw::arrange::Rect;
use crate::draw::group::parent_points;
use crate::draw::layers::Locks;
use crate::draw::lift::frame_cells;
use crate::draw::read::Reader;
use crate::draw::route::P;
use crate::draw::settle::{Rerouted, Routing, route_after_within, settle_kept_within};
use crate::draw::{Problem, write_length};
use diacraft_units::{Quantity, Unit};

/// How near the frame a group had must be to the box of its members for it to be that box: a millionth of an inch, which is more than the nine places a
/// cell holds and less than anything a person sees.
const FRAME_TOLERANCE: f64 = 1.0e-6;

/// The most groups left as they were (and connectors not routed again) that an answer lists one by one: the others are counted.
pub(crate) const MAX_LEFT_LISTED: usize = 100;

/// The cells that give the box of a shape in its parent's frame, besides the rows of its geometry: what a change of must make the group round it fit again.
const BOX_CELLS: [&str; 13] =
    ["PinX", "PinY", "Width", "Height", "LocPinX", "LocPinY", "Angle", "FlipX", "FlipY", "BeginX", "BeginY", "EndX", "EndY"];

/// What a call of [`refit_groups`] did.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct Refit {
    /// How many groups were written.
    pub written: usize,
    /// The groups left as they were, the first [`MAX_LEFT_LISTED`] of them.
    pub left: Vec<Left>,
    /// How many were left besides those in `left`.
    pub unlisted: usize,
}

/// A group whose members the edit changed: where it is in the document as it was and in the document as it is.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Candidate {
    was: Vec<u32>,
    now: Vec<u32>,
}

/// How two lists of shapes differ: the shapes that are not the same one in both (the place in the new list, and in the old) and whether a shape was
/// added or taken away.
struct Difference {
    changed: Vec<(usize, usize)>,
    added_or_taken: bool,
}

/// What the refit of one group came to.
enum Outcome {
    /// Not a group the rule applies to (it was not the box, it is locked, a formula is data in it): nothing to say.
    Skipped,
    /// Written, with the cells to work out.
    Written { group: u32, changed: Vec<(SheetRef, CellAddr)> },
    /// The rule applies and the group cannot be refitted: it is left as it was, for this reason.
    Left { group: u32, why: String },
}

impl Refit {
    /// Says one group or connector left as it was: listed while fewer than [`MAX_LEFT_LISTED`] are, and only counted after that, so that what is said holds
    /// no more than the list however many are left.
    fn say(&mut self, entry: impl FnOnce() -> Left) {
        if self.left.len() < MAX_LEFT_LISTED {
            self.left.push(entry());
        } else {
            self.unlisted = self.unlisted.saturating_add(1);
        }
    }
}

fn note_work(n: usize) {
    crate::tally::draw::refit_step(n);
}

fn note_commit(connects_passed: usize, steps: u64) {
    crate::tally::draw::refit_connect_read(connects_passed);
    crate::tally::draw::refit_commit();
    crate::tally::draw::refit_commit_step(steps);
}

/// Whether the edit that made `new` of `old` (one shape, an `ID` in both documents) can have moved the box the shape gives its group: a cell that gives it
/// differs, or a section of geometry (a line's route), or it is another shape (another master, deleted from its master). A new colour, a new text that leaves
/// the size as it was, a new name: none does.
fn might_move(old: &Shape, new: &Shape) -> bool {
    if old.del != new.del || old.master != new.master || old.master_shape != new.master_shape {
        return true;
    }
    if Arc::ptr_eq(&old.sheet, &new.sheet) {
        return false;
    }
    if BOX_CELLS.iter().any(|name| old.sheet.cell(name) != new.sheet.cell(name)) {
        return true;
    }
    let geometry = |shape: &Shape| shape.sheet.sections.iter().filter(|s| s.name.as_str() == "Geometry").cloned().collect::<Vec<_>>();
    let (was, now) = (geometry(old), geometry(new));
    was.len() != now.len() || was.iter().zip(&now).any(|(a, b)| !Arc::ptr_eq(a, b) && a != b)
}

/// Pairs the shapes of two lists. The same place in two lists of one length, unless a shape that is not the very one has another `ID` there (the order was
/// changed): then by `ID`. `None` when an `ID` is in a list twice, which a hostile file can do and which pairs nothing for certain.
fn compare(old: &ShapeList, new: &ShapeList) -> Option<Difference> {
    // A list that only grew at its end (a drop puts the new shape after the others) holds every shape it held at its place: none changed, and no table of `ID`s is made.
    if crate::draw::page_index::grew_at_end(old, new) {
        return Some(Difference { changed: Vec::new(), added_or_taken: true });
    }
    if old.len() == new.len() {
        let mut changed = Vec::new();
        let mut at = 0_usize;
        let mut same_places = true;
        'chunks: for (a, b) in old.chunk_arcs().iter().zip(new.chunk_arcs()) {
            if !Arc::ptr_eq(a, b) {
                for (i, (o, n)) in a.iter().zip(b.iter()).enumerate() {
                    if Arc::ptr_eq(o, n) {
                        continue;
                    }
                    if o.id != n.id {
                        same_places = false;
                        break 'chunks;
                    }
                    changed.push((at.saturating_add(i), at.saturating_add(i)));
                }
            }
            at = at.saturating_add(a.len());
        }
        if same_places {
            return Some(Difference { changed, added_or_taken: false });
        }
    }
    // Deleted-member markers are no members: all of them hold one `ID`, and none is paired.
    let mut places: HashMap<u32, usize> = HashMap::with_capacity(old.len());
    for (i, shape) in old.iter().enumerate().filter(|(_, shape)| !shape.del) {
        if places.insert(shape.id, i).is_some() {
            return None;
        }
    }
    let (mut changed, mut seen, mut matched) = (Vec::new(), HashSet::with_capacity(new.len()), 0_usize);
    for (n, shape) in new.iter().enumerate().filter(|(_, shape)| !shape.del) {
        if !seen.insert(shape.id) {
            return None;
        }
        if let Some(&o) = places.get(&shape.id) {
            matched = matched.saturating_add(1);
            if old.get(o).is_some_and(|was| !Arc::ptr_eq(was, shape)) {
                changed.push((n, o));
            }
        }
    }
    let members = |list: &ShapeList| list.iter().filter(|shape| !shape.del).count();
    Some(Difference { changed, added_or_taken: matched != members(new) || matched != members(old) })
}

/// The groups among the shapes of `new` whose members differ from those of the shape in `old`, each handed to `visit` as the walk finds it (the groups inside
/// them first), and **kept nowhere**: the walk holds a path and no list of groups, however many there are (a page may hold hundreds of thousands). Returns whether
/// the lists differ in what gives a box: a shape added or taken away, or one that [`might_move`]. `was` and `now` are the paths of the lists' owner in the two
/// documents.
fn walk(old: &ShapeList, new: &ShapeList, was: &mut Vec<u32>, now: &mut Vec<u32>, depth: usize, visit: &mut dyn FnMut(&Candidate)) -> bool {
    if old.is_same_list_as(new) {
        return false;
    }
    let Some(difference) = compare(old, new) else { return true };
    let mut differs = difference.added_or_taken;
    for (n, o) in difference.changed {
        let (Some(was_shape), Some(now_shape)) = (old.get(o), new.get(n)) else { continue };
        differs |= might_move(was_shape, now_shape);
        if (was_shape.children.is_empty() && now_shape.children.is_empty()) || depth >= MAX_SHAPE_DEPTH {
            continue;
        }
        let (Ok(o), Ok(n)) = (u32::try_from(o), u32::try_from(n)) else { continue };
        was.push(o);
        now.push(n);
        let inside = walk(&was_shape.children, &now_shape.children, was, now, depth + 1, visit);
        if inside && !was_shape.children.is_empty() && !now_shape.children.is_empty() {
            visit(&Candidate { was: was.clone(), now: now.clone() });
        }
        was.pop();
        now.pop();
        differs |= inside;
    }
    differs
}

/// Whether a cell of the sheet (a cell, or one of a row) has a formula that carries a point between frames (`PAR(`, `LOC(`, `LOCTOLOC(`, ...): the cells whose
/// value depends on the frame the shape is in.
fn has_frame_formula(sheet: &Sheet) -> bool {
    let carries = |cell: &Cell| matches!(&cell.formula, FormulaSlot::Local(f) if contains_ci(&f.source, "PAR(") || contains_ci(&f.source, "LOC("));
    sheet.cells.iter().any(|(_, cell)| carries(cell))
        || sheet
            .sections
            .iter()
            .any(|s| s.cells.iter().any(|(_, cell)| carries(cell)) || s.rows.iter().any(|r| r.cells.iter().any(|(_, cell)| carries(cell))))
}

/// The cells of the members a refit carried that are to be worked out with what reads them: the cells it wrote (`written`, the names under each member: a pin, an
/// end) and the cells of the member that carry a point between frames, which are in a frame that moved. **Not the other pose cells**: a translation leaves a
/// local pin, an angle and a flip as they were, and listing them put 5 cells in 7 of the commit for nothing (measured: the commit was 60% of a refit).
fn member_changes(doc: &Document, members: &[(u32, ShapeRef)], written: &[Vec<&'static str>]) -> Vec<(SheetRef, CellAddr)> {
    let mut changed: Vec<(SheetRef, CellAddr)> = Vec::new();
    for ((_, at), names) in members.iter().zip(written) {
        let sheet = SheetRef::Shape(at.clone());
        changed.extend(names.iter().map(|name| (sheet.clone(), CellAddr::direct(name))));
        if let Some(shape) = doc.shape(at)
            && has_frame_formula(&shape.sheet)
        {
            changed.extend(frame_cells(&shape.sheet).into_iter().map(|addr| (sheet.clone(), addr)));
        }
    }
    changed
}

/// The text of the formula the cell at `addr` of the sheet has, its own or the one it inherits: `None` when it has none.
fn formula_at(reader: &Reader<'_>, sheet: &SheetRef, addr: &CellAddr) -> Option<String> {
    let found = reader.resolver().resolve(sheet, addr)?;
    match &found.formula.cell?.formula {
        FormulaSlot::Local(f) => Some(f.source.to_string()),
        _ => None,
    }
}

/// [`formula_at`] for a cell directly under the sheet.
fn formula_of(reader: &Reader<'_>, sheet: &SheetRef, name: &str) -> Option<String> {
    formula_at(reader, sheet, &CellAddr::direct(name))
}

/// The box of the members of the group at `at` that it shows, in the group's own frame: the same points as the box. `None` when there is no
/// member or a point is not a number.
fn members_box(reader: &Reader<'_>, at: &ShapeRef, members: usize) -> Option<Rect> {
    let mut points: Vec<P> = Vec::new();
    for (_, member) in shown_members(reader.doc(), at, members) {
        note_work(1);
        points.extend(parent_points(reader, &member));
    }
    Rect::of(points).ok()
}

/// Whether a member's cells can be carried into a new frame without losing a formula that is data: its pin has no formula but a tie to the group, and a
/// connector's ends that are not glued have none. The glued ends are carried by their cached values, and a formula that gives the pin from the ends is
/// worked out again.
pub(in crate::draw) fn can_be_carried(reader: &Reader<'_>, member: &ShapeRef, group_id: u32, glued: &HashSet<(u32, bool)>, id: u32) -> bool {
    let sheet = SheetRef::Shape(member.clone());
    let is_tie = |name: &str| formula_of(reader, &sheet, name).is_none_or(|f| is_tie_text(&f, group_id));
    if reader.is_one_d(&sheet) {
        let free = |end: bool, x: &str, y: &str| {
            glued.contains(&(id, end)) || (formula_of(reader, &sheet, x).is_none() && formula_of(reader, &sheet, y).is_none())
        };
        return free(false, "BeginX", "BeginY") && free(true, "EndX", "EndY");
    }
    is_tie("PinX") && is_tie("PinY")
}

/// Whether the formula is a tie to the group `group_id` (the form [`crate::draw::nested`] writes).
fn is_tie_text(formula: &str, group_id: u32) -> bool {
    let text = formula.trim();
    ["Width", "Height"]
        .into_iter()
        .any(|cell| text.strip_prefix(&format!("Sheet.{group_id}!{cell}*")).is_some_and(|rest| rest.trim().parse::<f64>().is_ok()))
}

/// The ends of the connectors of the page that are glued, found in one pass over its `Connect` rows: `(ID, false)` for the begin and `(ID, true)` for the end.
pub(in crate::draw) fn glued_on(doc: &Document, page: u32) -> (HashSet<(u32, bool)>, usize) {
    let Some(p) = doc.page(page) else { return (HashSet::new(), 0) };
    let ends = p
        .connects
        .iter()
        .filter_map(|c| match c.from_cell.as_deref() {
            Some("BeginX" | "BeginY") => Some((c.from_sheet, false)),
            Some("EndX" | "EndY") => Some((c.from_sheet, true)),
            _ => None,
        })
        .collect();
    (ends, p.connects.len())
}

/// Whether a section of a group's own sheet holds points in its frame: `Geometry`, `Connection`, and the handles' `Control` section (the model's name; a
/// formula spells it `Controls`).
fn own_point_section(section: &str) -> bool {
    matches!(section, "Geometry" | "Connection" | "Control")
}

/// The pairs of cells of a row that are points in the frame of the group that holds the section: by the section, and for a `Geometry` row by its type. A
/// relative row (`RelMoveTo`, ...) has no point of its own and moves with what it is relative to.
fn point_cells(section: &str, row_type: &str) -> &'static [(&'static str, &'static str)] {
    match section {
        "Connection" | "Control" => &[("X", "Y")],
        "Geometry" => match row_type {
            "MoveTo" | "LineTo" | "ArcTo" | "PolylineTo" | "SplineStart" | "SplineKnot" | "NURBSTo" => &[("X", "Y")],
            "EllipticalArcTo" | "InfiniteLine" => &[("X", "Y"), ("A", "B")],
            "Ellipse" => &[("X", "Y"), ("A", "B"), ("C", "D")],
            _ => &[],
        },
        _ => &[],
    }
}

/// How many rows the sections of a group's own sheet that hold points (`Geometry`, `Connection`, `Control`) have: a count, with no row read.
fn own_point_rows(group: &Shape) -> usize {
    group.sheet.sections.iter().filter(|s| !s.del && own_point_section(s.name.as_str())).fold(0_usize, |sum, s| sum.saturating_add(s.rows.len()))
}

/// What carrying the group's own points weighs: each non-deleted row counts for the points it holds (one for a line, three for an ellipse, at least one), which is
/// what writing it comes to (two cells for each point). The caller has counted the rows against what is left of the edit's allowance, so this reads that many.
fn own_point_weight(group: &Shape) -> usize {
    group.sheet.sections.iter().filter(|s| !s.del && own_point_section(s.name.as_str())).fold(0_usize, |sum, section| {
        section
            .rows
            .iter()
            .filter(|r| !r.del)
            .fold(sum, |sum, row| sum.saturating_add(point_cells(section.name.as_str(), row.row_type.as_deref().unwrap_or("")).len().max(1)))
    })
}

/// The group's own constant points, carried by `by`: the cells of its own sheet that say where something is in its frame (the constant
/// `X`, `Y` and the other points of `Geometry` rows, `TxtPinX`, `TxtPinY`, the `X` and `Y` of `Connection` and `Control` rows) are moved by the amount the
/// members were, so that they stay where they were on the page. A cell with a formula (it follows `Width` and `Height`) is left, and a cell the group inherits is
/// left. **One constant is not carried**: the 0 across a side of a `Connection` point whose other coordinate holds a formula, its own or an
/// inherited one. Such a point is on a side of the frame and stays on it, as the `.odg` reader gives it again. → the cells written.
fn carry_own_points(doc: &mut Document, group: &SheetRef, by: P) -> Result<Vec<(SheetRef, CellAddr)>, Problem> {
    let SheetRef::Shape(at) = group else { return Ok(Vec::new()) };
    let mut wanted: Vec<(CellAddr, f64)> = Vec::new();
    {
        let Some(shape) = doc.shape(at) else { return Ok(Vec::new()) };
        let reader = Reader::new(doc);
        let constant = |cell: &Cell| matches!(cell.formula, FormulaSlot::Absent) && cell.value.as_ref().and_then(Value::number).is_some();
        let along = |name: &str| if matches!(name, "X" | "A" | "C" | "TxtPinX") { by.0 } else { by.1 };
        for name in ["TxtPinX", "TxtPinY"] {
            if shape.sheet.cell(name).is_some_and(constant) {
                let addr = CellAddr::direct(name);
                wanted.push((addr.clone(), reader.addr_number(group, &addr) + along(name)));
            }
        }
        for section in shape.sheet.sections.iter().filter(|s| !s.del) {
            for row in section.rows.iter().filter(|r| !r.del) {
                let Some(key) = row.key(section.name.as_str()) else { continue };
                let addr_of = |name: &str| CellAddr::in_row(section.name.as_str(), section.ix, key.clone(), name);
                for (x, y) in point_cells(section.name.as_str(), row.row_type.as_deref().unwrap_or("")) {
                    for (name, across) in [(*x, *y), (*y, *x)] {
                        if row.cells.get(name).is_some_and(constant) {
                            let addr = addr_of(name);
                            let value = reader.addr_number(group, &addr);
                            let on_a_side =
                                section.name.as_str() == "Connection" && value == 0.0 && formula_at(&reader, group, &addr_of(across)).is_some();
                            if !on_a_side {
                                wanted.push((addr, value + along(name)));
                            }
                        }
                    }
                }
            }
        }
    }
    crate::tally::draw::own_point_written(wanted.len());
    let mut written = Vec::with_capacity(wanted.len());
    for (addr, value) in wanted {
        diacraft_calc::write_value(doc, group, &addr, &Quantity::new(value, Unit::Inch), WriteOrigin::Drawing)?;
        written.push((group.clone(), addr));
    }
    Ok(written)
}

/// Refits the group the candidate names in `doc`, if the rule says to, so that the frame and the members' cells hold their new numbers. → what came of it: the
/// cells to work out (the group's, its own points' and the members'), the group left as it was and why, or nothing to do. The work is done on a copy of the
/// document and kept only when it all went through, so a refit that fails leaves the document as it was. `glued` is the page's ([`glued_on`]).
fn refit_one(
    before: &Document,
    doc: &mut Document,
    page: u32,
    candidate: &Candidate,
    glued: &HashSet<(u32, bool)>,
    allowance: &mut Allowance,
    locks: &mut Locks,
) -> Result<Outcome, Problem> {
    note_work(1);
    let owner = Owner::Page(page);
    let was_at = ShapeRef { owner, path: candidate.was.clone() };
    let at = ShapeRef { owner, path: candidate.now.clone() };
    let (Some(was), Some(now)) = (before.shape(&was_at), doc.shape(&at)) else { return Ok(Outcome::Skipped) };
    if was.id != now.id || was.children.is_empty() || now.children.is_empty() {
        return Ok(Outcome::Skipped);
    }
    let (group_id, members) = (now.id, now.children.len());
    let group = SheetRef::Shape(at.clone());
    if phases::locked_frame(doc, &group) || phases::on_locked_layer(doc, page, now, &group, locks)? {
        return Ok(Outcome::Skipped);
    }
    if let Some(left) = phases::reserve_members(was.children.len(), members, group_id, allowance) {
        return Ok(left);
    }
    if !phases::frame_was_box(before, &was_at, was.children.len(), doc, &at) {
        return Ok(Outcome::Skipped);
    }
    if phases::reframed_on_purpose(before, &was_at, doc, &at, members, was.children.len()) {
        return Ok(Outcome::Skipped);
    }
    let Some(fit) = phases::fit_to_members(doc, &at, now, group_id, glued) else { return Ok(Outcome::Skipped) };
    let (local_pin, writes) = match phases::own_points_and_writes(now, group_id, allowance, &fit) {
        phases::OwnWrites::Done { local_pin, writes } => (local_pin, writes),
        phases::OwnWrites::Left(left) => return Ok(left),
    };
    if crate::fault::refit_fails() {
        return Err(Problem::failed("a failure the test made"));
    }
    let Some(stale) = phases::stale_pins(local_pin, fit.constant_pin, &fit.frame, fit.moved, !writes.is_empty()) else {
        return Ok(Outcome::Skipped);
    };
    let input = phases::TrialInput { doc, at: &at, members: &fit.members, group_id, moved: fit.moved, rect: fit.rect, glued, writes: &writes };
    let mut trial = phases::work_on_copy(input)?;
    let held = phases::held_size(&trial.document, &group);
    phases::write_given_pins(&mut trial.document, &group, held, stale, group_id, &trial.ties)?;
    let own = phases::carry_group_points(&mut trial.document, &group, fit.moved, &fit.rect)?;
    let changed = phases::member_cells(&trial.document, &fit, &trial.written, own, &group);
    *doc = trial.document;
    Ok(Outcome::Written { group: group_id, changed })
}

/// Whether the edit that made `after` of `before` gave the group at `was_at` another size and left every member where it was on the page: a fit of the frame
/// (`shape.update_alignment_box`), which holds its own paths too, so the box of the members is not to take its place.
fn reframed_in_place(before: &Reader<'_>, was_at: &ShapeRef, after: &Reader<'_>, at: &ShapeRef, members: usize, had: usize) -> bool {
    let (old, new) = (Frame::of(before, &SheetRef::Shape(was_at.clone())), Frame::of(after, &SheetRef::Shape(at.clone())));
    let near = |a: P, b: P| (a.0 - b.0).abs() <= FRAME_TOLERANCE && (a.1 - b.1).abs() <= FRAME_TOLERANCE;
    let (was, now) = (shown_members(before.doc(), was_at, had), shown_members(after.doc(), at, members));
    was.len() == now.len()
        && !near(old.size, new.size)
        && was.iter().zip(&now).all(|((_, was), (_, now))| {
            note_work(1);
            let (a, b) = (parent_points(before, was), parent_points(after, now));
            a.len() == b.len() && a.into_iter().zip(b).all(|(a, b)| near(old.pose.up(a), new.pose.up(b)))
        })
}

/// The `ID` of the group a candidate names in `doc`.
fn group_at(doc: &Document, page: u32, candidate: &Candidate) -> Option<u32> {
    doc.shape(&ShapeRef { owner: Owner::Page(page), path: candidate.now.clone() }).map(|shape| shape.id)
}

/// The `ID`s of the connectors of page `page` of `doc` with an end glued to one of `groups`, by one pass over the page's `Connect` rows.
fn glued_to(doc: &Document, page: u32, groups: &[u32]) -> Vec<u32> {
    let Some(p) = doc.page(page) else { return Vec::new() };
    let wanted: HashSet<u32> = groups.iter().copied().collect();
    let found: std::collections::BTreeSet<u32> = p.connects.iter().filter(|c| wanted.contains(&c.to_sheet)).map(|c| c.from_sheet).collect();
    found.into_iter().collect()
}

/// Refits the groups an edit left with another box of members: `before` is the document as it was and `doc` the document the edit made,
/// which is changed. → what was written and what was left as it was, with the reasons.
pub(crate) fn refit_groups(before: &Document, doc: &mut Document) -> Result<Refit, Problem> {
    Ok(refit_within(before, doc, Budget::DEFAULT_STEPS))
}

/// [`refit_groups`] with `steps` for the evaluator, one budget for all the groups of the edit, whatever the pages: each commit takes what it uses from it.
/// The groups of a page are kept together with the commit that works out what reads them, or not at all: a commit the budget does not cover leaves the page's
/// groups as they were (and the budget spent, so that the pages after it are left too), and they are said.
fn refit_within(before: &Document, doc: &mut Document, mut steps: u64) -> Refit {
    let _call = crate::draw::settle::CallScope::enter();
    let mut report = Refit::default();
    let mut allowance = Allowance::new();
    let mut locks = Locks::default();
    let pages: Vec<Arc<Page>> = doc.pages.iter().cloned().collect();
    for new in pages {
        let Some(old) = before.pages.iter().find(|p| p.id == new.id) else { continue };
        if Arc::ptr_eq(old, &new) {
            continue;
        }
        let (glued, connects) = glued_on(doc, new.id);
        let post_edit = Document::clone(doc);
        let mut changed: Vec<(SheetRef, CellAddr)> = Vec::new();
        let mut done: Vec<u32> = Vec::new();
        let page = new.id;
        {
            let mut visit = |candidate: &Candidate| {
                let id = group_at(doc, page, candidate).unwrap_or_default();
                let said = match refit_one(before, doc, page, candidate, &glued, &mut allowance, &mut locks) {
                    Ok(Outcome::Skipped) => None,
                    Ok(Outcome::Written { group, changed: more }) => {
                        done.push(group);
                        changed.extend(more);
                        None
                    }
                    Ok(Outcome::Left { group, why }) => Some(Left::group(page, group, why)),
                    // A failure is the group's own and is said, not swallowed: the edit stands.
                    Err(problem) => Some(Left::group(page, id, format!("its refit failed: {}", problem.message))),
                };
                if let Some(said) = said {
                    report.say(|| said);
                }
            };
            walk(&old.shapes, &new.shapes, &mut Vec::new(), &mut Vec::new(), 0, &mut visit);
        }
        if !changed.is_empty() {
            // What reads the cells the refits wrote is worked out in the budget the edit has left; a commit it does not cover leaves the page's groups as they
            // were, whole.
            let mut remaining = steps;
            match settle_kept_within(doc, new.id, &Changes { cells: changed, ..Changes::default() }, &mut remaining) {
                Err(problem) => {
                    *doc = post_edit;
                    steps = 0;
                    let why = format!("what reads its cells could not be worked out: {}", problem.message);
                    for group in done {
                        report.say(|| Left::group(new.id, group, why.clone()));
                    }
                }
                Ok(()) => {
                    note_commit(connects, steps.saturating_sub(remaining));
                    report.written = report.written.saturating_add(done.len());
                    // The connectors glued to the groups whose frame moved are routed again, **in what the commit left of the budget** (the routing takes its
                    // recalculations' steps off it) and in what is left of the edit's tries ([`MAX_REROUTED`] in all, whatever the pages). It is done on a copy: a
                    // routing that cannot be finished leaves the refits as they are (the frames are right and the ends follow them), and says every connector it
                    // did not route.
                    let mut routed = Document::clone(doc);
                    let routing = Routing { steps: &mut remaining, limit: allowance.rerouted, strict: true, anchors: None, follow: &[] };
                    match route_after_within(&mut routed, &post_edit, new.id, &done, &[], &[], routing) {
                        Ok(Rerouted { left: not_routed, attempted, not_around, .. }) => {
                            *doc = routed;
                            allowance.rerouted = allowance.rerouted.saturating_sub(attempted);
                            for id in not_routed {
                                report.say(|| Left::connector(new.id, id, format!("an edit routes {MAX_REROUTED} connectors again at the most")));
                            }
                            for id in not_around {
                                report.say(|| Left::not_around(new.id, id));
                            }
                        }
                        Err(problem) => {
                            remaining = 0;
                            allowance.rerouted = 0;
                            let why = format!("the edit's budget did not cover it: {}", problem.message);
                            for id in glued_to(doc, new.id, &done) {
                                report.say(|| Left::connector(new.id, id, why.clone()));
                            }
                        }
                    }
                    steps = remaining;
                }
            }
        }
    }
    report
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/group/refit/tests.rs"]
mod tests;

/// What an edit that changes the members of many groups costs (a member nested a hundred and ninety deep, a thousand sibling groups,
/// connectors glued to their members): counted, in the work of the walk and of the boxes, the `Connect` rows passed over, the commits and the evaluator's steps.
#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/group/refit/cost.rs"]
mod cost;

/// A group's own points, the work of the walks and the routing of the refit, each counted.
#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/group/refit/findings.rs"]
mod findings;
