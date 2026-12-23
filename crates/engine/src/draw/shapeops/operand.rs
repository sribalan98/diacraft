//! The shapes a command works on: whether each may take part (SHAPEOPS-NEEDS, SHAPEOPS-LOCKS), and their geometry in the container's
//! coordinates (`docs/commands/draw.md` "What is read of an operand").
//!
//! [`validate`] finds the shapes in one walk of the page and checks their parent, needs and locks, building nothing. [`read`] turns each
//! operand's shown `Geometry` sections, its effective rows, into paths by the renderer's reader of a row and
//! `diacraft_geom::build_paths_bounded`, carried through the shape's own pose into its container's coordinates. A `NoShow` section is not read;
//! a `NoFill` 0 one gives its fill ring, a fill area when thicker than [`MERGE`] somewhere ([`Sect::takes_fill`]); a `NoFill` 1 or
//! open path cuts for Fragment. Every count is charged to a [`Budget`] before a section is merged or built; the library's own sweep is its
//! limit to set.

mod sect;

pub(super) use sect::Sect;

use std::collections::HashSet;

use diacraft_doc::{CellAddr, Document, RowKey, Shape, ShapeRef, ShapeType, SheetRef};
use diacraft_geom::{Bound, SectionFlags, rules};
use kurbo::{Affine, BezPath, PathEl, Point, Size};

use super::{Budget, MAX_SECTIONS_PER_SHAPE, MERGE, Op, ops};
use crate::draw::layers::{MemberBudget, shape_layers_worked};
use crate::draw::pen::oned::is_drawn_line_at;
use crate::draw::scan::{self, Scan};
use crate::draw::{Problem, Reader};

/// The most rows of the page's `Layer` section that are read, for the locks.
const MAX_LAYERS: usize = 4_096;

/// The most shapes one command takes (the commands' own limit on ids, `cmd::params::MAX_IDS`).
pub(crate) const MAX_OPERANDS: usize = crate::draw::MAX_SHAPES_NAMED;

/// The shapes a command was given, found and checked.
#[derive(Debug)]
pub(super) struct Picked {
    pub scan: Scan,
    /// The shapes in the order the command named them, the first shape first (SHAPEOPS-PRIMARY).
    pub shapes: Vec<(u32, ShapeRef)>,
    /// The path of the container they are in: empty for the page.
    pub parent: Vec<u32>,
}

/// One shape taking part.
#[derive(Debug)]
pub(super) struct Operand {
    pub id: u32,
    pub at: ShapeRef,
    /// `Width` and `Height`, which the relative rows are shares of.
    pub size: (f64, f64),
    /// The shape's own frame to its container's.
    pub map: Affine,
    pub sections: Vec<Sect>,
}

impl Operand {
    /// The fill area: the rings of the sections that have one, together, to be filled by the odd-crossings rule.
    pub(super) fn fill(&self) -> BezPath {
        let mut all = BezPath::new();
        for section in self.sections.iter().filter(|s| s.takes_fill()) {
            for el in section.fill.elements() {
                all.push(*el);
            }
        }
        all
    }

    /// Whether some section has a fill area, judged without a sweep.
    pub(super) fn has_fill(&self) -> bool {
        self.sections.iter().any(Sect::takes_fill)
    }

    /// The cutting lines: the paths of the sections that are open or have `NoFill` 1.
    pub(super) fn cuts(&self) -> Vec<BezPath> {
        self.sections.iter().filter(|s| s.flags.no_fill || s.open).filter(|s| has_segment(&s.stroke)).map(|s| s.stroke.clone()).collect()
    }

    /// Whether the shape has some path to draw.
    pub(super) fn has_path(&self) -> bool {
        self.sections.iter().any(|s| has_segment(&s.stroke))
    }
}

fn has_segment(path: &BezPath) -> bool {
    path.elements().iter().any(|el| !matches!(el, PathEl::MoveTo(_) | PathEl::ClosePath))
}

/// The ids of the shapes on `page` that have a connector's end glued to something: a `Connect` row from them, by an end cell.
fn glued_connectors(doc: &Document, page: u32) -> HashSet<u32> {
    let Some(p) = doc.page(page) else { return HashSet::new() };
    p.connects.iter().filter(|c| matches!(c.from_cell.as_deref(), Some("BeginX" | "BeginY" | "EndX" | "EndY"))).map(|c| c.from_sheet).collect()
}

/// The layers of the page that are locked: the `IX` of each row of its `Layer` section with a `Lock` that is not 0.
fn locked_layers(reader: &Reader<'_>, page: u32) -> Result<HashSet<u32>, Problem> {
    let sheet = SheetRef::Page(page);
    let key = diacraft_doc::SectionKey::new("Layer", None);
    let rows = match reader.resolver().effective_rows_within(&sheet, &key, MAX_LAYERS) {
        None => return Ok(HashSet::new()),
        Some(Ok(rows)) => rows,
        Some(Err(n)) => return Err(Problem::failed(format!("the page has {n} layers, and a shape operation reads at most {MAX_LAYERS}"))),
    };
    Ok(rows
        .into_iter()
        .filter_map(|row| match row.key {
            RowKey::Ix(ix) => (reader.addr_number(&sheet, &CellAddr::in_row("Layer", None, row.key.clone(), "Lock")) != 0.0).then_some(ix),
            RowKey::Name(_) => None,
        })
        .collect())
}

/// Whether the shape is a container or a list: `User.msvStructureType` says so.
fn is_container_or_list(reader: &Reader<'_>, sheet: &SheetRef) -> bool {
    let addr = CellAddr::in_row("User", None, RowKey::name("msvStructureType"), "Value");
    crate::draw::place::select::text_of(reader, sheet, &addr).is_some_and(|t| matches!(t.trim(), "Container" | "List"))
}

/// Whether a layer the shape is on is locked: some layer its **own** `LayerMember` names (a list an instance would take from its master is not read), of the page's
/// table, has `Lock` set. The operands share one budget for their lists, including the texts from formulas with no saved value.
fn on_locked_layer(reader: &Reader<'_>, sheet: &SheetRef, shape: &Shape, locked: &HashSet<u32>, budget: &mut MemberBudget) -> Result<bool, Problem> {
    if locked.is_empty() {
        return Ok(false);
    }
    let list = shape_layers_worked(reader.worked(), || sheet.clone(), shape, budget)?;
    Ok(list.iter().any(|ix| locked.contains(ix)))
}

/// Why the shape may not take part, if it may not.
fn refusal(
    reader: &Reader<'_>,
    id: u32,
    at: &ShapeRef,
    glued: &HashSet<u32>,
    locked: &HashSet<u32>,
    budget: &mut MemberBudget,
) -> Result<Option<String>, Problem> {
    let Some(shape) = reader.doc().shape(at) else { return Ok(None) };
    let sheet = SheetRef::Shape(at.clone());
    let what = |why: &str| Ok(Some(format!("shape {id} {why}")));
    if shape.kind == ShapeType::Group || !shape.children.is_empty() {
        return what("is a group: select inside it, and its members are worked on");
    }
    match shape.kind {
        ShapeType::Guide => return what("is a guide"),
        ShapeType::Foreign => return what("is a picture or an embedded object, which has no geometry of its own to work on"),
        _ => {}
    }
    if is_container_or_list(reader, &sheet) || super::ties::holds_members(reader, &sheet) {
        return what("is a container or a list");
    }
    if (reader.is_one_d(&sheet) && glued.contains(&id)) || reader.is_routed(&sheet) {
        return what("is a connector");
    }
    if on_locked_layer(reader, &sheet, shape, locked, budget)? {
        return what("is on a locked layer");
    }
    Ok(None)
}

/// Why a command that edits the geometry of **one shape on its own** (Edit Points) cannot work on the shape `id` at `at` of a page, as [`refusal`] says it, with the page's
/// connectors and locked layers read for it: `None` when it may be worked on. `drawn_on`: a drawing tool carries the path on, so the glue of a drawn line's ends is no bar,
/// since it goes with its ends.
pub(crate) fn why_not(doc: &Document, page: u32, id: u32, at: &ShapeRef, drawn_on: bool) -> Result<Option<String>, Problem> {
    let reader = Reader::new(doc);
    let glued = if drawn_on && is_drawn_line_at(&reader, at) { HashSet::new() } else { glued_connectors(doc, page) };
    refusal(&reader, id, at, &glued, &locked_layers(&reader, page)?, &mut MemberBudget::default())
}

/// Finds the shapes named, checks them against what the command needs, and says why not in words: the document is not changed and nothing
/// is built. The first of `ids` is the first shape.
pub(super) fn validate(doc: &Document, page: u32, op: Op, ids: &[u32]) -> Result<Picked, Problem> {
    validate_with_budget(doc, page, op, ids, MemberBudget::default())
}

fn validate_with_budget(doc: &Document, page: u32, op: Op, ids: &[u32], mut budget: MemberBudget) -> Result<Picked, Problem> {
    let ids = scan::distinct(ids);
    if ids.len() > MAX_OPERANDS {
        return Err(Problem::bad(format!("{} takes at most {MAX_OPERANDS} shapes", op.name())));
    }
    if ids.len() < op.fewest() {
        let need = if op.fewest() == 1 { "a shape" } else { "two shapes at least" };
        return Err(Problem::bad(format!("{} needs {need} (a shape named twice counts once)", op.name())));
    }
    let (found, document_order) = scan::named(doc, page, &ids)?;
    let by_id: std::collections::HashMap<u32, ShapeRef> = document_order.into_iter().collect();
    let shapes: Vec<(u32, ShapeRef)> = ids.iter().filter_map(|id| by_id.get(id).map(|at| (*id, at.clone()))).collect();
    let parent: Vec<u32> = shapes.first().and_then(|(_, at)| at.path.split_last().map(|(_, up)| up.to_vec())).unwrap_or_default();
    if shapes.iter().any(|(_, at)| at.path.split_last().map(|(_, up)| up) != Some(parent.as_slice())) {
        return Err(Problem::bad("the shapes are not all on the page or all members of one group: select shapes that share one container"));
    }
    let reader = Reader::new(doc);
    let (glued, locked) = (glued_connectors(doc, page), locked_layers(&reader, page)?);
    for (id, at) in &shapes {
        if let Some(why) = refusal(&reader, *id, at, &glued, &locked, &mut budget)? {
            return Err(Problem::bad(format!("{} cannot work on it: {why}", op.name())));
        }
    }
    // The locks: a command that deletes an operand is refused when the operand cannot be deleted; a command that changes an operand's vertices (Subtract's first
    // shape, every shape of Fit Curve) is refused when they are locked. Offset deletes and changes nothing, so no lock refuses it.
    for (k, (id, at)) in shapes.iter().enumerate() {
        let sheet = SheetRef::Shape(at.clone());
        if op.deletes(k) && reader.number(&sheet, "LockDelete") != 0.0 {
            return Err(Problem::bad(format!("shape {id} cannot be deleted (`LockDelete`), so {} is refused", op.name())));
        }
        // A member of a group whose `LockGroup` is on is not deleted either.
        if op.deletes(k)
            && let Some(group) = crate::draw::protect::locked_group_above(doc, &reader, at)
        {
            return Err(Problem::bad(format!("shape {id} is in {group}, whose members are locked (`LockGroup`), so {} is refused", op.name())));
        }
        if op.edits_vertices(k) && reader.number(&sheet, "LockVtxEdit") != 0.0 {
            return Err(Problem::bad(format!("shape {id} has its vertices locked (`LockVtxEdit`), so {} is refused", op.name())));
        }
    }
    // A locked container loses no member to an operation either.
    let gone: Vec<(u32, ShapeRef)> = shapes.iter().enumerate().filter(|(k, _)| op.deletes(*k)).map(|(_, found)| found.clone()).collect();
    crate::draw::container::regroup::refuse_lost(doc, page, &gone, &format!("deleted by {}", op.name()))?;
    Ok(Picked { scan: found, shapes, parent })
}

/// What it costs to read the constructors of a section's rows (`PolylineTo`'s `A`, `NURBSTo`'s `E`): their bytes, known from their lengths alone.
fn constructor_bytes(rows: &[diacraft_doc::EffectiveRow<'_>]) -> usize {
    rows.iter()
        .filter_map(|row| {
            let name = match row.row_type.as_deref()? {
                "PolylineTo" => "A",
                "NURBSTo" => "E",
                _ => return None,
            };
            row.cells.iter().find(|(n, _)| n.as_str() == name).and_then(|(_, r)| r.value.cell).and_then(|c| c.value.as_ref()).map(|v| v.text().len())
        })
        .fold(0_usize, usize::saturating_add)
}

/// Whether a path has a run that does not come back to its start.
fn has_open_run(path: &BezPath) -> bool {
    let (mut start, mut pen, mut closed_by_close, mut any) = (None::<Point>, None::<Point>, false, false);
    let mut open = false;
    let end_run = |start: Option<Point>, pen: Option<Point>, closed: bool, any: bool, open: &mut bool| {
        if let (Some(s), Some(p)) = (start, pen)
            && any
            && !closed
            && s.distance(p) > MERGE
        {
            *open = true;
        }
    };
    for el in path.elements() {
        match *el {
            PathEl::MoveTo(p) => {
                end_run(start, pen, closed_by_close, any, &mut open);
                (start, pen, closed_by_close, any) = (Some(p), Some(p), false, false);
            }
            PathEl::LineTo(p) | PathEl::QuadTo(_, p) | PathEl::CurveTo(_, _, p) => {
                pen = Some(p);
                any = true;
            }
            PathEl::ClosePath => closed_by_close = true,
        }
    }
    end_run(start, pen, closed_by_close, any, &mut open);
    open
}

fn flag(reader: &Reader<'_>, sheet: &SheetRef, ix: Option<u32>, name: &str) -> bool {
    reader.addr_number(sheet, &CellAddr::in_section("Geometry", ix, name)) != 0.0
}

/// The shown sections of the shape at `at`, built and carried to the container, charged to `budget`.
fn sections(
    reader: &Reader<'_>,
    id: u32,
    at: &ShapeRef,
    size: (f64, f64),
    map: Affine,
    budget: &mut Budget,
    keep_rows: bool,
) -> Result<Vec<Sect>, Problem> {
    let sheet = SheetRef::Shape(at.clone());
    let res = reader.resolver();
    let too_much = |what: &str| Problem::failed(format!("shape {id} has more geometry than a shape operation reads: {what}"));
    let keys = match res.effective_sections_within(&sheet, "Geometry", MAX_SECTIONS_PER_SHAPE) {
        Some(Ok(keys)) => keys,
        Some(Err(n)) => return Err(too_much(&format!("{n} sections, at most {MAX_SECTIONS_PER_SHAPE}"))),
        None => return Ok(Vec::new()),
    };
    let mut out = Vec::new();
    for key in keys {
        // Every section looked at is charged, a hidden one and an empty one too: each costs a lookup, and 4,096 shapes of 1,024 hidden sections are four million.
        budget.sections = budget.sections.checked_sub(1).ok_or_else(|| too_much("too many sections in all the shapes"))?;
        if flag(reader, &sheet, key.ix, "NoShow") {
            continue;
        }
        let Some(raw) = res.rows_held(&sheet, &key).filter(|n| *n > 0) else { continue };
        budget.rows = budget.rows.checked_sub(raw).ok_or_else(|| too_much("too many rows in all the shapes"))?;
        let Some(Ok(rows)) = res.effective_rows_within(&sheet, &key, raw) else { continue };
        budget.bytes = budget.bytes.checked_sub(constructor_bytes(&rows)).ok_or_else(|| too_much("too much constructor text in all the shapes"))?;
        let (geom, _) = reader.worked().geom_rows(&sheet, &key, &rows);
        let bound = Bound { curve_work: budget.work, path_elements: budget.elements };
        let built = diacraft_geom::build_paths_bounded(&geom, Size::new(size.0, size.1), rules::FILL_RUN_JOIN, bound)
            .map_err(|e| too_much(&format!("a section cannot be built ({e})")))?;
        budget.work = budget.work.saturating_sub(built.curve_work);
        let (mut stroke, mut fill) = (built.stroke, built.fill);
        budget.elements = budget.elements.saturating_sub(stroke.elements().len().saturating_add(fill.elements().len()));
        stroke.apply_affine(map);
        fill.apply_affine(map);
        if !(path_is_finite(&stroke) && path_is_finite(&fill)) {
            return Err(Problem::failed(format!("shape {id} has geometry with a number that is not finite")));
        }
        let flags = SectionFlags { no_fill: flag(reader, &sheet, key.ix, "NoFill"), no_line: flag(reader, &sheet, key.ix, "NoLine"), no_show: false };
        out.push(Sect {
            ix: key.ix,
            flags,
            no_snap: flag(reader, &sheet, key.ix, "NoSnap"),
            no_quick_drag: flag(reader, &sheet, key.ix, "NoQuickDrag"),
            row_count: geom.len(),
            rows: if keep_rows { geom } else { Vec::new() },
            covers: ops::may_cover_area(&fill),
            open: has_open_run(&stroke),
            stroke,
            fill,
        });
    }
    Ok(out)
}

fn path_is_finite(path: &BezPath) -> bool {
    path.elements().iter().all(|el| match *el {
        PathEl::MoveTo(p) | PathEl::LineTo(p) => p.is_finite(),
        PathEl::QuadTo(a, p) => a.is_finite() && p.is_finite(),
        PathEl::CurveTo(a, b, p) => a.is_finite() && b.is_finite() && p.is_finite(),
        PathEl::ClosePath => true,
    })
}

/// Reads the operands of a command, in the order they were named, charging `budget`. Refuses what the command needs and a shape lacks: some shown geometry, and
/// for Union, Intersect and Subtract (and for one operand of Fragment) a fill area.
pub(super) fn read(doc: &Document, op: Op, picked: &Picked, budget: &mut Budget) -> Result<Vec<Operand>, Problem> {
    let reader = Reader::new(doc);
    let mut operands = Vec::with_capacity(picked.shapes.len());
    for (id, at) in &picked.shapes {
        let sheet = SheetRef::Shape(at.clone());
        let pose = reader.pose(&sheet);
        let map = pose.to_affine();
        let size = (reader.number(&sheet, "Width"), reader.number(&sheet, "Height"));
        if !(map.as_coeffs().iter().all(|c| c.is_finite()) && size.0.is_finite() && size.1.is_finite()) {
            return Err(Problem::failed(format!("shape {id} has a position or a size that is not a number")));
        }
        // Fit Curve changes a shape in place, in the shape's own frame: its sections are read there, which is where the rows are written. The others work in the container's.
        let into = if op == Op::FitCurve { Affine::IDENTITY } else { map };
        let sections = sections(&reader, *id, at, size, into, budget, op == Op::Combine)?;
        operands.push(Operand { id: *id, at: at.clone(), size, map, sections });
    }
    needs(op, &operands)?;
    Ok(operands)
}

/// The area each shape covers in the container's coordinates, for a check that only looks (OverlappingShapes): the fill rings of the shown sections that have a fill
/// area, together, to be filled by the odd-crossings rule; `None` for a shape that covers no area (an open path, no geometry) or whose geometry a command would refuse to read. Each shape
/// is read within a budget of its own, so a shape that is over it is left out and says nothing of the others. **Locks and layers are not looked at**: a shape on a locked layer has its area.
pub(super) fn fill_areas(doc: &Document, shapes: &[(u32, ShapeRef)]) -> Vec<Option<BezPath>> {
    let reader = Reader::new(doc);
    shapes
        .iter()
        .map(|(id, at)| {
            let sheet = SheetRef::Shape(at.clone());
            let map = reader.pose(&sheet).to_affine();
            let size = (reader.number(&sheet, "Width"), reader.number(&sheet, "Height"));
            if !(map.as_coeffs().iter().all(|c| c.is_finite()) && size.0.is_finite() && size.1.is_finite()) {
                return None;
            }
            let sections = sections(&reader, *id, at, size, map, &mut Budget::new(), false).ok()?;
            let operand = Operand { id: *id, at: at.clone(), size, map, sections };
            operand.has_fill().then(|| operand.fill())
        })
        .collect()
}

/// Whether the shape at `at` shows some path, judged from the types of the rows alone: some shown `Geometry` section (not `NoShow`) with a row that is not a `MoveTo`, in the
/// section as the shape holds it or as its master does. Nothing is built and no cell is read but the section's `NoShow`, and the rows are looked at until one is found.
/// Sections and rows are charged to `budget` as [`sections`] charges them, so that what is scanned is bounded by what a command reads. (A row of the shape that gives a type of
/// its own to one of the master's is not told from the master's: a shape that this finds a path in and the reading does not is refused by the command, with the same words.)
fn shows_a_path(reader: &Reader<'_>, id: u32, at: &ShapeRef, budget: &mut Budget) -> Result<bool, Problem> {
    let sheet = SheetRef::Shape(at.clone());
    let res = reader.resolver();
    let too_much = |what: &str| Problem::failed(format!("shape {id} has more geometry than a shape operation reads: {what}"));
    let keys = match res.effective_sections_within(&sheet, "Geometry", MAX_SECTIONS_PER_SHAPE) {
        Some(Ok(keys)) => keys,
        Some(Err(n)) => return Err(too_much(&format!("{n} sections, at most {MAX_SECTIONS_PER_SHAPE}"))),
        None => return Ok(false),
    };
    for key in keys {
        budget.sections = budget.sections.checked_sub(1).ok_or_else(|| too_much("too many sections in all the shapes"))?;
        if flag(reader, &sheet, key.ix, "NoShow") {
            continue;
        }
        let Some(raw) = res.rows_held(&sheet, &key).filter(|n| *n > 0) else { continue };
        budget.rows = budget.rows.checked_sub(raw).ok_or_else(|| too_much("too many rows in all the shapes"))?;
        let draws = res.section_layers(&sheet, &key).unwrap_or_default().iter().any(|layer| {
            layer.rows.iter().any(|row| {
                crate::tally::draw::path_row_scanned();
                !row.del && row.row_type.as_deref().is_some_and(|kind| !matches!(kind, "MoveTo" | "RelMoveTo"))
            })
        });
        if draws {
            return Ok(true);
        }
    }
    Ok(false)
}

/// Whether Offset or Fit Curve could run on these shapes, as far as what they need of the geometry: a shown path in each, and nothing more. It is the cheap form of
/// [`read`] for the two, which need no fill area: a scan of row types ([`shows_a_path`]), where reading builds every stroke and fill of every shape (a shape of 100,000 rows
/// took 140 ms to be asked about). The document is not changed.
pub(super) fn check_paths(doc: &Document, op: Op, picked: &Picked, budget: &mut Budget) -> Result<(), Problem> {
    let reader = Reader::new(doc);
    for (id, at) in &picked.shapes {
        if !shows_a_path(&reader, *id, at, budget)? {
            return Err(no_geometry(op, *id));
        }
    }
    Ok(())
}

fn no_geometry(op: Op, id: u32) -> Problem {
    Problem::bad(format!("{} cannot work on shape {id}: it has no geometry to draw (text only, or every section hidden)", op.name()))
}

/// What each command needs of the geometry: a path in each operand, and a fill area where the command says so. Whether a shape has a fill area is judged from
/// its rings and not by a sweep of the library (`Sect::takes_fill`): the sweep of an operand costs what its crossings do, which no count here bounds. A ring that passes and
/// covers nothing is refused by the operation's own result.
fn needs(op: Op, operands: &[Operand]) -> Result<(), Problem> {
    for operand in operands {
        if !operand.has_path() {
            return Err(no_geometry(op, operand.id));
        }
        if op.needs_fill_area() && !operand.has_fill() {
            return Err(Problem::bad(format!(
                "{} needs a fill area in each shape, and shape {} has none (only lines, or `NoFill` on every path)",
                op.name(),
                operand.id
            )));
        }
    }
    if op == Op::Fragment && !operands.iter().any(Operand::has_fill) {
        return Err(Problem::bad("Fragment needs a shape with a fill area, which the lines then cut"));
    }
    Ok(())
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/shapeops/operand/tests.rs"]
mod tests;
