//! Change Shape: shapes swapped for another master, keeping what they are.
//! The rules are in `docs/commands/shapes.md`, "Change Shape": which shapes change, the
//! `ID` in `change_ids.rs`, what the shape keeps, size, pin and angle by
//! [`size_by_master`] and [`recentre`], data, format and text,
//! `ReplaceCopyCells` in `change_copy.rs` and glue by [`nearest_old_place`]. The Org Chart family
//! switch keeps the `ID`s ([`change_shapes_keeping_ids`]).
//!
//! A two-dimensional shape takes the `master`, members and `Type` of an instance dropped as `shape.drop` drops it and taken off the page again; a
//! one-dimensional one keeps its cells and takes the master. At most [`MAX_CHANGED_SHAPES`] shapes, [`MAX_DATA_ROWS`] data rows of one and
//! [`MAX_RECONNECTED_ENDS`] connector ends; a refusal leaves the document as it was (the caller edits a copy).

pub(super) mod change_copy;
pub(super) mod change_ids;
mod change_phases;
mod merge_phases;

use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::{
    Cell, CellAddr, CellName, Document, Links, MAX_CELLS_PER_CONTAINER, MAX_SECTIONS_PER_SHEET, MAX_SHAPE_DEPTH, Origin, Owner, Resolved, Resolver,
    Row, RowKey, Section, SectionKey, Shape, ShapeRef, ShapeType, Sheet, SheetRef, Source, Value, owner_places_after_where,
};
use diacraft_sort::SharedSort as _;

use super::connectors::{Which, frame_cells, reconnect_unsettled, release_end};
use super::local::below;
use super::read::{Pose, Reader};
use super::route::P;
use super::scan::distinct;
use super::{End, Problem, page_mut, require_page, shape_mut, write_length};
use crate::stencil::{self, Brought, MasterEntry, MasterSpec, OpenedStencil};

/// The most shapes one change takes (each is a drop and a merge of its own).
pub const MAX_CHANGED_SHAPES: usize = 512;

/// The most shape data rows of one shape that are carried over; a shape with more is skipped.
pub const MAX_DATA_ROWS: usize = 1_024;

/// The most connector ends one change glues again.
pub(crate) const MAX_RECONNECTED_ENDS: usize = 4_096;

/// The most members the new instances of one change list, in all: as many as one copy holds (`MAX_UNGROUP_MEMBERS`). A master lists up to 5,000 members for an
/// instance (`MAX_LISTED_MEMBERS`) and a change takes up to [`MAX_CHANGED_SHAPES`] shapes, so the members are counted as they are made.
pub(crate) const MAX_NEW_MEMBERS: usize = 50_000;

/// `ToPart` of a `Connect` row at a connection point is this plus the point's `IX`.
const TO_PART_BASE: u32 = 100;

/// Two numbers closer than this are the same place or size.
const EPS: f64 = 1.0e-9;

/// How near the old shape's `Width` or `Height` must be to its old master's to count as the master's size (R31 (c): within 1E-6 inch, as the value reads).
const SAME_SIZE: f64 = 1.0e-6;

/// The master the shapes are changed to.
pub enum Replacement<'a> {
    /// A master of a built-in stencil.
    Builtin(&'static MasterSpec),
    /// A master of a stencil opened from a file.
    Opened { stencil: &'a OpenedStencil, entry: &'a MasterEntry },
}

/// A shape that was left as it is, and why.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Skipped {
    pub id: u32,
    pub why: String,
}

/// What became of one end of a connector that was glued to a shape that changed.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Glued {
    /// Glued to this connection point of the shape now.
    Point(u32),
    /// Let go: the shape has no connection point. The end stays where it was.
    Free,
    /// Left as it was: the glue could not be made again.
    Left,
}

/// A connector end that had to be glued again.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Reglued {
    pub connector: u32,
    pub begin: bool,
    pub shape: u32,
    pub now: Glued,
}

/// What a change did.
#[derive(Debug, Clone, PartialEq)]
pub struct Changed {
    /// The `ID` of the master in the document.
    pub master: u32,
    pub name: String,
    /// What bringing the master into the document did, for a master of an opened stencil.
    pub brought: Option<Brought>,
    pub changed: Vec<u32>,
    pub unchanged: Vec<u32>,
    pub skipped: Vec<Skipped>,
    pub reglued: Vec<Reglued>,
    /// The highest `ID` the change gave a shape (a new shape, or a member of a group master): the session's mark.
    pub highest_id: u32,
    /// Each shape changed, as the `ID` it had and the one it has now, in the order they were changed; `changed` lists the new ones.
    pub renumbered: Vec<(u32, u32)>,
}

/// Whether the shapes a change replaces take new `ID`s (Home, Change Shape) or keep theirs (the Org Chart family switch).
#[derive(Clone, Copy, PartialEq, Eq)]
enum Ids {
    New,
    Keep,
}

/// What the new master says about a swap.
#[derive(Clone, Copy, Default)]
struct Locks {
    format: bool,
    data: bool,
    text: bool,
}

/// What the change needs to know of the new master.
struct NewMaster {
    id: u32,
    name: String,
    one_d: bool,
    has_text: bool,
    locks: Locks,
    replace_locked: bool,
    /// The master's one shape, and the cells its `ReplaceCopyCells` names (`change_copy.rs`). A master of several shapes has neither.
    sheet: Option<SheetRef>,
    copy: Vec<diacraft_formula::CellRef>,
    /// The style links of the master's one shape, which an instance with none of its own follows ([`own_links`]). A master of several shapes has none to give.
    links: Option<Links>,
}

/// What a shape is to be done with.
enum Verdict {
    Change,
    Unchanged,
    Skip(String),
}

// ---------------------------------------------------------------------------------------------------------------------------- what the old shape is

/// A shape data row as the shape has it, to be kept.
struct OwnedRow {
    key: RowKey,
    row_type: Option<Arc<str>>,
    cells: Vec<(CellName, Cell)>,
}

/// The cells of the old shape that the swap has to keep, read before anything is changed.
struct Old {
    shape: Arc<Shape>,
    one_d: bool,
    /// The centre of the box in the frame of the shape's parent (a two-dimensional shape).
    centre: P,
    /// Frame cells the shape does not hold itself, as the numbers they have now.
    frozen: Vec<(&'static str, Cell)>,
    data: Vec<OwnedRow>,
    auto_name: bool,
    /// The stem of the old master of a shape with no name of its own, which a formula reads it by with its `ID` (`change_ids.rs`).
    stem: Option<Arc<str>>,
    /// The `ID`s of everything below the shape: gone once the shape has the new master's members.
    removed: Vec<u32>,
    nested: bool,
    /// For a free two-dimensional shape that takes a new `ID`, whether its `Width` and its `Height` each equal its old master's, so that the new shape takes the new master's
    /// (R31 (c): [`at_masters_size`], [`size_by_master`]). `None` keeps the frame as kept it before (the box's middle put back).
    by_master: Option<(bool, bool)>,
}

/// A new instance of the master, taken off the page again.
struct Dropped {
    /// The `ID` the instance was given: the changed shape's new one.
    id: u32,
    shape: Arc<Shape>,
    /// What its frame cells are, by name.
    numbers: HashMap<&'static str, f64>,
    /// The highest `ID` the drop gave (the instance's, or its last member's).
    highest: u32,
    /// Which sizes the new master keeps as a formula under a lock (width, height: `shapes::keeps`).
    keeps: (bool, bool),
}

/// What a changed shape needs after the recalculation.
struct Done {
    id: u32,
    at: ShapeRef,
    old: Old,
    /// Where each connection point of a two-dimensional shape was before the change, by its number, as a share of the box (R31 (b)): [`old_places`].
    places: Vec<(u32, P)>,
    /// The cells the new master's `ReplaceCopyCells` names that the shape had, read before the change (`change_copy.rs`).
    carry: Vec<super::change_copy::Carried>,
    /// The classifier lists the shape was an item of, laid out again once it is changed (R31 (d)): [`lay_out_lists`].
    lists: Vec<u32>,
}

fn top_sheet(mid: u32, at: usize) -> SheetRef {
    SheetRef::Shape(ShapeRef::top(Owner::Master(mid), u32::try_from(at).unwrap_or(u32::MAX)))
}

/// Brings the master into the document, as a drop on `page` does.
fn bring(doc: &mut Document, page: u32, to: &Replacement<'_>) -> Result<(u32, Option<Brought>), Problem> {
    match to {
        Replacement::Builtin(spec) => {
            let units = stencil::Units::of_page(doc, page);
            Ok((stencil::ensure_master_in(doc, spec, units)?, None))
        }
        Replacement::Opened { stencil, entry } => {
            let named = crate::text::shown(&entry.name, 64);
            if entry.top_shapes == 0 {
                return Err(Problem::failed(format!("master `{named}` holds no shapes, so no shape can be changed to it")));
            }
            let refused = |why: String| Problem::failed(format!("master `{named}` cannot be used: {why}"));
            let (from, position) = stencil.source(entry).map_err(refused)?;
            let brought = stencil::bring_master(doc, &from, position, stencil.identity(entry)).map_err(|r| refused(r.to_string()))?;
            Ok((brought.id, Some(brought)))
        }
    }
}

/// What the document's own master says: its dimension, its locks, whether it has text. A master of several top-level shapes is a group, so two-dimensional, and
/// says nothing of the locks (there is no one shape to say them).
fn master_facts(doc: &Document, mid: u32) -> Result<NewMaster, Problem> {
    let master = doc.master(mid).ok_or_else(|| Problem::failed("the master went away"))?;
    let live: Vec<usize> = master.shapes.iter().enumerate().filter(|(_, s)| !s.del).map(|(at, _)| at).collect();
    let name = master.name.as_deref().or(master.name_u.as_deref()).unwrap_or("Shape").to_owned();
    let reader = Reader::new(doc);
    match live.as_slice() {
        [] => Err(Problem::failed(format!("master `{}` holds no shapes, so no shape can be changed to it", crate::text::shown(&name, 64)))),
        [only] => {
            let sheet = top_sheet(mid, *only);
            let shape = master.shapes.get(*only).ok_or_else(|| Problem::failed("the master went away"))?;
            let flag = |cell: &str| reader.number(&sheet, cell) != 0.0;
            Ok(NewMaster {
                id: mid,
                name,
                one_d: reader.is_one_d(&sheet),
                has_text: shape.text.as_ref().is_some_and(|t| !t.parts.is_empty()),
                locks: Locks { format: flag("ReplaceLockFormat"), data: flag("ReplaceLockShapeData"), text: flag("ReplaceLockText") },
                replace_locked: flag("LockReplace"),
                copy: super::change_copy::list_of(doc, &sheet),
                sheet: Some(sheet),
                links: Some(shape.sheet.links),
            })
        }
        _ => Ok(NewMaster {
            id: mid,
            name,
            one_d: false,
            has_text: false,
            locks: Locks::default(),
            replace_locked: false,
            sheet: None,
            copy: Vec::new(),
            links: None,
        }),
    }
}

/// The style links a changed shape keeps as its own: those of `links` that name another style than the new master's one shape links for the family, no link counting as
/// the root's, which is what a shape with none reads. A link that is the master's says nothing the master does not (DiaCraft follows the master shape's link when the instance has none,
/// step 3), and the VSDX application reads an instance's own link before the master's cells of that family, so it would hide the master's line ends, pattern and fill
/// there: the connector tool's links to the root, on a connector changed to a connector master, are dropped. `master` is `None` for a master of several shapes: every link is kept.
fn own_links(links: Links, master: Option<Links>) -> Links {
    let Some(master) = master else { return links };
    let own = |mine: Option<u32>, masters: Option<u32>| mine.filter(|id| *id != masters.unwrap_or(0));
    Links { line: own(links.line, master.line), fill: own(links.fill, master.fill), text: own(links.text, master.text) }
}

/// The locks that turn swapping off for the document and for the page (`DocLockReplace`, `PageLockReplace`).
fn check_locks(doc: &Document, page: u32) -> Result<(), Problem> {
    if let Some(why) = swapping_locked(doc) {
        return Err(Problem::failed(why));
    }
    let reader = Reader::new(doc);
    if reader.number(&SheetRef::Page(page), "PageLockReplace") != 0.0 {
        return Err(Problem::failed(format!("shapes cannot be swapped on page {page}: its PageLockReplace is on")));
    }
    Ok(())
}

/// Why swapping is turned off in the whole document, if it is (`DocLockReplace`): for the command's `enabled`.
pub(crate) fn swapping_locked(doc: &Document) -> Option<&'static str> {
    (Reader::new(doc).number(&SheetRef::Document, "DocLockReplace") != 0.0)
        .then_some("shapes cannot be swapped in this document: its DocLockReplace is on")
}

fn kind_word(one_d: bool) -> &'static str {
    if one_d { "one-dimensional" } else { "two-dimensional" }
}

fn classify(doc: &Document, at: &ShapeRef, id: u32, new: &NewMaster) -> Verdict {
    let Some(shape) = doc.shape(at) else { return Verdict::Skip(format!("shape {id} went away")) };
    match shape.kind {
        ShapeType::Guide => return Verdict::Skip(format!("shape {id} is a guide, which has no master to change")),
        ShapeType::Foreign => return Verdict::Skip(format!("shape {id} is a picture or an object, which cannot be changed to a master")),
        _ => {}
    }
    if shape.master_shape.is_some() {
        return Verdict::Skip(format!("shape {id} is a part of an instance of a group master: change the whole shape, or ungroup it first"));
    }
    if shape.master == Some(new.id) {
        return Verdict::Unchanged;
    }
    if shape.children.iter().any(|c| c.master_shape.is_none()) {
        return Verdict::Skip(format!(
            "shape {id} is a group of shapes of your own, which a master would replace: change its members, or ungroup it first"
        ));
    }
    let reader = Reader::new(doc);
    let sheet = SheetRef::Shape(at.clone());
    if reader.number(&sheet, "LockReplace") != 0.0 {
        return Verdict::Skip(format!("shape {id} is locked against swapping (LockReplace)"));
    }
    let one_d = reader.is_one_d(&sheet);
    if one_d != new.one_d {
        return Verdict::Skip(format!(
            "shape {id} is {} and master `{}` is {}: a shape is changed only to a master of its own dimension",
            kind_word(one_d),
            crate::text::shown(&new.name, 64),
            kind_word(new.one_d)
        ));
    }
    let rows = reader.resolver().rows_held(&sheet, &SectionKey::new("Property", None)).unwrap_or(0);
    if rows > MAX_DATA_ROWS {
        return Verdict::Skip(format!("shape {id} holds {rows} data rows, more than the {MAX_DATA_ROWS} a change carries over"));
    }
    Verdict::Change
}

/// A cell as a number the shape has now, held as a constant with its unit.
fn constant_of(res: &Resolver<'_>, sheet: &SheetRef, name: &str) -> Option<Cell> {
    let found = res.resolve(sheet, &CellAddr::direct(name))?;
    let value = found.value.cell.and_then(|c| c.value.clone())?;
    let unit = found.value.cell.and_then(|c| c.unit.clone()).or_else(|| found.formula.cell.and_then(|c| c.unit.clone()));
    Some(Cell { value: Some(value), unit, ..Cell::default() })
}

fn note_step() {
    crate::tally::draw::merge_step();
}

fn is_local(sheet: &Sheet, name: &str) -> bool {
    sheet.cell(name).is_some_and(|c| c.origin() == Origin::Local)
}

fn number_of(cell: &Cell) -> Option<f64> {
    cell.value.as_ref().and_then(Value::number).filter(|n| n.is_finite())
}

/// A data row cell as the shape is to hold it: the shape's own cell as it is, any other as the constant it has now.
pub(super) fn kept_cell(found: &Resolved<'_>) -> Option<Cell> {
    if found.formula.source == Source::Local
        && let Some(cell) = found.formula.cell
    {
        return Some(cell.clone());
    }
    let value = found.value.cell.and_then(|c| c.value.clone())?;
    let unit = found.value.cell.and_then(|c| c.unit.clone()).or_else(|| found.formula.cell.and_then(|c| c.unit.clone()));
    Some(Cell { value: Some(value), unit, ..Cell::default() })
}

fn gather(doc: &Document, at: &ShapeRef, id: u32) -> Result<Old, Problem> {
    let shape = doc.shape(at).cloned().ok_or_else(|| Problem::failed("the shape went away"))?;
    let reader = Reader::new(doc);
    let res = reader.resolver();
    let sheet = SheetRef::Shape(at.clone());
    let one_d = reader.is_one_d(&sheet);
    let pose: Pose = reader.pose(&sheet);
    let (w, h) = (reader.number(&sheet, "Width"), reader.number(&sheet, "Height"));
    let centre = pose.up((w / 2.0, h / 2.0));
    let mut frozen: Vec<(&'static str, Cell)> = Vec::new();
    let names: &[&'static str] =
        if one_d { &["BeginX", "BeginY", "EndX", "EndY"] } else { &["PinX", "PinY", "Width", "Height", "Angle", "FlipX", "FlipY"] };
    for name in names.iter().copied() {
        if !is_local(&shape.sheet, name)
            && let Some(cell) = constant_of(res, &sheet, name)
        {
            frozen.push((name, cell));
        }
    }
    if one_d {
        // The cells that put a connector's frame between its ends, for each one it inherited (the new master may hold other formulas for it).
        let end = |name: &str| reader.number(&sheet, name);
        for (name, cell) in frame_cells((end("BeginX"), end("BeginY")), (end("EndX"), end("EndY"))) {
            if !is_local(&shape.sheet, name) {
                frozen.push((name, cell));
            }
        }
    }
    let mut data = Vec::new();
    if let Some(Ok(rows)) = res.effective_rows_within(&sheet, &SectionKey::new("Property", None), MAX_DATA_ROWS) {
        for row in rows {
            let cells: Vec<(CellName, Cell)> = row.cells.iter().filter_map(|(name, found)| kept_cell(found).map(|c| (name.clone(), c))).collect();
            data.push(OwnedRow { key: row.key, row_type: row.row_type, cells });
        }
    }
    // A name given by itself, the old master's name alone or one that ends in the `ID`, takes the new master's name.
    let old_master = shape.master.and_then(|m| doc.master(m));
    let auto_name = shape.name.as_deref().is_some_and(|n| super::names::is_automatic(n, id, old_master.map(|m| &**m)))
        && shape.raw.get("IsCustomName") != Some("1");
    let stem = super::change_ids::stem_of(doc, &shape);
    let removed: Vec<u32> = below(doc, at).iter().filter_map(|r| doc.shape(r).map(|s| s.id)).collect();
    Ok(Old { shape, one_d, centre, frozen, data, auto_name, stem, removed, nested: at.path.len() > 1, by_master: None })
}

/// Whether the shape's `Width` and its `Height`, each alone, are its master's, as the values read (R31 (c): a drop writes both as cells of the
/// shape's own, so whether a cell is local says nothing). A shape with no master is at no master's size. A turn or a flip makes no difference: the shape keeps its `Angle`
/// (observed) and its flips (project rule) as cells of its own where the new master would give another value, as always kept them.
fn at_masters_size(doc: &Document, at: &ShapeRef) -> (bool, bool) {
    let reader = Reader::new(doc);
    let sheet = SheetRef::Shape(at.clone());
    // A link to a master that leads nowhere (the `Err` of `master_step`) resolves as if the shape had none, as every read of its cells does: it is at no
    // master's size and keeps its own, so the error is not reported.
    let master = reader.resolver().master_step(at).ok().flatten().map(|step| SheetRef::Shape(step.shape));
    let same = |name: &str| master.as_ref().is_some_and(|m| (reader.number(&sheet, name) - reader.number(m, name)).abs() <= SAME_SIZE);
    (same("Width"), same("Height"))
}

// ---------------------------------------------------------------------------------------------------------------------------- the merge

/// `Width` and `Height` of a free shape, each alone: **the new master's where the old shape's was its old master's**, and the old shape's
/// otherwise, a cell of the shape's own either way (R31 (c)). The new master's is the new instance's cell, which a drop writes, or the number the instance has
/// when the master supplies it; a size the new master keeps as a formula under a lock stays the master's, as a size the old shape did not hold does.
fn size_by_master(
    cells: &mut BTreeMap<CellName, Cell>,
    old: &Old,
    base: Option<&Sheet>,
    new_numbers: &HashMap<&'static str, f64>,
    keeps: (bool, bool),
    (width, height): (bool, bool),
) -> Result<(), Problem> {
    for (name, at_master, kept) in [("Width", width, keeps.0), ("Height", height, keeps.1)] {
        let cell = if at_master {
            if kept || base.and_then(|b| b.cell(name)).is_some() {
                continue;
            }
            let Some(n) = new_numbers.get(name).copied().and_then(Value::from_number) else { continue };
            Cell { value: Some(n), unit: Some(Arc::from("IN")), ..Cell::default() }
        } else {
            let own = old.shape.sheet.cell(name).filter(|c| c.origin() == Origin::Local);
            let frozen = || old.frozen.iter().find(|(n, _)| *n == name).map(|(_, c)| c);
            match own.or_else(|| if kept { None } else { frozen() }) {
                Some(cell) => cell.clone(),
                None => continue,
            }
        };
        put_cell(cells, CellName::new(name), cell)?;
    }
    Ok(())
}

/// Whether a cell directly under a shape is formatting of the line, fill or text (the cells a style family reaches).
fn is_format(name: &str) -> bool {
    diacraft_doc::cell_info(None, name).class.family().is_some()
}

/// A cell put in the merged sheet: refused in words when the sheet would hold more cells than a sheet may, which stops the copy at the cap and not after it.
fn put_cell(cells: &mut BTreeMap<CellName, Cell>, name: CellName, cell: Cell) -> Result<(), Problem> {
    cells.insert(name, cell);
    if cells.len() > MAX_CELLS_PER_CONTAINER {
        return Err(Problem::failed(format!(
            "the changed shape would hold more than {MAX_CELLS_PER_CONTAINER} cells of its own, the most a sheet holds: use a master with fewer, or take cells off the shape first"
        )));
    }
    Ok(())
}

/// The sheet the changed shape holds: the new instance's cells (a two-dimensional shape), the old shape's own cells over them, and the frame cells the
/// old master had supplied, with the sections that stay. **Bounded before it is copied**: a sheet that already holds more than a
/// sheet may is refused at once, the cells are copied up to the most a sheet holds and no further, the sections that stay and the new instance's are found by a set
/// of their keys (one look for each, not a search of the list for each), and the result is checked against every limit of a sheet (`Sheet::check_limits`).
fn merged_sheet(
    old: &Old,
    base: Option<&Sheet>,
    new_numbers: &HashMap<&'static str, f64>,
    locks: Locks,
    keeps: (bool, bool),
) -> Result<Sheet, Problem> {
    let held = &old.shape.sheet;
    let too_many = |what: &str, n: usize, most: usize| {
        Problem::failed(format!("a sheet of the shape or of the new master holds {n} {what}, more than the {most} a sheet may hold"))
    };
    for (what, n, most) in [
        ("cells", held.cells.len(), MAX_CELLS_PER_CONTAINER),
        ("cells", base.map_or(0, |b| b.cells.len()), MAX_CELLS_PER_CONTAINER),
        ("sections", held.sections.len(), MAX_SECTIONS_PER_SHEET),
        ("sections", base.map_or(0, |b| b.sections.len()), MAX_SECTIONS_PER_SHEET),
    ] {
        if n > most {
            return Err(too_many(what, n, most));
        }
    }
    let mut cells = diacraft_doc::Cells::new();
    if let Some(b) = base {
        for (name, cell) in &b.cells {
            put_cell(&mut cells, name.clone(), cell.clone())?;
        }
    }
    merge_phases::copy_old_cells(&mut cells, old, base, new_numbers, locks, keeps)?;
    let (sections, links) = merge_phases::pin_and_sections(&mut cells, old, base, locks)?;
    merge_phases::assemble_sheet(old, locks, cells, sections, links)
}

/// The `User` section of a two-dimensional shape without the marker of the points a doubling made: `None` when the section holds no such row (or is
/// not a `User` section, or the shape is one-dimensional and keeps its points), `Some(None)` when nothing else is in it and it goes, else the section without the row.
fn marker_free(section: &Section, one_d: bool) -> Option<Option<Section>> {
    let is_marker = |row: &diacraft_doc::Row| row.name.as_deref() == Some(super::conn_marker::MARKER_ROW);
    if one_d || section.name.as_str() != "User" || !section.rows.iter().any(|row| is_marker(row)) {
        return None;
    }
    let mut without = section.clone();
    without.retain_rows(|row| !is_marker(row));
    let bare = without.rows.is_empty()
        && without.cells.is_empty()
        && !without.del
        && without.raw.is_empty()
        && without.passthrough.is_empty()
        && without.ext.is_empty();
    Some(if bare { None } else { Some(without) })
}

/// Whether a section of the old shape goes with the change (the new master's takes its place): a two-dimensional shape's outline and points are the new master's, its shape data is carried
/// over row by row, and the gradients are formatting.
fn replaced(old: &Old, locks: Locks, section: &Section) -> bool {
    let name = section.name.as_str();
    (!old.one_d && matches!(name, "Geometry" | "Connection"))
        || name == "Property"
        || (locks.format && matches!(name, "FillGradient" | "LineGradient"))
}

/// The shape as it is once it is changed: the old shape, with the new master, members and `Type`, and the merged sheet.
fn merged_shape(
    old: &Old,
    new: &NewMaster,
    dropped: Option<&Shape>,
    (new_numbers, keeps): (&HashMap<&'static str, f64>, (bool, bool)),
    name: Option<Arc<str>>,
) -> Result<Shape, Problem> {
    let mut sheet = merged_sheet(old, dropped.map(|d| &*d.sheet), new_numbers, new.locks, keeps)?;
    sheet.links = own_links(sheet.links, new.links);
    let mut shape = (*old.shape).clone();
    shape.master = Some(new.id);
    shape.master_shape = None;
    shape.del = false;
    if let Some(d) = dropped {
        shape.kind = d.kind.clone();
        // The members are the new master's: the unknown nodes among the old ones stay after the member of the same `ID`, and go with the member before it when there is none.
        shape.edit_members(|members| *members = d.children.clone());
    }
    // The nodes of the shape count the cells and the sections of its sheet, which is made again.
    shape.passthrough = owner_places_after_where(&old.shape.passthrough, &old.shape.sheet, &sheet, |section| !replaced(old, new.locks, section));
    shape.sheet = Arc::new(sheet);
    if let Some(name) = name {
        super::names::set_name(&mut shape, name);
    }
    if new.locks.text && new.has_text {
        shape.text = None;
    }
    Ok(shape)
}

/// The numbers a cell of the new instance has, by name, for the frame cells that are compared.
fn numbers_of(doc: &Document, at: &ShapeRef) -> HashMap<&'static str, f64> {
    let reader = Reader::new(doc);
    let sheet = SheetRef::Shape(at.clone());
    ["Width", "Height", "Angle", "FlipX", "FlipY"].into_iter().map(|name| (name, reader.number(&sheet, name))).collect()
}

/// Drops an instance of the master on the page, as `shape.drop` does, and takes it off the page again.
fn drop_instance(doc: &mut Document, page: u32, to: &Replacement<'_>, above: u32, takes_the_id_of: u32) -> Result<Dropped, Problem> {
    let (id, highest) = match to {
        Replacement::Builtin(spec) => {
            // The trial instance is no drop on the page: the shape it stands in for keeps the size it has, so the page's drawing scale does not scale it (`drop_scale.rs`).
            let info = super::drop_shape_following(doc, page, spec, (0.0, 0.0), above, super::Follow::Never)?;
            // The members of a group master's instance have `ID`s above its own: the highest on the page is the last of them.
            let highest = super::page_stats(doc, page).map_or(info.id, |(highest, _)| highest.max(info.id));
            (info.id, highest)
        }
        Replacement::Opened { stencil, entry } => {
            let done = stencil::drop_opened_following(doc, page, stencil, entry, (0.0, 0.0), above, super::Follow::Never)?;
            (done.info.id, done.highest_id)
        }
    };
    // A drop puts the new shape at the end of the page's own list, and its `ID` is above every other on the page, so it is the one shape with that `ID`: it is looked for
    // from the end of that list, where a search of the page from its top would walk the whole page for each shape changed.
    let list = &doc.page(page).ok_or_else(|| Problem::failed("the page went away"))?.shapes;
    let place = list.iter().rposition(|s| s.id == id).ok_or_else(|| Problem::failed("the new shape went away"))?;
    let at = ShapeRef::top(Owner::Page(page), u32::try_from(place).map_err(|_| Problem::failed("a page holds too many shapes"))?);
    let numbers = numbers_of(doc, &at);
    let keeps = super::shapes::kept_sizes(&Reader::new(doc), &SheetRef::Shape(at.clone()));
    let list = &mut page_mut(doc, page).ok_or_else(|| Problem::failed("the page went away"))?.shapes;
    let shape = list.remove(place).ok_or_else(|| Problem::failed("the new shape went away"))?;
    // The members' formulas name the new instance by its `ID` (a member's pin and size are formulas of the group's: `tie_to_group`); the shape that takes them keeps its own.
    let mut shape = Arc::unwrap_or_clone(shape);
    rehome(&mut shape, &HashMap::from([(id, takes_the_id_of)]), 0);
    Ok(Dropped { id, shape: Arc::new(shape), numbers, highest, keeps })
}

/// How many shapes are below `shape`, counted no further than `cap + 1`: iterative, and no deeper than the model allows.
fn members_below(shape: &Shape, cap: usize) -> usize {
    let mut count = 0_usize;
    let mut work: Vec<(&diacraft_doc::ShapeList, usize)> = vec![(&shape.children, 1)];
    while let Some((list, depth)) = work.pop() {
        count = count.saturating_add(list.len());
        if count > cap {
            return count;
        }
        if depth < MAX_SHAPE_DEPTH {
            work.extend(list.iter().filter(|c| !c.children.is_empty()).map(|c| (&c.children, depth + 1)));
        }
    }
    count
}

/// A shape and everything below it with the `Sheet.<id>!` references in their formulas rewritten by `map`, as deep as the model allows and no deeper.
fn rehome(shape: &mut Shape, map: &HashMap<u32, u32>, depth: usize) {
    shape.sheet = super::remap::remap_sheet(&shape.sheet, map, false);
    if depth >= MAX_SHAPE_DEPTH {
        return;
    }
    for at in 0..shape.children.len() {
        if let Some(child) = shape.children.get_mut(at) {
            rehome(Arc::make_mut(child), map, depth + 1);
        }
    }
}

// ---------------------------------------------------------------------------------------------------------------------------- shape data

/// Gives the shape the data rows it had, where the new master does not give the same.
fn write_data(doc: &mut Document, page: u32, at: &ShapeRef, rows: &[OwnedRow], locked: bool) -> Result<(), Problem> {
    if rows.is_empty() {
        return Ok(());
    }
    let mut section = Section::new("Property", None);
    {
        let res = Resolver::new(doc);
        let sheet = SheetRef::Shape(at.clone());
        let key = SectionKey::new("Property", None);
        let held = res.effective_rows_within(&sheet, &key, MAX_DATA_ROWS).and_then(Result::ok).unwrap_or_default();
        for row in rows {
            let present = held.iter().find(|h| h.key == row.key);
            if locked && present.is_some() {
                continue;
            }
            let mut cells = diacraft_doc::Cells::new();
            for (name, cell) in &row.cells {
                let same = present.is_some_and(|p| {
                    cell.formula == diacraft_doc::FormulaSlot::Absent
                        && p.cells.iter().any(|(n, found)| {
                            n == name
                                && found.value.cell.is_some_and(|c| {
                                    c.value.as_ref().map(Value::text) == cell.value.as_ref().map(Value::text)
                                        && c.unit.as_deref() == cell.unit.as_deref()
                                })
                        })
                });
                if !same {
                    cells.insert(name.clone(), cell.clone());
                }
            }
            if cells.is_empty() && present.is_some() {
                continue;
            }
            let mut made = Row { cells, ..Row::default() };
            match &row.key {
                RowKey::Name(n) => made.name = Some(Arc::clone(n)),
                RowKey::Ix(ix) => made.ix = Some(*ix),
            }
            if present.is_none_or(|p| p.row_type != row.row_type) {
                made.row_type = row.row_type.clone();
            }
            section.rows.push(Arc::new(made));
        }
    }
    if section.rows.is_empty() {
        return Ok(());
    }
    let shape = shape_mut(doc, page, &at.path).ok_or_else(|| Problem::failed("the shape went away"))?;
    let mut counted = shape.counted_sheet();
    counted.push_section(Arc::new(section));
    counted.sheet.check_limits()?;
    Ok(())
}

// ---------------------------------------------------------------------------------------------------------------------------- the change

/// The cells a change writes, which what reads them is worked out again from.
fn written(at: &ShapeRef, one_d: bool) -> Vec<(SheetRef, CellAddr)> {
    let names: &[&str] = if one_d {
        &["BeginX", "BeginY", "EndX", "EndY", "PinX", "PinY", "Width", "Height", "LocPinX", "LocPinY", "Angle"]
    } else {
        &["PinX", "PinY", "Width", "Height", "LocPinX", "LocPinY", "Angle", "FlipX", "FlipY"]
    };
    names.iter().map(|name| (SheetRef::Shape(at.clone()), CellAddr::direct(name))).collect()
}

/// An item of a classifier list takes its new master's size (R31 (d)): the list's layout gives an item its width and height, so none of the old
/// item's `Width` or `Height` is written, its own or the old master's (is for a shape no list lays out).
fn as_list_item(old: &mut Old) {
    old.frozen.retain(|(name, _)| !matches!(*name, "Width" | "Height"));
    let shape = Arc::make_mut(&mut old.shape);
    let sheet = Arc::make_mut(&mut shape.sheet);
    for name in ["Width", "Height"] {
        sheet.remove_cell(&CellAddr::direct(name));
    }
}

/// Lays out again each classifier list a changed shape was an item of, once, in the change's step (R31 (d)): the step after the edit matches a list's items by their `ID`s and
/// passes over one with a new `ID` (`container::follow_edit`).
fn lay_out_lists(doc: &mut Document, page: u32, done: &[Done]) -> Result<(), Problem> {
    let mut seen: HashSet<u32> = HashSet::new();
    for list in done.iter().flat_map(|d| d.lists.iter().copied()) {
        if seen.insert(list) {
            super::container::lay_out_classifier(doc, page, list)?;
        }
    }
    Ok(())
}

/// Puts the centre of a two-dimensional shape's box back where it was, when the new master's pin is elsewhere in the box. A pin that is a
/// formula is left: the shape holds it of its own.
fn recentre(doc: &mut Document, done: &Done) -> Result<bool, Problem> {
    // A shape sized by its masters keeps its pin, not the middle of its box (R31 (c): the Triangle's pin, a third of its height up, at the Rectangle's).
    if done.old.one_d || done.old.by_master.is_some() {
        return Ok(false);
    }
    let (now, sheet, own) = {
        let reader = Reader::new(doc);
        let sheet = SheetRef::Shape(done.at.clone());
        let pose = reader.pose(&sheet);
        let now = pose.up((reader.number(&sheet, "Width") / 2.0, reader.number(&sheet, "Height") / 2.0));
        let shape = doc.shape(&done.at).ok_or_else(|| Problem::failed("the shape went away"))?;
        let constant = |name: &str| shape.sheet.cell(name).is_some_and(|c| !c.owns_formula());
        (now, sheet, constant("PinX") && constant("PinY"))
    };
    let (dx, dy) = (done.old.centre.0 - now.0, done.old.centre.1 - now.1);
    if !own || (dx.abs() <= EPS && dy.abs() <= EPS) || !dx.is_finite() || !dy.is_finite() {
        return Ok(false);
    }
    let reader = Reader::new(doc);
    let pin = (reader.number(&sheet, "PinX"), reader.number(&sheet, "PinY"));
    write_length(doc, &sheet, "PinX", super::checked("PinX", pin.0 + dx)?)?;
    write_length(doc, &sheet, "PinY", super::checked("PinY", pin.1 + dy)?)?;
    Ok(true)
}

pub(crate) fn glue_index(c: &diacraft_doc::Connect) -> Option<u32> {
    c.to_part?.checked_sub(TO_PART_BASE)
}

/// The end of a connector that a `Connect` row is for, as a `Connect` row says it (the X cell).
fn which_of(c: &diacraft_doc::Connect) -> Option<Which> {
    match c.from_cell.as_deref() {
        Some("BeginX") => Some(Which::Begin),
        Some("EndX") => Some(Which::End),
        _ => None,
    }
}

/// Where each connection point of the shape at `at` is, by its number, as a share of the shape's box (`X / Width`, `Y / Height` in its own frame; 0 for a side of no length).
fn old_places(doc: &Document, at: &ShapeRef) -> Vec<(u32, P)> {
    let reader = Reader::new(doc);
    let sheet = SheetRef::Shape(at.clone());
    let (w, h) = (reader.number(&sheet, "Width"), reader.number(&sheet, "Height"));
    let share = |v: f64, of: f64| if of.abs() > EPS && (v / of).is_finite() { v / of } else { 0.0 };
    reader
        .connection_points(at)
        .iter()
        .map(|p| {
            let (x, y) = in_own_frame(&reader, at, (p.x, p.y));
            (p.index, (share(x, w), share(y, h)))
        })
        .collect()
}

/// A point of the page in the shape's own frame, where its box runs from (0, 0) to (`Width`, `Height`): the share of the box a point is at is read there, and not in the
/// parent's frame, which is the same for the old shape and the new one only while the box is (R31 (c) gives the new shape another size).
fn in_own_frame(reader: &Reader<'_>, at: &ShapeRef, p: P) -> P {
    reader.pose(&SheetRef::Shape(at.clone())).down(reader.point_from_page(at, p))
}

/// The point of the shape at `at` (after the change) nearest the place `was`, a share of its box, puts on its frame: the lower number wins a tie (R31 (b), and a project rule where a master
/// has no point at that place). `None` when the shape has no point.
fn nearest_old_place(reader: &Reader<'_>, at: &ShapeRef, was: P) -> Option<u32> {
    let sheet = SheetRef::Shape(at.clone());
    let place = (was.0 * reader.number(&sheet, "Width"), was.1 * reader.number(&sheet, "Height"));
    let mut points: Vec<(u32, f64)> = reader
        .connection_points(at)
        .iter()
        .map(|p| {
            let (x, y) = in_own_frame(reader, at, (p.x, p.y));
            (p.index, (x - place.0).hypot(y - place.1))
        })
        .filter(|(_, d)| d.is_finite())
        .collect();
    points.shared_sort_by_key(|(index, _)| *index);
    let mut best: Option<(u32, f64)> = None;
    for (index, d) in points {
        if best.is_none_or(|(_, b)| d < b - EPS) {
            best = Some((index, d));
        }
    }
    best.map(|(index, _)| index)
}

/// Glues again the ends that were glued to a point of a changed shape (to the point nearest the old point's place, R31 (b)) or to a member that is gone.
fn repair_glue(doc: &mut Document, page: u32, done: &[Done]) -> Result<Vec<Reglued>, Problem> {
    // The shape each id belongs to: the shape that changed, and the members it had.
    let mut owner: HashMap<u32, usize> = HashMap::new();
    for (k, d) in done.iter().enumerate() {
        owner.extend(d.old.removed.iter().map(|gone| (*gone, k)));
    }
    let reader = Reader::new(doc);
    let points: Vec<HashSet<u32>> = done.iter().map(|d| reader.connection_points(&d.at).iter().map(|p| p.index).collect()).collect();
    let by_id: HashMap<u32, usize> = done.iter().enumerate().map(|(k, d)| (d.id, k)).collect();
    // The point each end glued to a point of a changed shape goes to: the one nearest the old point's place (R31 (b)); `None` for an end that stays where it is glued.
    let mut lost: Vec<(u32, Which, usize, Option<u32>)> = Vec::new();
    for c in doc.page(page).map(|p| p.connects.iter()).into_iter().flatten() {
        let Some(which) = which_of(c) else { continue };
        let (target, to) = if let Some(k) = by_id.get(&c.to_sheet) {
            // The shape is the one that changed: an end at a point goes to the point nearest the old one's place (a whole-shape glue stays).
            let Some(index) = glue_index(c) else { continue };
            let Some(d) = done.get(*k) else { continue };
            match d.places.iter().find(|(i, _)| *i == index) {
                Some((_, was)) => match nearest_old_place(&reader, &d.at, *was) {
                    Some(now) if now == index => continue,
                    now => (*k, now),
                },
                // A connector keeps its own points, and a point the old shape did not list stays as the old rule had it.
                None if points.get(*k).is_some_and(|p| p.contains(&index)) => continue,
                None => (*k, None),
            }
        } else if let Some(k) = owner.get(&c.to_sheet) {
            (*k, None)
        } else {
            continue;
        };
        if lost.len() >= MAX_RECONNECTED_ENDS {
            return Err(Problem::failed(format!(
                "more than {MAX_RECONNECTED_ENDS} connector ends are glued to points the new master lacks: change fewer shapes at once"
            )));
        }
        lost.push((c.from_sheet, which, target, to));
    }
    let mut out = Vec::with_capacity(lost.len());
    let mut kept: Vec<(usize, u32, Which)> = Vec::new();
    for (from, which, k, to) in lost {
        let Some(d) = done.get(k) else { continue };
        let any = points.get(k).is_some_and(|p| !p.is_empty());
        let now = if any {
            if reconnect_unsettled(doc, page, from, which, &End::Shape { id: d.id, point: to }).is_ok() {
                kept.push((out.len(), from, which));
            }
            Glued::Left
        } else if release_end(doc, page, from, which).is_ok() {
            Glued::Free
        } else {
            Glued::Left
        };
        out.push(Reglued { connector: from, begin: which == Which::Begin, shape: d.id, now });
    }
    if !kept.is_empty() {
        let mut glue: HashMap<(u32, Which), Option<u32>> = HashMap::new();
        for c in doc.page(page).map(|p| p.connects.iter()).into_iter().flatten() {
            let Some(which) = which_of(c) else { continue };
            glue.entry((c.from_sheet, which)).or_insert_with(|| glue_index(c));
        }
        for (at, from, which) in kept {
            let Some(entry) = out.get_mut(at) else { continue };
            entry.now = glue.get(&(from, which)).copied().flatten().map_or(Glued::Left, Glued::Point);
        }
    }
    Ok(out)
}

/// The `ID` a changed shape takes: its own when it keeps it, else the instance's that was dropped for it, else (a connector, for which none is) the next one free above
/// `floor`.
fn new_id(doc: &Document, page: u32, give: Ids, id: u32, trial: Option<u32>, floor: u32) -> Result<u32, Problem> {
    match (give, trial) {
        (Ids::Keep, _) => Ok(id),
        (Ids::New, Some(trial)) => Ok(trial),
        (Ids::New, None) => super::change_ids::next_free(doc, page, floor),
    }
}

/// Gives the changed shapes their new `ID`s, and what named them names them (`change_ids.rs`), before the recalculation: the rest of the change then reads the shapes by
/// the new ones, and the answer lists them.
fn give_new_ids(doc: &mut Document, page: u32, give: Ids, report: &mut Changed, done: &mut [Done]) -> Result<(), Problem> {
    if give == Ids::Keep {
        report.renumbered.clear();
        return Ok(());
    }
    let moves: Vec<super::change_ids::Move> = done
        .iter()
        .zip(&report.renumbered)
        .map(|(d, (was, now))| super::change_ids::Move {
            at: d.at.clone(),
            was: *was,
            now: *now,
            name: d.old.shape.name_u.clone().or_else(|| d.old.shape.name.clone()),
            stem: d.old.stem.clone(),
        })
        .collect();
    let follow = super::change_ids::renumber(doc, page, &moves)?;
    for (d, (_, now)) in done.iter_mut().zip(&report.renumbered) {
        d.id = *now;
        // What was read of the old shape and is written after this step (its shape data, the cells the new master lists) names the new `ID`s too.
        let Some(follow) = &follow else { continue };
        let Done { at, old, carry, .. } = d;
        for (_, cell) in old.data.iter_mut().flat_map(|row| row.cells.iter_mut()) {
            follow.cell(at, cell);
        }
        for carried in carry.iter_mut() {
            follow.cell(at, &mut carried.cell);
        }
    }
    report.changed = report.renumbered.iter().map(|(_, now)| *now).collect();
    Ok(())
}

/// Changes the shapes `ids` of a page to the master `to`, in one edit of the document the caller makes on a copy, each taking a new `ID`.
/// `above` is the highest `ID` the session has given on the page, as for a drop.
pub fn change_shapes(doc: &mut Document, page: u32, ids: &[u32], to: &Replacement<'_>, above: u32) -> Result<Changed, Problem> {
    change_with(doc, page, ids, to, above, Ids::New)
}

/// [`change_shapes`] with each shape keeping its `ID`: the Org Chart family switch (`relayout/org_family.rs`), which is no Home, Change Shape and reads the positions by their `ID`s
/// after it (no reading of the reference covers it). An automatic name is given again, and **the caller makes the formulas that named a shape by its old name name the new one**
/// (`change_ids::follow_names`).
pub(crate) fn change_shapes_keeping_ids(doc: &mut Document, page: u32, ids: &[u32], to: &Replacement<'_>, above: u32) -> Result<Changed, Problem> {
    change_with(doc, page, ids, to, above, Ids::Keep)
}

fn change_with(doc: &mut Document, page: u32, ids: &[u32], to: &Replacement<'_>, above: u32, give: Ids) -> Result<Changed, Problem> {
    require_page(doc, page)?;
    let ids = distinct(ids);
    if ids.len() > MAX_CHANGED_SHAPES {
        return Err(Problem::bad(format!("`ids` names {} shapes, and at most {MAX_CHANGED_SHAPES} are changed at once", ids.len())));
    }
    check_locks(doc, page)?;
    let named = change_phases::named_on_page(doc, page, &ids)?;
    match change_phases::change_places(doc, page, &ids, to, above, give, &named)? {
        change_phases::Started::Finished(report) => Ok(report),
        change_phases::Started::Running(run) => change_phases::finish(doc, page, run),
    }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/engine/src/draw/change/tests.rs"]
mod tests;
