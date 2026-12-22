//! Layers: a page's table of layers, the layers a shape is on, and the edits that add, change, assign and remove them.
//! A page's layers are the rows of the `Layer` section of its own sheet, keyed by `IX` from 0, and a shape's layers the `IX`
//! values joined by semicolons in its own `LayerMember` cell. A row read from a file with `Status` 1 or 2 and no
//! name is the place a removed layer left: it is no layer here, and keeps its number.
//!
//! The rules of the commands are in `docs/commands/page.md`, "Layers": names, a locked layer that is active, the
//! layers a new shape joins, assignments, a group with a member on a locked layer (
//! [`locked_member`]), removal and what a table makes of a shape ([`Standing`]); a replace passes over the shapes
//! on locked layers ([`Locks`]). A page holds at most [`MAX_LAYERS`] layers, every walk of its shapes is `scan`'s, and every
//! list is cut at [`MAX_MEMBERS`] numbers.

mod delete;
mod rows;
mod settings;
mod standing;

pub use settings::Settings;
pub use standing::Standing;

use std::collections::{BTreeSet, HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::{
    Cell, CellAddr, CellEdit, CellName, Document, FormulaSlot, MAX_SHAPE_DEPTH, MAX_SHAPES_PER_PAGE, Owner, Resolver, RowKey, SectionKey, Shape,
    ShapeList, ShapeRef, SheetRef, Value,
};

use self::rows::row_ix;
use crate::draw::protect::Passed;
use crate::draw::worked::{Answer, RowView, Worked};
use crate::draw::{Problem, delete_shapes, require_page, write_cells};
use crate::formatting::Rgb;

/// The most layers a page holds, and the most a call reads: past it the page is refused in words.
pub const MAX_LAYERS: usize = 4_096;

/// The longest a layer's name is, in characters.
pub const MAX_NAME_CHARS: usize = 255;

/// The most numbers one list is read for.
pub const MAX_MEMBERS: usize = 1_024;

/// The five layer names the OpenDocument format reserves, which an `.odg` reads as no layer.
const RESERVED_NAMES: [&str; 5] = ["layout", "background", "backgroundobjects", "controls", "measurelines"];

/// The longest `LayerMember` text that is read, in bytes, checked **before any of it is copied or parsed**: a shape on more layers than this holds has a list a drawing does not make (a
/// thousand layers is about 5 KB), and it is read as on no layer and counted (`overlong`). A list that sits on a master is no instance's, so no instance's reading ever looks at it.
pub const MAX_MEMBER_BYTES: usize = 16 * 1024;

/// The most bytes of `LayerMember` text that one walk of a page reads over all its shapes: past it the call is refused in words, so that a page of shapes on very many layers costs what
/// is read of them and no more than this in all.
pub const MAX_PAGE_MEMBER_BYTES: usize = 8 * 1024 * 1024;

/// The most entries of paths a walk that keeps them holds (a path is a step for each level a shape is down): a page of a million shapes each in a chain of groups is no walk to keep.
const MAX_PATH_STEPS: usize = 16 * 1024 * 1024;

// ---------- a built-in master's layers ----------

/// The most layer names one [`join_named`] call reads: a master names two at most, and a list past this is cut.
const MAX_JOINED_NAMES: usize = 16;

/// One layer of a page, as `layer.list` gives it.
#[derive(Clone, Debug, PartialEq)]
pub struct Layer {
    /// The row's `IX`: the number a shape's list holds.
    pub ix: u32,
    pub name: String,
    pub name_univ: String,
    pub visible: bool,
    pub print: bool,
    pub active: bool,
    pub lock: bool,
    pub snap: bool,
    pub glue: bool,
    /// The colour laid over the shapes on this one layer; `None` for 255, none.
    pub colour: Option<(u8, u8, u8)>,
    /// `ColorTrans`: 0 opaque, 1 fully clear.
    pub transparency: f64,
    /// How many shapes are on it, the members of groups counted: [`page_layers`] counts them, [`read_layers`] leaves 0.
    pub shapes: usize,
}

/// What reading the lists of a walk has cost so far: the one budget every reader of a `LayerMember` text charges, whatever asks (the layers' commands, the window's pointer, a
/// selection by layer).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MemberBudget {
    /// Bytes of `LayerMember` text parsed, charged against [`MAX_PAGE_MEMBER_BYTES`].
    pub read: usize,
    /// Lists longer than [`MAX_MEMBER_BYTES`], each read as empty.
    pub overlong: usize,
    /// Pieces of text parsed (every piece counted, a number or not), at most [`MAX_MEMBERS`] of each list.
    pub pieces: u64,
    /// Probes of the set a list is made a set by: one for each number a piece gave.
    pub probes: u64,
}

/// What one walk of a page found: the shapes that hold a `LayerMember` cell, with their lists, in document order, and what reading the lists cost.
struct Walk {
    /// `(path, id, list)` of each shape with a `LayerMember` cell; the path is empty unless the walk was asked to keep it.
    listed: Vec<(Vec<u32>, u32, Vec<u32>)>,
    cost: MemberBudget,
}

/// **For a walk**: the locked layers of each page a walk meets, read once for the page, and the shapes it meets judged each by its **own**
/// `LayerMember`, every list read on one [`MemberBudget`] for the walk ([`MAX_PAGE_MEMBER_BYTES`], refused in words when spent). A page none of whose layers is
/// locked, and a table of more than [`MAX_LAYERS`] rows (read as having no standing, as [`has_locked_layer`] reads it), cost the read of the table and no list. A list that is a
/// formula and no saved value is what the formula works out to ([`shape_layers_worked`]), by the one reader of the cells the walk gives each call.
#[derive(Debug, Default)]
pub struct Locks {
    /// The locked layers of each page met, by their `IX`.
    pages: HashMap<u32, HashMap<u32, Layer>>,
    budget: MemberBudget,
}

/// A layer asked for by its number or its name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Which {
    Ix(u32),
    Name(String),
}

/// What [`set_layer`] changed besides what it was asked.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SetOutcome {
    /// The layer was locked while active, so it was made inactive.
    pub deactivated: bool,
}

// ---------- assigning ----------

/// How an assignment treats the list a shape has.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    /// The list becomes these layers (the Layer dialog's ticks).
    Replace,
    /// These layers are added to the list.
    Add,
    /// These layers are taken from the list.
    Remove,
}

/// What [`assign_layers`] did.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Assigned {
    /// How many shapes were named (a group's members that were changed with it are not counted).
    pub shapes: usize,
    /// How many `LayerMember` cells were written.
    pub written: usize,
}

// ---------- removing ----------

/// What [`delete_layers`] did.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Deleted {
    /// The numbers the removed layers had.
    pub removed: Vec<u32>,
    /// The shapes deleted with them.
    pub shapes_deleted: usize,
    /// The shapes the locks passed over when `delete_shapes_too` was asked.
    pub passed: Vec<Passed>,
    /// The shapes whose list was written again.
    pub lists_written: usize,
    /// What reading the lists of the page cost (one walk), and **how many lookups the removal made**: one probe of a set for each number of each list, and one search of the sorted
    /// removed numbers for each number that stays. Never a scan of the table for a number.
    pub cost: MemberBudget,
    pub lookups: u64,
}

impl Locks {
    /// The first locked layer that `shape`, a shape of page `page`, names in its own list; `None` when it names none. `worked` is the walk's reader of the document (one for
    /// the walk, so that an evaluator is made once and not for each shape) and `sheet` the shape's address, made only for a list that is a formula and no saved value.
    pub fn of(&mut self, worked: &Worked<'_>, page: u32, shape: &Shape, sheet: impl FnOnce() -> SheetRef) -> Result<Option<Layer>, Problem> {
        let doc = worked.document();
        let locked = self.pages.entry(page).or_insert_with(|| {
            read_layers(doc, page).map(|layers| layers.into_iter().filter(|l| l.lock).map(|l| (l.ix, l)).collect()).unwrap_or_default()
        });
        if locked.is_empty() || shape.sheet.cell("LayerMember").is_none() {
            return Ok(None);
        }
        Ok(shape_layers_worked(worked, sheet, shape, &mut self.budget)?.iter().find_map(|ix| locked.get(ix)).cloned())
    }

    /// What reading the lists has cost so far.
    pub fn cost(&self) -> MemberBudget {
        self.budget
    }
}

fn key() -> SectionKey {
    SectionKey::new("Layer", None)
}

fn too_many(n: usize) -> Problem {
    Problem::failed(format!("the page has {n} layers, and at most {MAX_LAYERS} are read or made"))
}

/// A flag: a cell that holds a number is set when it is not 0, and a missing cell reads `default`. A cell that holds a formula and no saved value is what the
/// formula works out to: a layer whose `Visible` is the formula `0` is hidden, as the picture has it, and not as a cell that holds nothing (shown).
fn flag(row: &RowView<'_, '_>, name: &str, default: bool) -> bool {
    row.number(name).filter(|n| n.is_finite()).map_or(default, |n| n != 0.0)
}

/// The colour a `Color` cell gives: `#RRGGBB`, or an index of the document's colour table, and none for 255 (the form is tested first, since `#0000ff` is 255 as a value). A
/// cell that holds a formula and no saved value is what the formula works out to: `RGB(255,0,0)` is that colour, and a number is an index.
#[expect(clippy::cast_possible_truncation, reason = "the number is checked from 0 to 1e9 before rounding")]
fn colour_of(doc: &Document, sheet: &SheetRef, worked: &Worked<'_>, row: &RowView<'_, '_>) -> Option<(u8, u8, u8)> {
    let found = row.found("Color")?;
    if found.holds_unsaved_formula() {
        let addr = CellAddr { section: Some(key()), row: Some(row.key().clone()), cell: CellName::new("Color") };
        match worked.answer(sheet, &addr) {
            Some(Answer::Colour(r, g, b)) => return Some((r, g, b)),
            Some(Answer::Empty) => return None,
            _ => {}
        }
    }
    let text = row.text("Color")?;
    if text.starts_with('#') {
        return Rgb::parse(&text).map(|c| (c.0, c.1, c.2));
    }
    let n = row.number("Color").filter(|n| n.is_finite())?;
    if n == 255.0 {
        return None;
    }
    let index = if (0.0..1.0e9).contains(&n) { n.round() as i64 } else { 0 };
    let c = doc.color(index).or_else(|| doc.color(0))?;
    Some((c.r, c.g, c.b))
}

/// The layers of a page, in row order: a vacant row (`Status` 1 or 2 with no name) is no layer. `shapes` is left 0.
pub fn read_layers(doc: &Document, page: u32) -> Result<Vec<Layer>, Problem> {
    crate::tally::draw::table_read();
    require_page(doc, page)?;
    let res = Resolver::new(doc);
    let worked = Worked::new(doc);
    let sheet = SheetRef::Page(page);
    let rows = match res.effective_rows_within(&sheet, &key(), MAX_LAYERS) {
        None => return Ok(Vec::new()),
        Some(Err(n)) => return Err(too_many(n)),
        Some(Ok(rows)) => rows,
    };
    let mut out = Vec::with_capacity(rows.len());
    for row in &rows {
        let Some(ix) = row_ix(row) else { continue };
        let section = key();
        let look = worked.row(&sheet, &section, row);
        let name = look.text("Name").unwrap_or_default();
        let status = look.number("Status").unwrap_or(0.0);
        if (status == 1.0 || status == 2.0) && name.is_empty() {
            continue;
        }
        let name_univ = look.text("NameUniv").unwrap_or_default();
        out.push(Layer {
            ix,
            name,
            name_univ,
            visible: flag(&look, "Visible", true),
            print: flag(&look, "Print", true),
            active: flag(&look, "Active", false),
            lock: flag(&look, "Lock", false),
            snap: flag(&look, "Snap", true),
            glue: flag(&look, "Glue", true),
            colour: colour_of(doc, &sheet, &worked, &look),
            transparency: look.number("ColorTrans").unwrap_or(0.0).clamp(0.0, 1.0),
            shapes: 0,
        });
    }
    Ok(out)
}

fn over_budget() -> Problem {
    Problem::failed(format!(
        "the shapes list more layer memberships than the layers are read for: at most {MAX_PAGE_MEMBER_BYTES} bytes of layer lists are read in one call, and the page's come to more"
    ))
}

/// The numbers a `LayerMember` text lists, **bounded and charged**: a text longer than [`MAX_MEMBER_BYTES`] is read as empty (its length is looked at, nothing else), a
/// shorter one is split and parsed after its bytes are charged to `budget` (refused in words past [`MAX_PAGE_MEMBER_BYTES`]), at most [`MAX_MEMBERS`] pieces of it, **every piece
/// counted** whether it is a number or not. A piece that is not digits is dropped, each number is kept once, and the list is in rising order. One set probe for each piece.
pub fn read_members(text: &str, budget: &mut MemberBudget) -> Result<Vec<u32>, Problem> {
    if text.len() > MAX_MEMBER_BYTES {
        budget.overlong = budget.overlong.saturating_add(1);
        return Ok(Vec::new());
    }
    budget.read = budget.read.saturating_add(text.len());
    if budget.read > MAX_PAGE_MEMBER_BYTES {
        return Err(over_budget());
    }
    let mut set: BTreeSet<u32> = BTreeSet::new();
    for piece in text.split(';').take(MAX_MEMBERS) {
        budget.pieces = budget.pieces.saturating_add(1);
        if let Ok(n) = piece.trim().parse::<u32>() {
            budget.probes = budget.probes.saturating_add(1);
            set.insert(n);
        }
    }
    Ok(set.into_iter().collect())
}

/// The layers `shape` is on by the **saved text** of its own `LayerMember` cell, whatever rows the page has, read as [`read_members`]
/// reads it, **charged to `budget`** (the caller's walk). A reader of a drawing asks [`shape_layers_worked`], which works out a list that is a
/// formula and no saved value. A list an instance would take from its master is not read (no page shape in the files holds one), so such a
/// shape is on no layer until it is assigned one, and the assignment writes a cell of its own, which stops the master's list.
pub fn shape_layers_charged(shape: &Shape, budget: &mut MemberBudget) -> Result<Vec<u32>, Problem> {
    match shape.sheet.cell("LayerMember").and_then(|c| c.value.as_ref()) {
        Some(v) => read_members(v.text(), budget),
        None => Ok(Vec::new()),
    }
}

/// [`shape_layers_charged`] for a shape whose `LayerMember` cell may be a formula and no saved value: that is the list the formula works out to (a text, or a
/// number for a shape on one layer), as the other cells of the picture are read. `sheet` is the shape's address, which the formula is worked out on, **made only when the cell needs it**.
/// A formula that gives none of those is no list: the shape is on no layer, which is the saved reading, since the list is the shape's own cell and no style or master gives one
/// (nothing stands in for it). The text of an answer is read through [`read_members`], bounded and charged like any other.
pub fn shape_layers_worked(
    worked: &Worked<'_>,
    sheet: impl FnOnce() -> SheetRef,
    shape: &Shape,
    budget: &mut MemberBudget,
) -> Result<Vec<u32>, Problem> {
    let Some(cell) = shape.sheet.cell("LayerMember") else { return Ok(Vec::new()) };
    if is_unsaved(cell) {
        return match worked_text(worked, &sheet()) {
            Some(text) => read_members(&text, budget),
            None => Ok(Vec::new()),
        };
    }
    shape_layers_charged(shape, budget)
}

/// Whether a cell of a shape's own sheet holds a formula and no saved value: no style or master gives a `LayerMember` list.
fn is_unsaved(cell: &Cell) -> bool {
    cell.value.is_none() && matches!(cell.formula, FormulaSlot::Local(_))
}

/// The text of the list the `LayerMember` formula of the shape at `sheet` works out to: a text, or a number for a shape on one layer; `None` for a formula that gives neither.
fn worked_text(worked: &Worked<'_>, sheet: &SheetRef) -> Option<Arc<str>> {
    match worked.answer(sheet, &CellAddr::direct("LayerMember")) {
        Some(Answer::Text(text)) => Some(text),
        Some(Answer::Number(n)) => Some(n.to_string().into()),
        _ => None,
    }
}

/// The layers each of the shapes `ids` of page `page` is on, in the order of `ids`, a shape the page does not hold passed over: what Assign to Layer ticks its boxes from. Each
/// list is read as [`shape_layers_worked`] reads it, on one budget for all requested shapes. One walk of the page finds the shapes.
pub fn lists_of(doc: &Document, page: u32, ids: &[u32]) -> Result<Vec<Vec<u32>>, Problem> {
    lists_of_with_budget(doc, page, ids, MemberBudget::default())
}

fn lists_of_with_budget(doc: &Document, page: u32, ids: &[u32], mut budget: MemberBudget) -> Result<Vec<Vec<u32>>, Problem> {
    let wanted: HashSet<u32> = ids.iter().copied().collect();
    let found = crate::draw::scan::scan(doc, page, &wanted)?.found;
    let worked = Worked::new(doc);
    ids.iter()
        .filter_map(|id| {
            let at = found.get(id)?;
            let sheet = || SheetRef::Shape(at.clone());
            Some(shape_layers_worked(&worked, sheet, doc.shape(at)?, &mut budget))
        })
        .collect()
}

/// [`shape_layers_charged`] for one shape on its own (the saved text): a text over [`MAX_MEMBER_BYTES`] is read as on no layer.
pub fn shape_layers(shape: &Shape) -> Vec<u32> {
    shape_layers_charged(shape, &mut MemberBudget::default()).unwrap_or_default()
}

/// The text of a list: the numbers in rising order, joined by semicolons.
fn member_text(set: &BTreeSet<u32>) -> String {
    set.iter().map(u32::to_string).collect::<Vec<_>>().join(";")
}

/// One walk of the page's shapes, a group before its members, for the shapes with a `LayerMember` cell: every list read through [`read_members`] and charged to one budget for the
/// walk, which refuses the page in words when it is spent. The paths are kept only when `keep_paths` says (a removal needs them), each charged against [`MAX_PATH_STEPS`].
fn walk_members(doc: &Document, page: u32, keep_paths: bool) -> Result<Walk, Problem> {
    let top = &doc.page(page).ok_or_else(|| Problem::bad(format!("there is no page {page}")))?.shapes;
    let mut out = Walk { listed: Vec::new(), cost: MemberBudget::default() };
    let worked = Worked::new(doc);
    let mut stack: Vec<(&ShapeList, usize)> = vec![(top, 0)];
    let mut path: Vec<u32> = Vec::new();
    let mut count = 0usize;
    let mut kept_steps = 0usize;
    while let Some(frame) = stack.last_mut() {
        let (list, at) = *frame;
        let Some(shape) = list.get(at) else {
            stack.pop();
            continue;
        };
        frame.1 = at.saturating_add(1);
        count = count.saturating_add(1);
        crate::tally::draw::node_walked();
        if count > MAX_SHAPES_PER_PAGE {
            return Err(Problem::failed(format!("a page holds at most {MAX_SHAPES_PER_PAGE} shapes")));
        }
        let depth = stack.len();
        // The path is kept as the walk goes (a step for each level, not for each shape): a list that is a formula is worked out on the shape's own address.
        path.truncate(depth.saturating_sub(1));
        path.push(u32::try_from(at).unwrap_or(u32::MAX));
        if shape.sheet.cell("LayerMember").is_some() && !shape.del {
            let list =
                shape_layers_worked(&worked, || SheetRef::Shape(ShapeRef { owner: Owner::Page(page), path: path.clone() }), shape, &mut out.cost)?;
            let kept = if keep_paths {
                kept_steps = kept_steps.saturating_add(path.len());
                if kept_steps > MAX_PATH_STEPS {
                    return Err(Problem::failed("the page's shapes are nested too deeply for the layers' lists to be written again in one call"));
                }
                path.clone()
            } else {
                Vec::new()
            };
            out.listed.push((kept, shape.id, list));
        }
        if depth < MAX_SHAPE_DEPTH && !shape.children.is_empty() {
            stack.push((&shape.children, 0));
        }
    }
    Ok(out)
}

/// The layers of a page with the number of shapes on each (a member of a group counted): one walk of the page.
pub fn page_layers(doc: &Document, page: u32) -> Result<Vec<Layer>, Problem> {
    let mut layers = read_layers(doc, page)?;
    if layers.is_empty() {
        return Ok(layers);
    }
    let walk = walk_members(doc, page, false)?;
    let mut counts: HashMap<u32, usize> = HashMap::new();
    for (_, _, list) in &walk.listed {
        for ix in list {
            *counts.entry(*ix).or_insert(0) += 1;
        }
    }
    for layer in &mut layers {
        layer.shapes = counts.get(&layer.ix).copied().unwrap_or(0);
    }
    Ok(layers)
}

/// The standing of one list against the table: the rule the window's pointer and the selections by type and region share.
/// **Hidden** when the list names layers and every one is hidden, **locked** when any is locked (the project rule), **off paper**
/// when none prints, and **no snap** and **no glue** when none allows it. A list that names no row of the table is no
/// list.
pub fn standing_of(list: &[u32], table: &HashMap<u32, &Layer>) -> Standing {
    let rows: Vec<&Layer> = list.iter().filter_map(|ix| table.get(ix).copied()).collect();
    if rows.is_empty() {
        return Standing::default();
    }
    Standing {
        hidden: rows.iter().all(|l| !l.visible),
        locked: rows.iter().any(|l| l.lock),
        off_paper: rows.iter().all(|l| !l.print),
        no_snap: rows.iter().all(|l| !l.snap),
        no_glue: rows.iter().all(|l| !l.glue),
    }
}

/// What the page's layers make of its shapes: for each shape that is not as a shape on no layer is, by `ID` (the first shape of an `ID`; members of groups included). A page whose
/// layers are all plain (visible, printing, unlocked, snapping and gluing) gives an empty map without a walk of its shapes.
pub fn page_standing(doc: &Document, page: u32) -> Result<HashMap<u32, Standing>, Problem> {
    let layers = read_layers(doc, page)?;
    if layers.iter().all(|l| l.visible && l.print && !l.lock && l.snap && l.glue) {
        return Ok(HashMap::new());
    }
    let table: HashMap<u32, &Layer> = layers.iter().map(|l| (l.ix, l)).collect();
    let walk = walk_members(doc, page, false)?;
    let mut out = HashMap::new();
    for (_, id, list) in &walk.listed {
        let standing = standing_of(list, &table);
        if !standing.is_plain() {
            out.entry(*id).or_insert(standing);
        }
    }
    Ok(out)
}

/// Whether the page has a layer that is locked. A page that is not there, and a table of more than [`MAX_LAYERS`] rows (which the layer commands refuse in words, and the
/// window reads as having no standing), have none.
pub fn has_locked_layer(doc: &Document, page: u32) -> bool {
    doc.page(page).is_some() && read_layers(doc, page).is_ok_and(|layers| layers.iter().any(|l| l.lock))
}

/// The first of the shapes `ids` of page `page` (each looked for as `Document::find_shape` finds it) whose own list names a locked layer, with the
/// first locked layer it names (a shape on any locked layer is not selected, moved or edited). Each shape goes by its own list, as the window's pointer does: a
/// group on no locked layer is not barred by a member that is on one, nor a member by its group's list. An `ID` the page does not hold is passed over (the command says so).
///
/// **What it costs.** A page whose table locks nothing costs the read of its table and no walk; else one walk of the page finds every shape named, and their lists are read
/// through [`read_members`] on one budget ([`MAX_PAGE_MEMBER_BYTES`], refused in words when spent).
pub fn first_locked(doc: &Document, page: u32, ids: &[u32]) -> Result<Option<(u32, Layer)>, Problem> {
    if doc.page(page).is_none() || ids.is_empty() {
        return Ok(None);
    }
    let Ok(table) = read_layers(doc, page) else { return Ok(None) };
    let locked: HashMap<u32, &Layer> = table.iter().filter(|l| l.lock).map(|l| (l.ix, l)).collect();
    if locked.is_empty() {
        return Ok(None);
    }
    let ids = crate::draw::scan::distinct(ids);
    let wanted: HashSet<u32> = ids.iter().copied().collect();
    let found = crate::draw::scan::scan(doc, page, &wanted)?.found;
    let mut budget = MemberBudget::default();
    let worked = Worked::new(doc);
    for id in ids {
        let Some(at) = found.get(&id) else { continue };
        let Some(shape) = doc.shape(at) else { continue };
        if let Some(layer) = shape_layers_worked(&worked, || SheetRef::Shape(at.clone()), shape, &mut budget)?.iter().find_map(|ix| locked.get(ix)) {
            return Ok(Some((id, (*layer).clone())));
        }
    }
    Ok(None)
}

/// **A group edited through its members.** The first member, at any depth, of the shapes `ids` of page `page` that hold members, whose own list names
/// a locked layer, as `(group, member, layer)`: `group` is the shape named, `member` the shape inside it. A command that formats, retexts or resizes
/// a group through its members, or writes their lists, refuses it (a shape on a locked layer is not edited;  the specifications say nothing of a group whose member is on one, and a refusal loses nothing).
/// A shape named that holds no members, an `ID` the
/// page does not hold, and a page none of whose layers is locked give `None`, the last with no walk.
///
/// **What it costs.** The read of the page's table, then one walk of the page to find the shapes named (`crate::draw::scan::scan`) and a walk of each group named, iterative and no
/// deeper than the model allows, every member counted against [`MAX_SHAPES_PER_PAGE`] for the call and every list read on one budget.
pub fn locked_member(doc: &Document, page: u32, ids: &[u32]) -> Result<Option<(u32, u32, Layer)>, Problem> {
    if ids.is_empty() || !has_locked_layer(doc, page) {
        return Ok(None);
    }
    let ids = crate::draw::scan::distinct(ids);
    let wanted: HashSet<u32> = ids.iter().copied().collect();
    let found = crate::draw::scan::scan(doc, page, &wanted)?.found;
    let mut locks = Locks::default();
    let worked = Worked::new(doc);
    let mut seen = 0usize;
    for id in ids {
        let Some(at) = found.get(&id) else { continue };
        let Some(group) = doc.shape(at) else { continue };
        // Each list still to look at, with the path of the shape that holds it: a member's list that is a formula is worked out on the member's own address.
        let mut stack: Vec<(&ShapeList, Vec<u32>, usize)> = vec![(&group.children, at.path.clone(), 1)];
        while let Some((list, base, depth)) = stack.pop() {
            for (step, member) in list.iter().enumerate() {
                seen = seen.saturating_add(1);
                if seen > MAX_SHAPES_PER_PAGE {
                    return Err(Problem::failed(format!("a page holds at most {MAX_SHAPES_PER_PAGE} shapes")));
                }
                if member.del {
                    continue;
                }
                let path = || {
                    let mut path = base.clone();
                    path.push(u32::try_from(step).unwrap_or(u32::MAX));
                    path
                };
                let sheet = || SheetRef::Shape(ShapeRef { owner: Owner::Page(page), path: path() });
                if let Some(layer) = locks.of(&worked, page, member, sheet)? {
                    return Ok(Some((id, member.id, layer)));
                }
                if depth < MAX_SHAPE_DEPTH && !member.children.is_empty() {
                    stack.push((&member.children, path(), depth + 1));
                }
            }
        }
    }
    Ok(None)
}

/// Refuses in words, with [`locked_member_words`], a command that `what`s (`formatted`, `resized`, ...) the shapes `ids` of page `page` through their members, when a member
/// of one of them is on a locked layer ([`locked_member`]).
pub(crate) fn refuse_locked_member(doc: &Document, page: u32, ids: &[u32], what: &str) -> Result<(), Problem> {
    match locked_member(doc, page, ids)? {
        Some((group, member, layer)) => Err(Problem::bad(locked_member_words(group, member, &layer, what))),
        None => Ok(()),
    }
}

/// The words of a refusal to `what` (`formatted`, `resized`, ...) the group `group` through its member `member`, which is on the locked layer `layer`.
pub(crate) fn locked_member_words(group: u32, member: u32, layer: &Layer, what: &str) -> String {
    format!(
        "shape {member} in group {group} is on layer {} (\"{}\"), which is locked: a group is not {what} through a member on a locked layer, since a shape on a locked layer is not \
         edited; unlock the layer first",
        layer.ix,
        crate::text::shown(&layer.name, 64)
    )
}

/// The specifications say nothing of a group whose member is on a locked layer, and a refusal loses nothing: refuses
/// in words a command that would take whole (`deleted`, `cut`) or take apart (`ungrouped`) a group among the shapes `ids` of page `page` that holds a member, at any depth, on a
/// locked layer ([`locked_member`]). A delete or a cut takes the member with the group, and an ungroup rewrites the cells that tie it to the group (its frame, and its formulas that
/// name the group), and a shape on a locked layer is not moved, deleted or edited. A copy of such a group is made, its member on the same layer.
pub(crate) fn refuse_locked_in_group(doc: &Document, page: u32, ids: &[u32], what: &str) -> Result<(), Problem> {
    match locked_member(doc, page, ids)? {
        Some((group, member, layer)) => Err(Problem::bad(whole_group_words(group, member, &layer, what))),
        None => Ok(()),
    }
}

/// The words of [`refuse_locked_in_group`]'s refusal to `what` the group `group`, whose member `member` is on the locked layer `layer`.
fn whole_group_words(group: u32, member: u32, layer: &Layer, what: &str) -> String {
    format!(
        "shape {member} in group {group} is on layer {} (\"{}\"), which is locked: a group that holds a shape on a locked layer is not {what}, since that shape is not moved, \
         deleted or edited; unlock the layer first",
        layer.ix,
        crate::text::shown(&layer.name, 64)
    )
}

/// Refuses in words a command that would `what` (`moved`, `deleted`, `cut`) a shape on a locked layer because it goes with the shapes the
/// command names: a member of a container, or a callout tied to a shape (`followers`, each its `ID`, where it is and its shape, each judged by its own list).
/// A shape on a locked layer is not moved or edited; the specifications say nothing of one that a container holds, so the command is refused, which loses nothing.
pub(crate) fn refuse_locked_followers<'a>(
    doc: &Document,
    page: u32,
    followers: impl IntoIterator<Item = (u32, ShapeRef, &'a Shape)>,
    what: &str,
) -> Result<(), Problem> {
    let mut locks = Locks::default();
    let worked = Worked::new(doc);
    for (id, at, shape) in followers {
        if let Some(layer) = locks.of(&worked, page, shape, || SheetRef::Shape(at))? {
            return Err(Problem::bad(follower_words(id, &layer, what)));
        }
    }
    Ok(())
}

/// The words of [`refuse_locked_followers`]'s refusal, for the shape `id` on the locked layer `layer`.
pub(crate) fn follower_words(id: u32, layer: &Layer, what: &str) -> String {
    format!(
        "shape {id} is on layer {} (\"{}\"), which is locked: it would be {what} with the shapes named, as a member of a container or a callout tied to one, and a shape on a \
         locked layer is not moved or edited; unlock the layer first",
        layer.ix,
        crate::text::shown(&layer.name, 64)
    )
}

/// The words of a refusal of an edit of shape `id`, which is on the locked layer `layer`.
pub fn locked_words(id: u32, layer: &Layer) -> String {
    format!(
        "shape {id} is on layer {} (\"{}\"), which is locked: a shape on a locked layer is not selected, moved or edited; unlock the layer first",
        layer.ix,
        crate::text::shown(&layer.name, 64)
    )
}

/// The layer that bars new glue to the shape at `at`, a shape of page `page` (the Glue box says whether a connector may be glued to the layer's
/// shapes; a shape is glued to when any layer its own list names allows it, and a shape on no layer always is): the first layer its list names, when none of them allows glue,
/// else `None`. Glue a file holds is kept as the file has it: this is asked only when an end is glued anew. A table of more than [`MAX_LAYERS`] rows bars nothing (the window
/// reads it as having no standing, and the layer commands refuse it in words).
pub fn glue_barred(worked: &Worked<'_>, page: u32, at: &ShapeRef) -> Option<Layer> {
    let doc = worked.document();
    let table = read_layers(doc, page).ok()?;
    if table.iter().all(|l| l.glue) {
        return None;
    }
    let by_ix: HashMap<u32, &Layer> = table.iter().map(|l| (l.ix, l)).collect();
    let sheet = || SheetRef::Shape(at.clone());
    // A text over the most a list may be is read as on no layer.
    let list = shape_layers_worked(worked, sheet, doc.shape(at)?, &mut MemberBudget::default()).unwrap_or_default();
    let rows: Vec<&Layer> = list.iter().filter_map(|ix| by_ix.get(ix).copied()).collect();
    if rows.iter().any(|l| l.glue) {
        return None;
    }
    rows.first().map(|l| (*l).clone())
}

/// The layer that bars glue to a shape added to page `page` with no list of its own: it joins every active layer that is not locked, and is
/// glued to only when one of them allows glue. `None` when it is glued to: no layer is active, or one that is allows glue.
pub(crate) fn new_shape_glue_barred(doc: &Document, page: u32) -> Option<Layer> {
    let table = read_layers(doc, page).ok()?;
    let joined: Vec<&Layer> = table.iter().filter(|l| l.active && !l.lock).collect();
    if joined.iter().any(|l| l.glue) {
        return None;
    }
    joined.first().map(|l| (*l).clone())
}

/// The words of a refusal to glue a connector to shape `id`, whose layers allow no glue; `layer` is the first of them.
pub(crate) fn glue_words(id: u32, layer: &Layer) -> String {
    format!(
        "shape {id} is on layer {} (\"{}\"), whose Glue box is off: a connector is not glued to a shape whose layers allow no glue; tick Glue for the layer first",
        layer.ix,
        crate::text::shown(&layer.name, 64)
    )
}

// ---------- names ----------

/// The name `text` gives a layer after a change checks, against the layers `others` of the page: no table repeats a name.
fn checked_name(text: &str, others: &[Layer], except: Option<u32>) -> Result<String, Problem> {
    check_new_name(text, others.iter().filter(|l| Some(l.ix) != except).map(|l| l.name.as_str()))
}

/// The name `text` gives a layer after a change checks, when the layers it is to be among have the names `taken`. The window's New Layer dialog asks it of the
/// names its draft would leave on the page, so that what OK would be refused for is said when the name is typed.
pub fn check_new_name<'a>(text: &str, taken: impl IntoIterator<Item = &'a str>) -> Result<String, Problem> {
    let name = text.trim();
    if name.is_empty() {
        return Err(Problem::bad("a layer's name is empty"));
    }
    if name.chars().any(char::is_control) {
        return Err(Problem::bad("a layer's name holds a control character"));
    }
    if name.chars().count() > MAX_NAME_CHARS {
        return Err(Problem::bad(format!("a layer's name is too long: at most {MAX_NAME_CHARS} characters")));
    }
    if RESERVED_NAMES.contains(&name) {
        return Err(Problem::bad(format!(
            "\"{name}\" is a layer name the OpenDocument format reserves for its own layers, which a drawing saved in it would lose: choose another"
        )));
    }
    if taken.into_iter().any(|other| other == name) {
        return Err(Problem::bad(format!("the page already has a layer named \"{}\"", crate::text::shown(name, 64))));
    }
    Ok(name.to_owned())
}

/// The layer `which` names among `layers`.
pub fn find<'a>(layers: &'a [Layer], which: &Which) -> Result<&'a Layer, Problem> {
    let found = match which {
        Which::Ix(ix) => layers.iter().find(|l| l.ix == *ix),
        Which::Name(name) => layers.iter().find(|l| l.name == *name),
    };
    found.ok_or_else(|| match which {
        Which::Ix(ix) => Problem::bad(format!("the page has no layer {ix}")),
        Which::Name(name) => Problem::bad(format!("the page has no layer named \"{}\"", crate::text::shown(name, 64))),
    })
}

// ---------- writing ----------

fn cell_addr(ix: u32, cell: &str) -> CellAddr {
    CellAddr::in_row("Layer", None, RowKey::Ix(ix), cell)
}

fn put(writes: &mut Vec<(SheetRef, CellAddr, CellEdit)>, page: u32, ix: u32, cell: &str, text: &str) {
    writes.push((SheetRef::Page(page), cell_addr(ix, cell), CellEdit::Value(Value::from_text(text))));
}

fn flag_text(on: bool) -> &'static str {
    if on { "1" } else { "0" }
}

fn colour_text(colour: Option<(u8, u8, u8)>) -> String {
    match colour {
        Some((r, g, b)) => format!("#{r:02x}{g:02x}{b:02x}"),
        None => "255".to_owned(),
    }
}

fn transparency_text(t: f64) -> Result<String, Problem> {
    if !t.is_finite() || !(0.0..=1.0).contains(&t) {
        return Err(Problem::bad("`transparency` must be a number from 0 (opaque) to 1 (clear)"));
    }
    Ok(crate::stencil::number_text(t))
}

/// The layer a page's table has no number for yet: one past the highest row, which is 0 for a page with none.
fn next_ix(doc: &Document, page: u32) -> Result<u32, Problem> {
    let sheet = &doc.page(page).ok_or_else(|| Problem::bad(format!("there is no page {page}")))?.sheet;
    let highest = sheet.section(&key()).and_then(|s| s.rows.iter().filter_map(|r| r.ix).max());
    highest.map_or(Ok(0), |h| h.checked_add(1).ok_or_else(|| Problem::failed("no layer numbers are left on the page")))
}

/// Adds a layer to the end of the page's table → its `IX`.
pub(crate) fn add_layer(doc: &mut Document, page: u32, settings: &Settings) -> Result<u32, Problem> {
    let layers = read_layers(doc, page)?;
    let ix = next_ix(doc, page)?;
    let mut writes = Vec::new();
    new_row(&mut writes, page, ix, &layers, settings)?;
    write_cells(doc, writes)?;
    Ok(ix)
}

/// Adds several layers to the end of the page's table in one edit, the table read once. Each answer is its new row's `IX`, or why that layer is not made (its name,
/// or a full table).
pub(crate) fn add_layers(doc: &mut Document, page: u32, wanted: &[Settings]) -> Result<Vec<Result<u32, Problem>>, Problem> {
    let mut layers = read_layers(doc, page)?;
    let mut ix = next_ix(doc, page)?;
    let mut writes = Vec::new();
    let mut made = Vec::with_capacity(wanted.len());
    for settings in wanted {
        match new_row(&mut writes, page, ix, &layers, settings) {
            Ok(layer) => {
                layers.push(layer);
                made.push(Ok(ix));
                ix = ix.checked_add(1).ok_or_else(|| Problem::failed("no layer numbers are left on the page"))?;
            }
            Err(why) => made.push(Err(why)),
        }
    }
    if !writes.is_empty() {
        write_cells(doc, writes)?;
    }
    Ok(made)
}

/// The writes of a new layer's row `ix` among the layers `others`, all eleven cells, and the layer it makes. Nothing is added to
/// `writes` for one that is refused.
fn new_row(writes: &mut Vec<(SheetRef, CellAddr, CellEdit)>, page: u32, ix: u32, others: &[Layer], settings: &Settings) -> Result<Layer, Problem> {
    if others.len() >= MAX_LAYERS {
        return Err(Problem::failed(format!("a page holds at most {MAX_LAYERS} layers")));
    }
    let name = checked_name(settings.name.as_deref().unwrap_or(""), others, None)?;
    let (lock, active) = (settings.lock.unwrap_or(false), settings.active.unwrap_or(false));
    if lock && active {
        return Err(Problem::bad("a locked layer cannot be active"));
    }
    let transparency = settings.transparency.map_or(Ok("0".to_owned()), transparency_text)?;
    let layer = Layer {
        ix,
        name: name.clone(),
        name_univ: name.clone(),
        visible: settings.visible.unwrap_or(true),
        print: settings.print.unwrap_or(true),
        active,
        lock,
        snap: settings.snap.unwrap_or(true),
        glue: settings.glue.unwrap_or(true),
        colour: settings.colour.unwrap_or(None),
        transparency: settings.transparency.unwrap_or(0.0),
        shapes: 0,
    };
    for (cell, text) in [
        ("Name", name.clone()),
        ("NameUniv", name),
        ("Visible", flag_text(layer.visible).to_owned()),
        ("Print", flag_text(layer.print).to_owned()),
        ("Active", flag_text(active).to_owned()),
        ("Lock", flag_text(lock).to_owned()),
        ("Snap", flag_text(layer.snap).to_owned()),
        ("Glue", flag_text(layer.glue).to_owned()),
        ("Color", colour_text(layer.colour)),
        ("ColorTrans", transparency),
        ("Status", "0".to_owned()),
    ] {
        put(writes, page, ix, cell, &text);
    }
    Ok(layer)
}

/// Changes the layer `ix` of the page. A rename keeps the shapes on it. A locked layer cannot be active:
/// `active` on a locked layer is refused, and locking an active layer makes it inactive, which the answer says.
pub fn set_layer(doc: &mut Document, page: u32, ix: u32, settings: &Settings) -> Result<SetOutcome, Problem> {
    let layers = read_layers(doc, page)?;
    let layer = layers.iter().find(|l| l.ix == ix).ok_or_else(|| Problem::bad(format!("the page has no layer {ix}")))?;
    let mut writes = Vec::new();
    let mut outcome = SetOutcome::default();
    if let Some(text) = &settings.name {
        let name = checked_name(text, &layers, Some(ix))?;
        put(&mut writes, page, ix, "Name", &name);
        // The universal name follows a rename when it was the name.
        if layer.name_univ == layer.name || layer.name_univ.is_empty() {
            put(&mut writes, page, ix, "NameUniv", &name);
        }
    }
    let (lock, active) = (settings.lock.unwrap_or(layer.lock), settings.active.unwrap_or(layer.active));
    if lock && settings.active == Some(true) {
        return Err(Problem::bad("a locked layer cannot be active"));
    }
    let active = if lock && active {
        outcome.deactivated = settings.lock == Some(true);
        false
    } else {
        active
    };
    if let Some(on) = settings.visible {
        put(&mut writes, page, ix, "Visible", flag_text(on));
    }
    if let Some(on) = settings.print {
        put(&mut writes, page, ix, "Print", flag_text(on));
    }
    if settings.lock.is_some() {
        put(&mut writes, page, ix, "Lock", flag_text(lock));
    }
    if settings.active.is_some() || outcome.deactivated {
        put(&mut writes, page, ix, "Active", flag_text(active));
    }
    if let Some(on) = settings.snap {
        put(&mut writes, page, ix, "Snap", flag_text(on));
    }
    if let Some(on) = settings.glue {
        put(&mut writes, page, ix, "Glue", flag_text(on));
    }
    if let Some(colour) = settings.colour {
        put(&mut writes, page, ix, "Color", &colour_text(colour));
    }
    if let Some(t) = settings.transparency {
        put(&mut writes, page, ix, "ColorTrans", &transparency_text(t)?);
    }
    if writes.is_empty() {
        return Err(Problem::bad("there is nothing to change: give a name or a setting"));
    }
    write_cells(doc, writes)?;
    Ok(outcome)
}

/// The paths of the shapes at `at` and every member of it, at any depth, the shape first.
fn subtree_paths(doc: &Document, at: &ShapeRef) -> Vec<Vec<u32>> {
    let mut out: Vec<Vec<u32>> = vec![at.path.clone()];
    let Some(shape) = doc.shape(at) else { return out };
    let mut stack: Vec<(&ShapeList, Vec<u32>, usize)> = vec![(&shape.children, at.path.clone(), 1)];
    while let Some((list, base, depth)) = stack.pop() {
        // A deleted-member marker is no member of the group.
        for (i, member) in list.iter().enumerate().filter(|(_, member)| !member.del) {
            let Ok(step) = u32::try_from(i) else { continue };
            let mut path = base.clone();
            path.push(step);
            out.push(path.clone());
            if depth < MAX_SHAPE_DEPTH && !member.children.is_empty() {
                stack.push((&member.children, path, depth + 1));
            }
        }
    }
    out
}

fn shape_at<'d>(doc: &'d Document, page: u32, path: &[u32]) -> Option<&'d Shape> {
    doc.shape(&ShapeRef { owner: Owner::Page(page), path: path.to_vec() }).map(|v| &**v)
}

/// Puts the shapes `ids` on, adds them to, or takes them from the `layers` (numbers of the page's rows), by the layer assignment rule.
/// A group keeps what its members hold unless `preserve_members` is false, which puts the list on every member at any depth too
/// (the check box).
pub fn assign_layers(doc: &mut Document, page: u32, ids: &[u32], layers: &[u32], mode: Mode, preserve_members: bool) -> Result<Assigned, Problem> {
    let table = read_layers(doc, page)?;
    for ix in layers {
        let layer = table.iter().find(|l| l.ix == *ix).ok_or_else(|| Problem::bad(format!("the page has no layer {ix}")))?;
        if layer.lock && mode != Mode::Remove {
            return Err(Problem::bad(format!(
                "layer {ix} (\"{}\") is locked, and a locked layer takes no new shapes",
                crate::text::shown(&layer.name, 64)
            )));
        }
    }
    let (_, found) = crate::draw::scan::named(doc, page, ids)?;
    // A member named with its group is the group's to change.
    let outer = crate::draw::scan::outermost(found);
    let standing = page_standing(doc, page)?;
    for (id, _) in &outer {
        if standing.get(id).is_some_and(|s| s.locked) {
            return Err(Problem::bad(format!(
                "shape {id} is on a locked layer, and a shape on a locked layer is not edited: unlock the layer first"
            )));
        }
    }
    // A list put on the members too writes the list of a member on a locked layer, which is not edited.
    if !preserve_members {
        let named: Vec<u32> = outer.iter().map(|(id, _)| *id).collect();
        refuse_locked_member(doc, page, &named, "assigned to layers")?;
    }
    let wanted: BTreeSet<u32> = layers.iter().copied().collect();
    let mut writes: Vec<(SheetRef, CellAddr, CellEdit)> = Vec::new();
    // Every list the call reads, the members of groups too, is charged to one budget.
    let mut budget = MemberBudget::default();
    let worked = Worked::new(doc);
    for (_, at) in &outer {
        let paths = if preserve_members { vec![at.path.clone()] } else { subtree_paths(doc, at) };
        if paths.len() > MAX_SHAPES_PER_PAGE {
            return Err(Problem::failed(format!("a page holds at most {MAX_SHAPES_PER_PAGE} shapes")));
        }
        for path in paths {
            let Some(shape) = shape_at(doc, page, &path) else { continue };
            let sheet = || SheetRef::Shape(ShapeRef { owner: Owner::Page(page), path: path.clone() });
            let held: BTreeSet<u32> = shape_layers_worked(&worked, sheet, shape, &mut budget)?.into_iter().collect();
            let next: BTreeSet<u32> = match mode {
                Mode::Replace => wanted.clone(),
                Mode::Add => held.union(&wanted).copied().collect(),
                Mode::Remove => held.difference(&wanted).copied().collect(),
            };
            let had_cell = shape.sheet.cell("LayerMember").is_some();
            let unchanged =
                if had_cell { next == held && list_is_written(&worked, sheet, shape, &next) } else { next.is_empty() && shape.master.is_none() };
            if unchanged {
                continue;
            }
            writes.push((
                SheetRef::Shape(ShapeRef { owner: Owner::Page(page), path }),
                CellAddr::direct("LayerMember"),
                CellEdit::Value(Value::from_text(&member_text(&next))),
            ));
        }
    }
    let written = writes.len();
    write_cells(doc, writes)?;
    Ok(Assigned { shapes: outer.len(), written })
}

/// Whether the shape's `LayerMember` list is already what a list of `set` is written as: its saved text, or, for a formula with no saved value, the text it works out to, so
/// that a command that changes nothing writes nothing and keeps the formula. A formula that gives no list is on no layer, as an empty `set` says.
fn list_is_written(worked: &Worked<'_>, sheet: impl FnOnce() -> SheetRef, shape: &Shape, set: &BTreeSet<u32>) -> bool {
    let Some(cell) = shape.sheet.cell("LayerMember") else { return false };
    if is_unsaved(cell) {
        return worked_text(worked, &sheet()).map_or(set.is_empty(), |text| *text == *member_text(set));
    }
    cell.value.as_ref().is_some_and(|v| v.text() == member_text(set))
}

/// A shape just added joins every active layer that is not locked (a locked layer takes no new member).
/// Nothing is written when there is none.
pub(crate) fn join_active(doc: &mut Document, page: u32, id: u32) -> Result<(), Problem> {
    let layers = read_layers(doc, page)?;
    let active: BTreeSet<u32> = layers.iter().filter(|l| l.active && !l.lock).map(|l| l.ix).collect();
    if active.is_empty() {
        return Ok(());
    }
    let at = crate::draw::require_shape_indexed(doc, page, id)?;
    if doc.shape(&at).is_some_and(|s| s.sheet.cell("LayerMember").is_some()) {
        return Ok(());
    }
    write_cells(doc, vec![(SheetRef::Shape(at), CellAddr::direct("LayerMember"), CellEdit::Value(Value::from_text(&member_text(&active))))])
}

/// [`join_active`] for the shapes just added at `refs` (places on the page the caller has), in one write: what a command that adds many shapes at once asks, where [`join_active`]
/// for each walks the page from its top to find each one. A place that is no shape is passed over.
pub(crate) fn join_active_at(doc: &mut Document, page: u32, refs: &[ShapeRef]) -> Result<(), Problem> {
    let layers = read_layers(doc, page)?;
    let active: BTreeSet<u32> = layers.iter().filter(|l| l.active && !l.lock).map(|l| l.ix).collect();
    if active.is_empty() {
        return Ok(());
    }
    let text = member_text(&active);
    let writes = refs
        .iter()
        .filter(|at| doc.shape(at).is_some_and(|s| s.sheet.cell("LayerMember").is_none()))
        .map(|at| (SheetRef::Shape(at.clone()), CellAddr::direct("LayerMember"), CellEdit::Value(Value::from_text(&text))))
        .collect();
    write_cells(doc, writes)
}

/// Puts the shape `id` of `page` on the page's layers named `names`, as well as the layers it is on: what a drop of a master that names layers does.
///
/// * A name is matched with the page's layers in any letter case (the exact name first), by `Name` or `NameUniv`; a layer the page lacks is made with a new layer's values.
/// * A locked layer takes no new member: it is passed over. So is a name a layer cannot have and a layer a full table has no room for.
/// * With nothing to join, nothing is written, so a caller's [`join_active`] still puts a shape with no list on the active layers.
///
/// → words for each name passed over, which a command tells; nothing fails for them. A shape that is not on the page is refused.
pub(crate) fn join_named(doc: &mut Document, page: u32, id: u32, names: &[&str]) -> Result<Vec<String>, Problem> {
    if names.is_empty() {
        return Ok(Vec::new());
    }
    let at = crate::draw::require_shape_indexed(doc, page, id)?;
    let mut table = read_layers(doc, page)?;
    let mut wanted: BTreeSet<u32> = BTreeSet::new();
    let mut passed = Vec::new();
    for name in names.iter().take(MAX_JOINED_NAMES) {
        let name = name.trim();
        let found = table
            .iter()
            .find(|l| l.name == name)
            .or_else(|| table.iter().find(|l| l.name.eq_ignore_ascii_case(name) || l.name_univ.eq_ignore_ascii_case(name)));
        match found {
            Some(layer) if layer.lock => passed.push(format!(
                "layer \"{}\" is locked, and a locked layer takes no new shape: shape {id} is not on it",
                crate::text::shown(&layer.name, 64)
            )),
            Some(layer) => {
                wanted.insert(layer.ix);
            }
            None => match add_layer(doc, page, &Settings { name: Some(name.to_owned()), ..Settings::default() }) {
                Ok(ix) => {
                    wanted.insert(ix);
                    table = read_layers(doc, page)?;
                }
                Err(problem) => passed.push(format!("shape {id} is not on the layer \"{}\": {}", crate::text::shown(name, 64), problem.message)),
            },
        }
    }
    if wanted.is_empty() {
        return Ok(passed);
    }
    let Some(shape) = doc.shape(&at) else { return Err(Problem::failed("the shape went away")) };
    let sheet = || SheetRef::Shape(at.clone());
    let held: BTreeSet<u32> = shape_layers_worked(&Worked::new(doc), sheet, shape, &mut MemberBudget::default())?.into_iter().collect();
    if shape.sheet.cell("LayerMember").is_some() && wanted.is_subset(&held) {
        return Ok(passed);
    }
    let next: BTreeSet<u32> = held.union(&wanted).copied().collect();
    write_cells(doc, vec![(SheetRef::Shape(at), CellAddr::direct("LayerMember"), CellEdit::Value(Value::from_text(&member_text(&next))))])?;
    Ok(passed)
}

/// Removes the layers `which` (numbers of the page's rows) and closes the numbers (no `Status` is written). With
/// `delete_shapes_too` the shapes that are on none but the removed layers go too: the desktop's dialog deletes them, and the command keeps them
/// unless asked.
///
/// **What it costs.** One walk of the page, every list charged to the walk's budget ([`MAX_PAGE_MEMBER_BYTES`]); the table's numbers are put in a set once, the removed numbers in a
/// sorted list once, and each number of a list is one probe of the set and one binary search: the work is the pieces read times a logarithm, not the pieces times the layers.
pub fn delete_layers(doc: &mut Document, page: u32, which: &[u32], delete_shapes_too: bool) -> Result<Deleted, Problem> {
    let table = read_layers(doc, page)?;
    let known: HashSet<u32> = table.iter().map(|l| l.ix).collect();
    let gone: BTreeSet<u32> = which.iter().copied().collect();
    for ix in &gone {
        if !known.contains(ix) {
            return Err(Problem::bad(format!("the page has no layer {ix}")));
        }
    }
    if gone.is_empty() {
        return Ok(Deleted::default());
    }
    let removed: Vec<u32> = gone.iter().copied().collect();
    let mut lookups = 0u64;
    let (walk, split, taken) = delete::removed_shapes(doc, page, &known, &gone, delete_shapes_too, &mut lookups)?;
    let renumber = delete::renumbering(&removed);
    delete::close_page_rows(doc, page, &gone, &renumber)?;
    let lists_written = delete::write_lists(doc, page, &walk.listed, &renumber, &mut lookups)?;
    drop(renumber);
    let shapes_deleted = if taken.is_empty() { 0 } else { delete_shapes(doc, page, &taken)? };
    let passed = split.map(|split| split.passed).unwrap_or_default();
    Ok(Deleted { removed, shapes_deleted, passed, lists_written, cost: walk.cost, lookups })
}

/// The numbers of the layers no shape of the page is on.
pub fn unreferenced(doc: &Document, page: u32) -> Result<Vec<u32>, Problem> {
    Ok(page_layers(doc, page)?.into_iter().filter(|l| l.shapes == 0).map(|l| l.ix).collect())
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/page/layers/tests.rs"]
mod tests;
