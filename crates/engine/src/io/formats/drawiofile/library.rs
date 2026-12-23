//! Library shapes drawn as DiaCraft's own masters (`docs/commands/file.md`; S-R50 to S-R56):
//! the step between the reader and the finish that makes each shape the reader marked an
//! instance of the master the key table names (`diacraft_mxfile::library`). A `figure` row's shape needs no master, and is left alone.
//!
//! The reader makes a shape with a `master` row as the stand-in (S-R13) and marks it with three `User` rows ([`MARK_MASTER`] and the two after it).
//! [`swap_library_shapes`] reads the marks in every path that reads a draw.io file ([`super::open`], [`super::read_unattended`], `external::drawio`)
//! and brings each master in once, charged to the open's room (`library/allowance.rs`): one that does not fit or resolve leaves its shapes the
//! stand-ins they were ([`back_to_stand_ins`]). Each marked sheet becomes an instance that keeps its own local cells, with its text block
//! ([`TEXT_PLACE_CELLS`], [`level_block`]), its connection points ([`connection`], [`settle`]), its parts
//! ([`paint_parts`]) and, for a line master, its ends ([`lay_as_line`]).

mod alike;
mod allowance;
mod swap;

use std::collections::hash_map::Entry;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::{
    Cell, CellAddr, Connect, Connects, Document, FormulaSlot, MAX_SHAPE_DEPTH, Owner, Page, Row, Section, SectionKey, Shape, ShapeList, ShapeRef,
    ShapeType, Sheet, SheetRef, Text, Value,
};
use diacraft_mxfile::error::shown;
use diacraft_mxfile::library::{self, MARK_MASTER, MARK_POINTS, MARK_STANDARD_POINTS, MARK_TEXT, MARK_TEXT_INSIDE};
use diacraft_mxfile::report::{NAME_CHARS, warn};
use diacraft_mxfile::{OnConnector, Report};
use diacraft_sheetxml::model::held_bytes_of;

use crate::draw::{Reader, line_frame_cells, line_thickness};
use crate::stencil::{self, Units};
use alike::Alike;
use allowance::Allowance;

/// How near a row of the master must be to a row of the shape's own to take a connector's glue, in inches: 0.5 px at 100 px to the inch.
const WITHIN: f64 = 0.005;

/// The first row of the shape's own the four standard rows leave free: the rows the reader added for fixed ends come from it on.
const STANDARD_ROWS: u32 = 4;

/// The `ToPart` of a connect to the first row of a shape's connection points: row `ix` is `ToPart` 100 plus `ix`.
const TO_PART_BASE: u32 = 100;

/// The cells of the text block that place it in the box, and its margins, which a save writes with the block's place in
/// the box. They are taken off a label in its box, so that the master's text block shows as the master has it: a block that is not the box (a BPMN
/// event's under it, a C4 person's body) kept them, and a label would slip down its shape with each save and reopen.
const TEXT_PLACE_CELLS: [&str; 11] =
    ["TxtPinX", "TxtPinY", "TxtLocPinX", "TxtLocPinY", "TxtWidth", "TxtHeight", "TxtAngle", "LeftMargin", "RightMargin", "TopMargin", "BottomMargin"];

/// The master's own sizes of the text block of a Text Annotation, as formulas, and how a block level in a frame turned a quarter is sized: as wide as the shape is high. The master's
/// `TxtHeight` formula for the block's width, and its `TxtWidth` for the height.
const TURNED_BLOCK: [(&str, &str, f64); 2] = [("TxtWidth", "Height*1", 1.0), ("TxtHeight", "Width*0.9", 0.9)];

/// The cells of a fill and a line that a draw.io style gives a shape.
const PAINT_CELLS: [&str; 9] =
    ["FillForegnd", "FillForegndTrans", "FillBkgnd", "FillBkgndTrans", "FillPattern", "LineColor", "LineColorTrans", "LinePattern", "LineWeight"];

/// The most cases a class names.
const MOST_CASES: usize = 20;

/// How many connection rows a shape has of its own, as the reader marked it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Points {
    /// The four standard rows.
    Standard,
    /// The rows of a `points` list, or none.
    Listed,
}

/// A shape the reader marked.
struct Mark {
    /// The page's place in the drawing.
    page: usize,
    /// The shape's place in the page's tree: the position of each shape on the way down, from the page's own list.
    path: Vec<u32>,
    id: u32,
    /// The index of the master's id in [`Marks::targets`], and of the key and name in [`Marks::keys`].
    target: usize,
    key: usize,
    points: Points,
    inside: bool,
}

/// Every mark of a drawing, and the texts the marks name once each.
#[derive(Default)]
struct Marks {
    list: Vec<Mark>,
    targets: Vec<String>,
    /// Where each text of `targets` is, since a file may name as many masters as it has shapes.
    target_at: HashMap<String, usize>,
    /// The table key of a shape and its draw.io name, which the counts of the report name them by.
    keys: Vec<(String, String)>,
    /// Where each pair of `keys` is, since a file may say as many names as it has shapes.
    key_at: HashMap<(String, String), usize>,
}

/// A master the drawing holds now, and what an instance of it needs to know of it.
struct Prepared {
    id: u32,
    kind: ShapeType,
    /// The `IX` of the rows of its shape's own `Connection` section.
    rows: Vec<u32>,
    /// The `IX` of its shape's `Geometry` sections, in order.
    geometry: Vec<Option<u32>>,
    /// Whether its shape has members, which an instance lists.
    grouped: bool,
    /// What each of them keeps of its own paint.
    parts: KeptPaint,
    /// For a master whose shape is a line: how thick it draws, in inches.
    line: Option<f64>,
    /// Whether its shape holds a text of its own (a C4 shape shows its data, the Text Annotation "Text"), which an instance with none would show.
    says: bool,
    /// Whether text typed on its shape goes to one of its members (`IsTextEditTarget` 0), as a BPMN master's goes to the member that holds its name.
    types_in_member: bool,
}

/// A row of the shape's own `Connection` section as the reader made it: its key, and its place in the shape's own frame, in inches.
struct Own {
    row: Arc<Row>,
    ix: u32,
    at: (f64, f64),
}

/// What the swap of one shape leaves for the second part of the work: the rows of its own and which of them a connector is glued to.
struct Pending {
    mark: usize,
    own: Vec<Own>,
}

/// For each part of a master that is a group, by the `ID` of its shape in the master: the cells of [`PAINT_CELLS`] it does not take from the file.
type KeptPaint = HashMap<u32, Vec<&'static str>>;

/// What is decided of a pending shape: its mark's place, the rows of its own it keeps, and the glue that moves (old row to new).
type Settled = (usize, Vec<Arc<Row>>, HashMap<u32, u32>);

impl Marks {
    fn intern(&mut self, text: &str) -> usize {
        match self.target_at.entry(text.to_owned()) {
            Entry::Occupied(at) => *at.get(),
            Entry::Vacant(at) => {
                self.targets.push(at.key().clone());
                *at.insert(self.targets.len().saturating_sub(1))
            }
        }
    }

    /// The place of the pair `key` and `name` in `keys`, which it is put in the first time.
    fn key_of(&mut self, key: &str, name: String) -> usize {
        match self.key_at.entry((key.to_owned(), name)) {
            Entry::Occupied(at) => *at.get(),
            Entry::Vacant(at) => {
                let (key, name) = at.key();
                self.keys.push((key.clone(), name.clone()));
                *at.insert(self.keys.len().saturating_sub(1))
            }
        }
    }
}

/// The text of the `User` row `name` of a sheet.
fn user_text(sheet: &Sheet, name: &str) -> Option<String> {
    let section = sheet.sections.iter().find(|s| s.name.as_str() == "User" && s.ix.is_none())?;
    let row = section.rows.iter().find(|r| r.name.as_deref() == Some(name))?;
    row.cells.get("Value").and_then(|cell| cell.value.as_ref()).map(|v| v.text().to_owned())
}

/// How many quarter turns clockwise a shape's `User.drawio_turned` row says the frame the reader made of it is turned by: 1 for `south`, 2 for `west`, 3 for `north`, and 0 for no
/// row and for a row with any other text, which a file can hold.
fn turned_quarters(sheet: &Sheet) -> i32 {
    match user_text(sheet, library::TURNED_ROW).as_deref() {
        Some("south") => 1,
        Some("west") => 2,
        Some("north") => 3,
        _ => 0,
    }
}

/// Gives the instance of a master the text block that keeps its label level in a frame turned by `quarters` quarter turns, where the reader left the block to the master (a label in
/// its box). `TxtAngle` takes the frame's turn back: it is the turn for a shape with no flip or both, and the turn the other way for one, held to above −180 and up to 180 degrees. A
/// quarter turn also swaps the master's two sizes of the block, since the level block is as wide as the shape is high.
fn level_block(sheet: &mut Sheet, quarters: i32) {
    if quarters == 0 || sheet.cell("TxtAngle").is_some() {
        return;
    }
    let held = |sheet: &Sheet, name: &str| sheet.cell(name).and_then(|cell| cell.value.as_ref()).and_then(Value::number);
    let flipped = |sheet: &Sheet, name: &str| held(sheet, name).is_some_and(|v| v != 0.0);
    let one_flip = flipped(sheet, "FlipX") != flipped(sheet, "FlipY");
    let held_quarters = match (if one_flip { -quarters } else { quarters }).rem_euclid(4) {
        3 => -1,
        other => other,
    };
    if held_quarters != 0
        && let Some(turn) = Value::from_number(f64::from(held_quarters) * std::f64::consts::FRAC_PI_2)
    {
        // A sheet that has no room for the cell keeps the master's block.
        sheet.set_cell(&CellAddr::direct("TxtAngle"), Cell::constant(turn).with_unit("DEG")).ok();
    }
    if quarters % 2 != 0 {
        let (width, height) = (held(sheet, "Width").unwrap_or(0.0), held(sheet, "Height").unwrap_or(0.0));
        for (name, formula, share) in TURNED_BLOCK {
            let side = if formula.starts_with("Height") { height } else { width };
            sheet.set_cell(&CellAddr::direct(name), Cell::with_formula(formula, Value::from_number(side * share)).with_unit("IN")).ok();
        }
    }
}

/// The mark a shape carries, if the reader put one.
fn mark_of(shape: &Shape, page: usize, path: &[u32], marks: &mut Marks) -> Option<Mark> {
    let target = user_text(&shape.sheet, MARK_MASTER)?;
    let name = user_text(&shape.sheet, "drawio_shape")?;
    let icon = user_text(&shape.sheet, "drawio_icon");
    // The key as the table has it: a mark the table does not back is no mark (a drawing is never given one by a file, only by the reader).
    let row = library::find(&name, icon.as_deref())?;
    let points = if user_text(&shape.sheet, MARK_POINTS).as_deref() == Some(MARK_STANDARD_POINTS) { Points::Standard } else { Points::Listed };
    let inside = user_text(&shape.sheet, MARK_TEXT).as_deref() == Some(MARK_TEXT_INSIDE);
    let target = marks.intern(&target);
    let key = marks.key_of(row.key, name);
    Some(Mark { page, path: path.to_vec(), id: shape.id, target, key, points, inside })
}

fn collect(doc: &Document) -> Marks {
    fn walk(list: &ShapeList, page: usize, path: &mut Vec<u32>, marks: &mut Marks) {
        if path.len() >= MAX_SHAPE_DEPTH {
            return;
        }
        for (at, shape) in list.iter().enumerate() {
            let Ok(at) = u32::try_from(at) else { break };
            if shape.del {
                continue;
            }
            path.push(at);
            match mark_of(shape, page, path, marks) {
                Some(mark) => marks.list.push(mark),
                None => walk(&shape.children, page, path, marks),
            }
            path.pop();
        }
    }
    let mut marks = Marks::default();
    for (page, part) in doc.pages.iter().enumerate() {
        walk(&part.shapes, page, &mut Vec::new(), &mut marks);
    }
    marks
}

/// **The stencils whose files the swap of `doc`'s marks needs and that have not come yet** (the browser): each is asked for now, so that the window fetches it, waits and opens the
/// file again. Empty with a provider that reads its files itself (the desktop, the command line, MCP), once every file is here, and for a stencil that failed: its shapes stay stand-ins.
pub(crate) fn stencils_not_loaded(doc: &Document) -> Vec<&'static str> {
    if !stencil::store::waits_for_files() {
        return Vec::new();
    }
    let mut found: Vec<&'static str> = Vec::new();
    for target in collect(doc).targets {
        for id in stencil::store::files_of_master(&target) {
            match stencil::store::load_state(id) {
                stencil::store::LoadState::Idle => stencil::store::request(id),
                stencil::store::LoadState::Loading => {}
                stencil::store::LoadState::Ready | stencil::store::LoadState::Failed(_) => continue,
            }
            if !found.contains(&id) {
                found.push(id);
            }
        }
    }
    found
}

/// Notes for every shape below `shape` the paint cells it keeps: those it sets itself, and every fill cell when it is filled with a line colour.
fn kept_paint(shape: &Shape, depth: usize, out: &mut KeptPaint) {
    if depth >= MAX_SHAPE_DEPTH {
        return;
    }
    for part in shape.children.iter().filter(|c| !c.del) {
        let fill = part.sheet.cell("FillForegnd").and_then(|cell| cell.formula.text());
        let follows_line = fill.and_then(|formula| formula.rsplit('!').next()).is_some_and(|last| last.eq_ignore_ascii_case("LineColor"));
        let kept = PAINT_CELLS.into_iter().filter(|name| part.sheet.cell(name).is_some() || follows_line && name.starts_with("Fill")).collect();
        out.insert(part.id, kept);
        kept_paint(part, depth.saturating_add(1), out);
    }
}

/// The master `target` in `doc`, brought in once and taken from the `room` the open has with what its instances `on` each page add, or `None` when it is no master of one shape, does not
/// resolve or does not fit. It is made in a drawing of its own first, to know what it costs and whether it is a master this step can make instances of.
fn prepare(doc: &mut Document, target: &str, on: &BTreeMap<usize, u64>, units: Units, room: &mut Allowance) -> Option<Prepared> {
    // A stencil whose file the browser could not get is not asked for again by the open: its shapes stay stand-ins.
    if stencil::store::failure_of_master(target).is_some() {
        return None;
    }
    let spec = stencil::find_any(target)?;
    let mut trial = Document::new_blank();
    let base = held_bytes_of([&trial], u64::MAX);
    let trial_id = stencil::ensure_master_in(&mut trial, spec, units).ok()?;
    let cost = held_bytes_of([&trial], u64::MAX).saturating_sub(base);
    let master = trial.master(trial_id)?;
    let mut live = master.shapes.iter().enumerate().filter(|(_, s)| !s.del);
    let (place, shape) = live.next()?;
    // A master of several shapes is dropped as a group of them, which an instance of one shape is not (S-R50).
    if live.next().is_some() {
        return None;
    }
    let rows = shape
        .sheet
        .section(&SectionKey::new("Connection", None))
        .map(|section| section.rows.iter().filter(|r| !r.del).filter_map(|r| r.ix).collect())
        .unwrap_or_default();
    let geometry = shape.sheet.sections.iter().filter(|s| s.name.as_str() == "Geometry").map(|s| s.ix).collect();
    let (kind, grouped) = (shape.kind.clone(), shape.children.iter().any(|c| !c.del));
    let says = shape.text.is_some();
    let typing = shape.sheet.cell("IsTextEditTarget").and_then(|cell| cell.value.as_ref()).and_then(Value::number);
    let types_in_member = grouped && typing == Some(0.0);
    let mut parts = KeptPaint::new();
    kept_paint(shape, 0, &mut parts);
    let line = match shape.sheet.cell("BeginX") {
        Some(_) => {
            let sheet = SheetRef::Shape(ShapeRef::top(Owner::Master(trial_id), u32::try_from(place).ok()?));
            Some(line_thickness(&Reader::new(&trial), &sheet)?)
        }
        None => None,
    };
    let each = if grouped { Some(allowance::measure(&mut trial, trial_id, &kind, &parts)?) } else { None };
    if !room.take(cost, each.as_ref(), on) {
        return None;
    }
    let id = stencil::ensure_master_in(doc, spec, units).ok()?;
    Some(Prepared { id, kind, rows, geometry, grouped, parts, line, says, types_in_member })
}

/// The shape at `path` in `list`, to change: every `Arc` on the way is made unique first.
fn navigate<'a>(list: &'a mut ShapeList, path: &[u32]) -> Option<&'a mut Arc<Shape>> {
    let (first, rest) = path.split_first()?;
    let shape = list.get_mut(usize::try_from(*first).ok()?)?;
    if rest.is_empty() { Some(shape) } else { navigate(&mut Arc::make_mut(shape).children, rest) }
}

/// The page `at` of the drawing, to change.
fn page_mut(doc: &mut Document, at: usize) -> Option<&mut Page> {
    doc.pages.get_mut(at).map(Arc::make_mut)
}

/// Gives the parts of the instance at `mark` the fill and the line the file gave the instance. Without this a half circle, which one part draws, shows in white with a black line.
fn paint_parts(doc: &mut Document, mark: &Mark, master: &Prepared) {
    let Some(page) = page_mut(doc, mark.page) else { return };
    let Some(slot) = navigate(&mut page.shapes, &mark.path) else { return };
    let shape = Arc::make_mut(slot);
    let given: Vec<(&'static str, Cell)> = PAINT_CELLS.into_iter().filter_map(|name| Some((name, shape.sheet.cell(name)?.clone()))).collect();
    paint_below(&mut shape.children, &given, &master.parts, 0);
}

/// Gives the members of the instance at `mark` the sections that the members of instances before it hold the same ([`Alike`]).
fn share_alike(doc: &mut Document, mark: &Mark, master: u32, alike: &mut Alike) {
    let Some(page) = page_mut(doc, mark.page) else { return };
    let Some(slot) = navigate(&mut page.shapes, &mark.path) else { return };
    alike.share(&mut Arc::make_mut(slot).children, master);
}

/// [`paint_parts`] of the shapes of `list` and of those below them.
fn paint_below(list: &mut ShapeList, given: &[(&'static str, Cell)], parts: &KeptPaint, depth: usize) {
    if depth >= MAX_SHAPE_DEPTH {
        return;
    }
    for at in 0..list.len() {
        let Some(slot) = list.get_mut(at) else { break };
        let shape = Arc::make_mut(slot);
        let Some(kept) = shape.master_shape.and_then(|id| parts.get(&id)) else { continue };
        let sheet = Arc::make_mut(&mut shape.sheet);
        for (name, cell) in given.iter().filter(|(name, _)| !kept.contains(name)) {
            // A cell the sheet has no room for leaves the part as its master draws it.
            sheet.set_cell(&CellAddr::direct(name), cell.clone()).ok();
        }
        paint_below(&mut shape.children, given, parts, depth.saturating_add(1));
    }
}

/// Takes the marks off a sheet.
fn strip_marks(sheet: &mut Sheet) {
    for section in sheet.sections.iter_mut().filter(|s| s.name.as_str() == "User" && s.ix.is_none()) {
        Arc::make_mut(section).retain_rows(|row| !matches!(row.name.as_deref(), Some(MARK_MASTER | MARK_POINTS | MARK_TEXT)));
    }
}

fn own_rows(sheet: &Sheet) -> Vec<Own> {
    let Some(section) = sheet.section(&SectionKey::new("Connection", None)) else { return Vec::new() };
    section
        .rows
        .iter()
        .filter_map(|row| {
            let number = |name: &str| row.cells.get(name).and_then(|c| c.value.as_ref()).and_then(|v| v.number());
            Some(Own { ix: row.ix?, at: (number("X")?, number("Y")?), row: Arc::clone(row) })
        })
        .collect()
}

/// The `IX` of the rows of each marked shape that a connector of the page is glued to, by the shape's id.
fn glued_rows(part: &Page, ids: &HashSet<u32>) -> HashMap<u32, HashSet<u32>> {
    let mut out: HashMap<u32, HashSet<u32>> = HashMap::new();
    for connect in part.connects.iter().filter(|c| ids.contains(&c.to_sheet)) {
        if let Some(ix) = connect.to_part.and_then(|part| part.checked_sub(TO_PART_BASE)) {
            out.entry(connect.to_sheet).or_default().insert(ix);
        }
    }
    out
}

/// The `Connect` rows of a page with the rows of `moves` (shape id, and old row to new row) renumbered, and the connectors' own cells with them.
fn reglue(part: &mut Page, moves: &HashMap<u32, HashMap<u32, u32>>) {
    let mut renumbered: HashMap<u32, Vec<(u32, u32, u32)>> = HashMap::new();
    let connects: Vec<Connect> = part
        .connects
        .iter()
        .map(|c| {
            let mut c = c.clone();
            let old = c.to_part.and_then(|p| p.checked_sub(TO_PART_BASE));
            if let (Some(old), Some(new)) = (old, moves.get(&c.to_sheet).and_then(|m| old.and_then(|o| m.get(&o)))) {
                c.to_cell = Some(Arc::from(format!("Connections.X{}", u64::from(*new) + 1)));
                c.to_part = Some(TO_PART_BASE.saturating_add(*new));
                renumbered.entry(c.from_sheet).or_default().push((c.to_sheet, old, *new));
            }
            c
        })
        .collect();
    part.connects = Connects::from_vec(connects);
    if renumbered.is_empty() {
        return;
    }
    rewrite_connectors(&mut part.shapes, &renumbered, 0);
}

/// Rewrites the glue formulas of the connectors listed in `renumbered` (connector id to its (shape, old row, new row) entries), through the whole tree of `list`.
fn rewrite_connectors(list: &mut ShapeList, renumbered: &HashMap<u32, Vec<(u32, u32, u32)>>, depth: usize) {
    if depth >= MAX_SHAPE_DEPTH {
        return;
    }
    for at in 0..list.len() {
        let Some(slot) = list.get(at) else { break };
        let wants = renumbered.get(&slot.id);
        if wants.is_none() && slot.children.is_empty() {
            continue;
        }
        let Some(slot) = list.get_mut(at) else { break };
        let shape = Arc::make_mut(slot);
        if let Some(wants) = wants {
            let sheet = Arc::make_mut(&mut shape.sheet);
            for name in ["BeginX", "BeginY", "EndX", "EndY"] {
                let Some(cell) = sheet.cells.get(name) else { continue };
                let FormulaSlot::Local(formula) = &cell.formula else { continue };
                // The move that names the row the cell holds, once: a move to a row another move starts from is not moved again.
                let moved = wants.iter().find(|(id, old, _)| &*formula.source == diacraft_mxfile::glue_formula(*id, *old).as_str());
                if let Some((id, _, new)) = moved {
                    let mut changed: Cell = Cell::with_formula(&diacraft_mxfile::glue_formula(*id, *new), cell.value.clone());
                    changed.unit = cell.unit.clone();
                    // A cell the sheet cannot take (past a limit of the model) keeps the old glue, whose row the swap left where it was.
                    sheet.set_cell(&CellAddr::direct(name), changed).ok();
                }
            }
        }
        rewrite_connectors(&mut shape.children, renumbered, depth + 1);
    }
}

/// Turns the box of the stand-in `sheet` into the frame of a line that is `thick` high. The line runs from the middle of the side the arrow's tail is on to the middle of the side its
/// tip is on, and keeps a box: as long as the file's and as high as the master draws it. A box flipped across (`FlipX`, the file's `flipH`) is a line that runs the other way with
/// `FlipY` turned about, which puts every point of the frame where the box had it. The file's flip does not turn the label, but a line that runs the other way does, so the label's own
/// turn (`TxtAngle`) takes that back; a save reads the flip from it. → what a height in the frame is now of what it was, or `None` for a sheet that holds no box, whose shape stays the
/// stand-in.
fn lay_as_line(sheet: &mut Sheet, thick: f64) -> Option<f64> {
    let held = |name: &str| sheet.cell(name).and_then(|cell| cell.value.as_ref()).and_then(Value::number);
    let (x, y) = (held("PinX")?, held("PinY")?);
    let (width, height) = (held("Width")?, held("Height")?);
    let turn = held("Angle").unwrap_or(0.0);
    let (flip_x, flip_y) = (held("FlipX").is_some_and(|v| v != 0.0), held("FlipY").is_some_and(|v| v != 0.0));
    let along = if flip_x { -width / 2.0 } else { width / 2.0 };
    let (dx, dy) = (along * turn.cos(), along * turn.sin());
    let (begin, end) = ((x - dx, y - dy), (x + dx, y + dy));
    let length = |v: f64| Value::from_number(v).map(|v| Cell::constant(v).with_unit("IN"));
    let middle = Cell::with_formula("Height*0.5", Value::from_number(thick / 2.0)).with_unit("IN");
    let mut laid = vec![("BeginX", length(begin.0)?), ("BeginY", length(begin.1)?), ("EndX", length(end.0)?), ("EndY", length(end.1)?)];
    laid.extend(line_frame_cells(begin, end).into_iter().filter(|(name, _)| !matches!(*name, "Height" | "LocPinY")));
    laid.extend([("Height", length(thick)?), ("LocPinY", middle)]);
    if flip_x != flip_y {
        laid.push(("FlipY", Cell::constant(Value::from_number(1.0)?)));
    }
    // The label reads as it did in the box, which no flip turns: the box's `TxtAngle` already has the sign of the box's flips, and the line that runs the other way, with its one flip
    // put in the other cell, has the same label on the page when its turn is the box's plus the half turn of the way it runs.
    let was = held("TxtAngle").unwrap_or(0.0);
    let label = (was + if flip_x { std::f64::consts::PI } else { 0.0 }).rem_euclid(std::f64::consts::TAU);
    if (label - was).abs() > 1e-9 {
        laid.push(("TxtAngle", Cell::constant(Value::from_number(label)?).with_unit("DEG")));
    }
    sheet.remove_cell(&CellAddr::direct("FlipX"));
    sheet.remove_cell(&CellAddr::direct("FlipY"));
    for (name, cell) in laid {
        sheet.set_cell(&CellAddr::direct(name), cell).ok()?;
    }
    Some(if height > 0.0 { thick / height } else { 1.0 })
}

/// Makes the instance of the master of `master` from the stand-in `old`: all but its connection rows (those are [`connection`]'s). Beside it, the rows of the stand-in's own with their
/// places in the instance's frame. `None` for a master that is a line and a stand-in with no box to lay it in.
fn instance(old: &Shape, mark: &Mark, master: &Prepared) -> Option<(Shape, Vec<Own>)> {
    let mut shape = old.clone();
    shape.master = Some(master.id);
    shape.master_shape = None;
    shape.kind = master.kind.clone();
    // The shape's text is the cell's label, empty when the file's is: an empty text of its own, so that the master's does not show.
    if master.says && shape.text.is_none() {
        shape.text = Some(Arc::new(Text::default()));
    }
    let sheet = Arc::make_mut(&mut shape.sheet);
    // The master's outline shows, and a stand-in that was hidden stays hidden on it.
    let hidden = {
        let mut sections = sheet.sections.iter().filter(|s| s.name.as_str() == "Geometry");
        let first = sections.next();
        first.is_some()
            && first
                .into_iter()
                .chain(sections)
                .all(|s| s.cells.get("NoShow").and_then(|cell| cell.value.as_ref()).and_then(Value::number) == Some(1.0))
    };
    sheet.remove_sections(|s| s.name.as_str() == "Geometry");
    if hidden && let Some(one) = Value::from_number(1.0) {
        for ix in &master.geometry {
            // A sheet that has no room for the cell keeps the master's outline shown.
            sheet.set_cell(&CellAddr::in_section("Geometry", *ix, "NoShow"), Cell::constant(one.clone())).ok();
        }
    }
    strip_marks(sheet);
    // The label is the shape's own, so typing on the shape writes it there and not into a member, where a save would no longer write the library shape.
    if master.types_in_member
        && let Some(on) = Value::from_number(1.0)
    {
        // A sheet that has no room for the cell sends typing to the member, as the master does.
        sheet.set_cell(&CellAddr::direct("IsTextEditTarget"), Cell::constant(on)).ok();
    }
    // A label in its box is where the master's text block puts it.
    if mark.inside {
        for name in TEXT_PLACE_CELLS {
            sheet.remove_cell(&CellAddr::direct(name));
        }
    }
    // A frame turned by `direction` has the block that keeps the label level in it.
    level_block(sheet, turned_quarters(&old.sheet));
    let mut own = own_rows(&old.sheet);
    if let Some(thick) = master.line {
        let higher = lay_as_line(sheet, thick)?;
        own.iter_mut().for_each(|point| point.at.1 *= higher);
    }
    Some((shape, own))
}

/// What a shape's `Connection` section is after the swap, as far as it can be said without the places of the master's rows. A shape with `points` keeps its rows and deletes the master's others; a shape with
/// the standard four and a master that has no rows keeps those rows a connector is glued to, and those the reader added; a shape with the standard four and a master that has rows is left with none
/// here, and [`Pending`] says what is left to do. → whether it is pending.
fn connection(sheet: &mut Sheet, mark: &Mark, master: &Prepared, glued: &HashSet<u32>) -> bool {
    let own = own_rows(sheet);
    match mark.points {
        Points::Listed => {
            // The rows are the shape's own, in place of the master's: the master's others are deleted here.
            let have: HashSet<u32> = own.iter().map(|o| o.ix).collect();
            let gone: Vec<u32> = master.rows.iter().copied().filter(|ix| !have.contains(ix)).collect();
            if gone.is_empty() {
                return false;
            }
            let gone: Vec<Arc<Row>> = gone.into_iter().map(|ix| Arc::new(Row { ix: Some(ix), del: true, ..Row::default() })).collect();
            put_rows_in(sheet, gone);
            false
        }
        Points::Standard => {
            let wanted = |ix: u32| ix >= STANDARD_ROWS || glued.contains(&ix);
            let Some(at) = sheet.sections.iter().position(|s| is_connection(s)) else { return false };
            if master.rows.is_empty() {
                // No row of the master's is near any: those a connector is glued to, and those the reader added, stay as the shape's own.
                if let Some(section) = sheet.sections.get_mut(at) {
                    Arc::make_mut(section).retain_rows(|row| row.ix.is_some_and(wanted));
                }
                if sheet.sections.get(at).is_some_and(|s| s.rows.is_empty()) {
                    sheet.remove_sections(is_connection);
                }
                false
            } else {
                // The master's rows show; what is kept of the shape's own is for the second part, which knows where they are.
                let keeps = own.iter().any(|o| wanted(o.ix));
                if let Some(section) = sheet.sections.get_mut(at) {
                    Arc::make_mut(section).retain_rows(|_| false);
                }
                if !keeps {
                    sheet.remove_sections(is_connection);
                }
                keeps
            }
        }
    }
}

/// The rows of a pending shape that are kept as its own and the glue that moves: for each row of the shape's own that a connector is glued to or that the reader added, the master's row within 0.5 px of
/// it (the glue goes there), else a row of the shape's own with an `IX` the master's rows leave free.
fn settle(own: &[Own], glued: &HashSet<u32>, master: &[(u32, (f64, f64))], places: &[(f64, f64)], free: u32) -> (Vec<Arc<Row>>, HashMap<u32, u32>) {
    let mut rows = Vec::new();
    let mut moves = HashMap::new();
    let mut next = free;
    for (own, place) in own.iter().zip(places) {
        if own.ix < STANDARD_ROWS && !glued.contains(&own.ix) {
            continue;
        }
        let near = master.iter().find(|(_, at)| (at.0 - place.0).hypot(at.1 - place.1) <= WITHIN);
        match near {
            Some((index, _)) => {
                moves.insert(own.ix, *index);
            }
            None => {
                let mut row = Arc::clone(&own.row);
                Arc::make_mut(&mut row).ix = Some(next);
                moves.insert(own.ix, next);
                next = next.saturating_add(1);
                rows.push(row);
            }
        }
    }
    (rows, moves)
}

/// The drawing's `Connection` section of the shape at `path` of `page`, with `rows` put in it, and the section taken away when it has none.
fn put_rows(doc: &mut Document, page: usize, path: &[u32], rows: Vec<Arc<Row>>) {
    let Some(part) = page_mut(doc, page) else { return };
    let Some(slot) = navigate(&mut part.shapes, path) else { return };
    let sheet = Arc::make_mut(&mut Arc::make_mut(slot).sheet);
    if rows.is_empty() {
        if sheet.sections.iter().any(|s| is_connection(s) && s.rows.is_empty()) {
            sheet.remove_sections(is_connection);
        }
        return;
    }
    put_rows_in(sheet, rows);
}

/// Whether a section is a sheet's `Connection` section.
fn is_connection(section: &Section) -> bool {
    section.name.as_str() == "Connection" && section.ix.is_none()
}

/// `rows` put after the others of the sheet's `Connection` section, which the sheet gets when it has none, by the writers that keep the places of what the section holds.
fn put_rows_in(sheet: &mut Sheet, rows: Vec<Arc<Row>>) {
    if !sheet.sections.iter().any(|s| is_connection(s)) {
        sheet.push_section(Arc::new(Section::new("Connection", None)));
    }
    if let Some(section) = sheet.sections.iter_mut().find(|s| is_connection(s)) {
        let section = Arc::make_mut(section);
        for row in rows {
            section.append_row(row);
        }
    }
}

/// Counts `n` shapes of `key` (the table's key) and `name` (the shape's draw.io name) as the stand-ins they are, and no longer as drawn: the counts and the cases of the two classes, and the
/// libraries of the stand-ins.
fn back_to_stand_ins(report: &mut Report, key: &str, name: &str, n: u64) {
    if n == 0 {
        return;
    }
    let drawn = report.warnings.get_mut(warn::LIBRARY_SHAPE_DRAWN).map(|noted| {
        noted.count = noted.count.saturating_sub(n);
        let label = shown(key, NAME_CHARS);
        take_case(&mut noted.cases, &label, n);
        noted.count
    });
    if drawn == Some(0) {
        report.warnings.remove(warn::LIBRARY_SHAPE_DRAWN);
    }
    let noted = report.warnings.entry(warn::SHAPE_APPROXIMATED).or_default();
    noted.count = noted.count.saturating_add(n);
    let label = shown(name, NAME_CHARS);
    add_case(&mut noted.cases, &label, n);
    if let Some(library) = library::library_of(name) {
        let library = shown(library, NAME_CHARS);
        match noted.parts.iter_mut().find(|(l, _)| *l == library) {
            Some((_, count)) => *count = count.saturating_add(n),
            None => noted.parts.push((library, n)),
        }
        noted.parts.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
        noted.parts.truncate(3);
    }
}

/// Takes `n` off the case `label count` of a class, and the case when none is left.
fn take_case(cases: &mut Vec<String>, label: &str, n: u64) {
    let Some(at) = cases.iter().position(|c| c.rsplit_once(' ').is_some_and(|(name, _)| name == label)) else { return };
    let left = cases.get(at).and_then(|c| c.rsplit_once(' ')).and_then(|(_, count)| count.parse::<u64>().ok()).unwrap_or(0).saturating_sub(n);
    if left == 0 {
        cases.remove(at);
    } else if let Some(case) = cases.get_mut(at) {
        *case = format!("{label} {left}");
    }
}

/// Adds `n` to the case `label count` of a class, or makes the case when the class has room for it (20 cases, the most the reader names).
fn add_case(cases: &mut Vec<String>, label: &str, n: u64) {
    match cases.iter().position(|c| c.rsplit_once(' ').is_some_and(|(name, _)| name == label)) {
        Some(at) => {
            let was = cases.get(at).and_then(|c| c.rsplit_once(' ')).and_then(|(_, count)| count.parse::<u64>().ok()).unwrap_or(0);
            if let Some(case) = cases.get_mut(at) {
                *case = format!("{label} {}", was.saturating_add(n));
            }
        }
        None if cases.len() < MOST_CASES => cases.push(format!("{label} {n}")),
        None => {}
    }
}

/// A point on the top or the bottom of a box that became a line moved in with it, as thin as the master draws the arrow, and the reader wrote the path of a connector fixed there in
/// numbers. The finish is told to follow each connector on such a line from where it was to the ends it has now, as it follows a connector on a connector. One the finish routes
/// anyway needs nothing.
fn follow_the_lines(doc: &Document, report: &mut Report, marks: &[Mark], masters: &[Option<Prepared>]) {
    let is_line = |mark: &&Mark| masters.get(mark.target).and_then(Option::as_ref).is_some_and(|master| master.line.is_some());
    let lines: HashSet<(usize, u32)> = marks.iter().filter(is_line).map(|mark| (mark.page, mark.id)).collect();
    if lines.is_empty() {
        return;
    }
    let routed = report.to_route.iter().map(|next| (next.page, next.id));
    let known: HashSet<(u32, u32)> = routed.chain(report.on_connectors.iter().map(|on| (on.page, on.id))).collect();
    let mut found: BTreeMap<(u32, u32), [Option<u32>; 2]> = BTreeMap::new();
    for (page, part) in doc.pages.iter().enumerate() {
        let Ok(position) = u32::try_from(page) else { continue };
        for connect in part.connects.iter().filter(|c| lines.contains(&(page, c.to_sheet)) && !known.contains(&(position, c.from_sheet))) {
            let [begin, end] = found.entry((position, connect.from_sheet)).or_default();
            let at_end = connect.from_cell.as_deref().is_some_and(|cell| cell.starts_with("End"));
            *(if at_end { end } else { begin }) = Some(connect.to_sheet);
        }
    }
    // Before the connectors that may be on these.
    let mut first: Vec<OnConnector> = found.into_iter().map(|((page, id), targets)| OnConnector { page, id, targets }).collect();
    first.append(&mut report.on_connectors);
    report.on_connectors = first;
}

/// Makes each shape the reader marked an instance of its master (see the module documentation), within `room` bytes for the masters it brings in.
/// Nothing for a file with no mark. The counts of `report` follow what was made: a shape that stays a stand-in is counted as one. It costs one pass
/// over the pages' shapes to find the marks, one trial of each distinct master in a drawing of its own, and for each mark a walk down its path; the
/// members of the instances are listed with one index of the pages' shapes, and the places of a master's rows are worked out only for the shapes
/// whose standard rows a connector is glued to, in one reader of the drawing for all of them.
pub fn swap_library_shapes(doc: &mut Document, report: &mut Report, room: u64) {
    if report.warnings.get(warn::LIBRARY_SHAPE_DRAWN).is_none_or(|noted| noted.count == 0) {
        return;
    }
    let marks = collect(doc);
    if marks.list.is_empty() {
        return;
    }
    let units = Units::of_drawing(Some(doc));
    let mut room = Allowance::new(doc, room.saturating_sub(report.model_bytes));
    let uses = swap::uses_by_target(&marks);
    // The masters, each brought in once.
    let masters: Vec<Option<Prepared>> = marks.targets.iter().zip(uses).map(|(target, on)| prepare(doc, target, &on, units, &mut room)).collect();
    let glued = swap::glued_rows_by_page(doc, &marks.list);
    let (failed, pending) = swap::swap_each(doc, &marks, &masters, &glued);
    let mut moves = HashMap::new();
    swap::settle_pending(doc, &marks, &masters, &glued, &pending, &mut moves);
    swap::reglue_pages(doc, moves);
    follow_the_lines(doc, report, &marks.list, &masters);
    swap::recount_stand_ins(report, &marks, failed);
    swap::attach_members(doc, &marks, &masters);
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/io/formats/drawiofile/library/tests.rs"]
mod tests;
