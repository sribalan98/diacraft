//! Following a renumber (amended by the window's spec R29; `docs/commands/sheet.md` "Numbers, inserts and deletes"): every formula
//! that names a row that moved names the same row, and one that named a row that went reads `#REF!`.
//!
//! [`follow`] looks at the local formulas of the sheet's page and of the document's sheet, of the styles and masters for the document's own rows
//! (`TheDoc!`), and of another page only through `Pages[..]`; a formula is read only when its text holds the section's name. Each reference is
//! located by the evaluator's own reading ([`diacraft_calc::Locator`]), and only the bytes of its number are written
//! (`diacraft_formula::reference_spans`), or `REF()` for a row that went; a reference after a call (`LISTSHEETREF()!Width`, `EVALTEXT`) or by a row's
//! name is not followed. The page's `Connect` rows follow a connection point. The work is counted ([`Work`]) against the evaluator's budget, with at
//! most [`MAX_FOLLOWED_FORMULAS`] formulas written and [`MAX_FOLLOWED_NODES`] parts parsed again in one call.
//!
//! [`follow_row_names`] does the same for rows of `Property` that take another name.

mod named_moves;
mod remap;
mod row_renames;

pub(in crate::draw) use named_moves::NamedMoves;
pub(in crate::draw) use remap::Remap;
pub(in crate::draw) use row_renames::RowRenames;

use std::collections::{BTreeSet, HashMap, HashSet};
use std::ops::Range;
use std::sync::Arc;

use diacraft_calc::{Budget, EvalCtx, EvalOptions, Locator, cell_address, reference_name};
use diacraft_doc::{
    Cell, CellAddr, CellEdit, Connect, Connects, Document, FormulaSlot, MAX_SHAPE_DEPTH, MAX_SHAPES_PER_PAGE, Owner, RowKey, RowShape, Section,
    Shape, ShapeList, ShapeRef, Sheet, SheetRef, section_spelling,
};
use diacraft_formula::{MAX_NODES, parse_with_budget, reference_spans};
use diacraft_sort::SharedSort as _;

use crate::draw::Problem;
use crate::draw::drop_scale::exact_length;
use crate::draw::read::Reader;
use crate::draw::shapes::end_cells;
use crate::draw::sheet_rows::sheet_mut;
use crate::draw::write_cells;

/// The most formulas one call writes again.
pub(crate) const MAX_FOLLOWED_FORMULAS: usize = 200_000;

/// The most parts of formulas one call parses again: a tree costs 72 to 128 bytes a part, so this holds the trees of a call to about 130 MB.
pub(crate) const MAX_FOLLOWED_NODES: usize = 1 << 20;

/// The `ToPart` of a `Connect` row at a connection point is this plus the point's `IX`.
const TO_PART_BASE: u32 = 100;

/// What becomes of a row or a section that a call numbers again.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::draw) enum Fate {
    /// It is taken out: a reference to it reads `#REF!`.
    Goes,
    /// It takes this `IX`.
    To(u32),
}

/// What a call's following did, as counts.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Work {
    /// The formulas looked at: every local formula of the sheets scanned.
    pub visited: u64,
    /// The formulas whose text holds the section's name, read for where their references are.
    pub parsed: u64,
    /// The references located.
    pub located: u64,
}

/// What [`follow`] changed.
#[derive(Clone, Debug, Default)]
pub(in crate::draw) struct Followed {
    /// The formulas written again.
    pub formulas: usize,
    /// The `Connect` rows that follow a point, or are dropped with it.
    pub connects: usize,
    /// The pages a formula was written on.
    pub pages: BTreeSet<u32>,
    pub work: Work,
}

/// How the scan writes a reference again: for rows numbered again, or for rows that take another name.
#[derive(Clone, Copy)]
enum Change<'a> {
    Numbers(&'a Remap),
    Names(&'a RowRenames),
}

/// What the scan of a document keeps.
struct Scan<'a, 'c> {
    change: Change<'a>,
    /// A formula is read only when its text holds one of these: the section's name as a reference spells it and as a file names it, or a renamed row's old name.
    needles: Vec<&'a str>,
    locator: Locator<'a, 'c>,
    edits: Vec<(SheetRef, CellAddr, Cell)>,
    pages: BTreeSet<u32>,
    work: Work,
    nodes: usize,
}

impl<'a, 'c> Scan<'a, 'c> {
    fn new(change: Change<'a>, needles: Vec<&'a str>, locator: Locator<'a, 'c>) -> Scan<'a, 'c> {
        Scan { change, needles, locator, edits: Vec::new(), pages: BTreeSet::new(), work: Work::default(), nodes: 0 }
    }

    /// Looks at every local formula of `sheet`, which `at` names. `pages_only`: only a formula that holds a `Pages[..]` qualifier is read.
    fn sheet(&mut self, sheet: &Sheet, at: &dyn Fn() -> SheetRef, pages_only: bool) -> Result<(), Problem> {
        let mut found: Vec<(Option<&Section>, Option<RowKey>, &str, &Cell)> = Vec::new();
        let needles = &self.needles;
        // A renamed row's name may be spelled in any letter case; the section's names are spelled as the drawing spells them.
        let any_case = matches!(self.change, Change::Names(_));
        let mut seen = 0_u64;
        each_formula(sheet, |section, row, name, cell| {
            seen += 1;
            let FormulaSlot::Local(formula) = &cell.formula else { return };
            let source: &str = &formula.source;
            let named = needles.iter().any(|needle| if any_case { holds_ignoring_case(source, needle) } else { source.contains(needle) });
            if formula.is_parsed() && named && (!pages_only || holds_ignoring_case(source, "pages[")) {
                found.push((section, row, name, cell));
            }
        });
        self.work.visited = self.work.visited.saturating_add(seen);
        for (section, row, name, cell) in found {
            let addr = match (section, row) {
                (None, _) => CellAddr::direct(name),
                (Some(section), None) => CellAddr::in_section(section.name.as_str(), section.ix, name),
                (Some(section), Some(row)) => CellAddr::in_row(section.name.as_str(), section.ix, row, name),
            };
            self.formula(at(), addr, cell)?;
        }
        Ok(())
    }

    /// Reads one formula, and keeps the cell it becomes when a reference of it is written again.
    fn formula(&mut self, sheet: SheetRef, addr: CellAddr, cell: &Cell) -> Result<(), Problem> {
        let FormulaSlot::Local(formula) = &cell.formula else { return Ok(()) };
        let Ok(spans) = reference_spans(&formula.source) else { return Ok(()) };
        self.work.parsed = self.work.parsed.saturating_add(1);
        let mut edits: Vec<(Range<usize>, String)> = Vec::new();
        for span in &spans {
            let located = self.locator.locate(&sheet, &span.reference);
            self.work.located = self.work.located.saturating_add(1);
            match located {
                Some((target, found)) => edits.extend(match self.change {
                    Change::Numbers(remap) => remap.edit(&target, &found, span, &formula.source),
                    Change::Names(renames) => renames.edit(&target, &found, span, &formula.source),
                }),
                None if self.locator.exhausted() => return Err(too_large()),
                None => {}
            }
        }
        if edits.is_empty() {
            return Ok(());
        }
        edits.shared_sort_by_key(|(range, _)| (range.start, range.end));
        let mut text = String::with_capacity(formula.source.len() + 8);
        let mut copied = 0_usize;
        for (range, new) in &edits {
            if range.start < copied {
                // Two edits over the same bytes: a formula this reading does not understand. It is left as it is, and said.
                return Err(Problem::failed("a formula names a row in a way that cannot be followed: the rows were not numbered again"));
            }
            text.push_str(formula.source.get(copied..range.start).ok_or_else(unwritable)?);
            text.push_str(new);
            copied = range.end;
        }
        text.push_str(formula.source.get(copied..).ok_or_else(unwritable)?);
        let written = parse_with_budget(&text, MAX_NODES);
        if !written.is_parsed() {
            return Err(unwritable());
        }
        self.nodes = self.nodes.saturating_add(written.node_count());
        if self.nodes > MAX_FOLLOWED_NODES || self.edits.len() >= MAX_FOLLOWED_FORMULAS {
            return Err(Problem::failed(format!(
                "numbering the rows again would write more than {MAX_FOLLOWED_FORMULAS} formulas or {MAX_FOLLOWED_NODES} parts of formulas: nothing was changed"
            )));
        }
        let mut cell = cell.clone();
        cell.formula = FormulaSlot::Local(Arc::new(written));
        if let SheetRef::Shape(ShapeRef { owner: Owner::Page(page), .. }) | SheetRef::Page(page) = &sheet {
            self.pages.insert(*page);
        }
        self.edits.push((sheet, addr, cell));
        Ok(())
    }
}

impl Scan<'_, '_> {
    /// The shapes of a part, each with the sheet it holds.
    fn shapes(&mut self, top: &ShapeList, owner: Owner, pages_only: bool) -> Result<(), Problem> {
        let mut failed: Option<Problem> = None;
        each_shape(top, |path, shape| {
            if failed.is_none()
                && let Err(e) = self.sheet(&shape.sheet, &|| SheetRef::Shape(ShapeRef { owner, path: path.to_vec() }), pages_only)
            {
                failed = Some(e);
            }
        });
        failed.map_or(Ok(()), Err)
    }

    /// Every sheet a reference to the section can be on: the pages (the page of the section whole, the others for `Pages[..]` only), the document's sheet, and for the
    /// document's own rows the styles and the masters.
    fn document(&mut self, reading: &Document, remap: &Remap) -> Result<(), Problem> {
        let (page, document) = match &remap.sheet {
            SheetRef::Shape(ShapeRef { owner: Owner::Page(page), .. }) | SheetRef::Page(page) => (Some(*page), false),
            other => (None, matches!(other, SheetRef::Document)),
        };
        for p in reading.pages.iter() {
            let id = p.id;
            let pages_only = !document && Some(id) != page;
            self.sheet(&p.sheet, &|| SheetRef::Page(id), pages_only)?;
            self.shapes(&p.shapes, Owner::Page(id), pages_only)?;
        }
        self.sheet(&reading.sheet, &|| SheetRef::Document, false)?;
        if document {
            for style in reading.styles.iter() {
                let id = style.id;
                self.sheet(&style.sheet, &|| SheetRef::Style(id), false)?;
            }
            for master in reading.masters.iter() {
                let id = master.id;
                self.sheet(&master.sheet, &|| SheetRef::Master(id), false)?;
                self.shapes(&master.shapes, Owner::Master(id), false)?;
            }
        } else {
            self.own_sheets(reading, remap)?;
        }
        Ok(())
    }

    /// Every sheet that can name a renamed row: the pages that hold one, and the other pages, the document's sheet and the styles where they name a page.
    fn naming(&mut self, reading: &Document, held: &BTreeSet<u32>) -> Result<(), Problem> {
        for p in reading.pages.iter() {
            let id = p.id;
            let pages_only = !held.contains(&id);
            self.sheet(&p.sheet, &|| SheetRef::Page(id), pages_only)?;
            self.shapes(&p.shapes, Owner::Page(id), pages_only)?;
        }
        self.sheet(&reading.sheet, &|| SheetRef::Document, true)?;
        for style in reading.styles.iter() {
            let id = style.id;
            self.sheet(&style.sheet, &|| SheetRef::Style(id), true)?;
        }
        Ok(())
    }

    /// The formulas of the sheets that hold the section themselves when it is a style's or a master's: a formula on a style, on a master's page sheet or on the shapes of a
    /// master that names a row of its own sheet names it as one on a page does, and reads `#REF!` when the row goes. The property test found a formula on a master's shape left naming
    /// a row that had gone, to read the row that took its number later.
    fn own_sheets(&mut self, reading: &Document, remap: &Remap) -> Result<(), Problem> {
        match &remap.sheet {
            SheetRef::Style(id) => {
                let id = *id;
                if let Some(style) = reading.style(id) {
                    self.sheet(&style.sheet, &|| SheetRef::Style(id), false)?;
                }
            }
            SheetRef::Master(id) | SheetRef::Shape(ShapeRef { owner: Owner::Master(id), .. }) => {
                let id = *id;
                if let Some(master) = reading.master(id) {
                    self.sheet(&master.sheet, &|| SheetRef::Master(id), false)?;
                    self.shapes(&master.shapes, Owner::Master(id), false)?;
                }
            }
            _ => {}
        }
        Ok(())
    }
}

/// The named rows that take another place when a row goes in at the old place `at`.
pub(in crate::draw) fn named_after_insert(effective: &[RowShape], at: usize) -> NamedMoves {
    let mut moves = NamedMoves::default();
    for (place, row) in effective.iter().enumerate() {
        let RowKey::Name(name) = &row.key else { continue };
        if place < at {
            continue;
        }
        let Ok(old) = u32::try_from(place) else { continue };
        let Some(to) = old.checked_add(1) else { continue };
        moves.by_name.insert(Arc::clone(name), Fate::To(to));
        moves.by_place.insert(old, Fate::To(to));
    }
    moves
}

/// The named rows that take another place when the row at the place `gone` goes: the row goes with them.
pub(in crate::draw) fn named_after_delete(effective: &[RowShape], gone: usize) -> NamedMoves {
    let mut moves = NamedMoves::default();
    for (place, row) in effective.iter().enumerate() {
        let RowKey::Name(name) = &row.key else { continue };
        let fate = if place == gone {
            Fate::Goes
        } else if place > gone {
            let Some(to) = place.checked_sub(1).and_then(|new| u32::try_from(new).ok()) else { continue };
            Fate::To(to)
        } else {
            continue;
        };
        moves.by_name.insert(Arc::clone(name), fate);
        if let Ok(old) = u32::try_from(place) {
            moves.by_place.insert(old, fate);
        }
    }
    moves
}

/// Whether `text` holds `needle`, whatever the letter case of either's ASCII letters.
fn holds_ignoring_case(text: &str, needle: &str) -> bool {
    let (text, needle) = (text.as_bytes(), needle.as_bytes());
    needle.is_empty() || text.windows(needle.len()).any(|window| window.eq_ignore_ascii_case(needle))
}

/// The formula cells of one sheet, each with where it is: `visit(section, row key, cell name, cell)`.
fn each_formula<'a>(sheet: &'a Sheet, mut visit: impl FnMut(Option<&'a Section>, Option<RowKey>, &'a str, &'a Cell)) {
    for (name, cell) in &sheet.cells {
        if matches!(cell.formula, FormulaSlot::Local(_)) {
            visit(None, None, name.as_str(), cell);
        }
    }
    for held in &sheet.sections {
        let section: &Section = held;
        if section.del {
            continue;
        }
        for (name, cell) in &section.cells {
            if matches!(cell.formula, FormulaSlot::Local(_)) {
                visit(Some(section), None, name.as_str(), cell);
            }
        }
        for row in &section.rows {
            if row.del || !row.cells.values().any(|c| matches!(c.formula, FormulaSlot::Local(_))) {
                continue;
            }
            let Some(key) = row.key(section.name.as_str()) else { continue };
            for (name, cell) in &row.cells {
                if matches!(cell.formula, FormulaSlot::Local(_)) {
                    visit(Some(section), Some(key.clone()), name.as_str(), cell);
                }
            }
        }
    }
}

/// The shapes of a part, each with its path, outermost first, to the depth the model holds: a group before its members.
fn each_shape<'a>(top: &'a ShapeList, mut visit: impl FnMut(&[u32], &'a Shape)) {
    let mut stack: Vec<(&'a ShapeList, usize)> = vec![(top, 0)];
    let mut path: Vec<u32> = Vec::new();
    let mut walked = 0_usize;
    while let Some(frame) = stack.last_mut() {
        let (list, at) = *frame;
        let Some(shape) = list.get(at) else {
            stack.pop();
            continue;
        };
        frame.1 = at.saturating_add(1);
        walked = walked.saturating_add(1);
        if walked > MAX_SHAPES_PER_PAGE {
            return;
        }
        path.truncate(stack.len().saturating_sub(1));
        path.push(u32::try_from(at).unwrap_or(u32::MAX));
        if !shape.del {
            visit(&path, shape);
        }
        if stack.len() < MAX_SHAPE_DEPTH && !shape.children.is_empty() {
            stack.push((&shape.children, 0));
        }
    }
}

fn unwritable() -> Problem {
    Problem::failed("a formula that names a row could not be written again with its new number: nothing was changed")
}

fn too_large() -> Problem {
    Problem::failed("the drawing is too large to find the formulas that name the rows within the budget of the evaluator: nothing was changed")
}

/// Writes every formula that names a row of `remap` as it is named now, and puts the `Connect` rows right, on `doc`. The rows themselves are not touched here: the caller
/// numbers them again after, so that a formula that is in a row that moves is found where it is.
pub(in crate::draw) fn follow(doc: &mut Document, remap: &Remap) -> Result<Followed, Problem> {
    if remap.is_empty() {
        return Ok(Followed::default());
    }
    let mut followed = Followed::default();
    let edits = {
        let reading: &Document = doc;
        let mut ctx = EvalCtx::new(EvalOptions::default(), Budget::default());
        let mut needles: Vec<&str> = vec![remap.name.as_ref()];
        needles.extend(section_spelling(remap.name.as_ref()));
        let mut scan = Scan::new(Change::Numbers(remap), needles, Locator::new(reading, &mut ctx));
        scan.document(reading, remap)?;
        followed.work = scan.work;
        followed.pages = std::mem::take(&mut scan.pages);
        std::mem::take(&mut scan.edits)
    };
    followed.formulas = edits.len();
    write_formulas(doc, edits)?;
    followed.connects = follow_connects(doc, remap)?;
    Ok(followed)
}

/// Writes every formula that names a row of `renames` by its new name, on `doc`. The rows themselves are not renamed here: the caller does that after, so that each
/// reference is found where its row is.
pub(in crate::draw) fn follow_row_names(doc: &mut Document, renames: &RowRenames) -> Result<(), Problem> {
    let edits = {
        let reading: &Document = doc;
        let mut ctx = EvalCtx::new(EvalOptions::default(), Budget::default());
        let needles: BTreeSet<&str> = renames.sheets.values().flatten().map(|(old, _)| old.as_ref()).collect();
        let held: BTreeSet<u32> = renames
            .sheets
            .keys()
            .filter_map(|sheet| match sheet {
                SheetRef::Shape(ShapeRef { owner: Owner::Page(page), .. }) => Some(*page),
                _ => None,
            })
            .collect();
        let mut scan = Scan::new(Change::Names(renames), needles.into_iter().collect(), Locator::new(reading, &mut ctx));
        scan.naming(reading, &held)?;
        std::mem::take(&mut scan.edits)
    };
    write_formulas(doc, edits)
}

/// Puts the cells in the sheets they are of, a sheet at a time.
fn write_formulas(doc: &mut Document, edits: Vec<(SheetRef, CellAddr, Cell)>) -> Result<(), Problem> {
    let mut by_sheet: HashMap<SheetRef, Vec<(CellAddr, Cell)>> = HashMap::new();
    for (sheet, addr, cell) in edits {
        by_sheet.entry(sheet).or_default().push((addr, cell));
    }
    for (sheet, cells) in by_sheet {
        let target = sheet_mut(doc, &sheet).ok_or_else(|| Problem::failed("a sheet that holds a formula to write again is not there"))?;
        for (addr, cell) in cells {
            target.set_cell(&addr, cell).map_err(|e| Problem::failed(e.to_string()))?;
        }
    }
    Ok(())
}

/// The ends that were glued to a point that went stand where they are, as plain numbers: without the point, the glue formula of the end would read one that is not
/// there, and no edit that moves the other end of the connector could work it out.
fn stand_free(doc: &mut Document, page: u32, gone: &[Connect]) -> Result<(), Problem> {
    let ends: Vec<(u32, (&str, &str))> = gone.iter().filter_map(|c| Some((c.from_sheet, end_cells(c.from_cell.as_deref())?))).collect();
    if ends.is_empty() {
        return Ok(());
    }
    let wanted: HashSet<u32> = ends.iter().map(|(id, _)| *id).collect();
    let found = crate::draw::scan(doc, page, &wanted)?;
    let reader = Reader::new(doc);
    let mut writes = Vec::with_capacity(ends.len().saturating_mul(2));
    for (id, (x, y)) in ends {
        let Some(at) = found.found.get(&id) else { continue };
        let sheet = SheetRef::Shape(at.clone());
        for name in [x, y] {
            writes.push((sheet.clone(), CellAddr::direct(name), CellEdit::Cell(exact_length(reader.number(&sheet, name)))));
        }
    }
    write_cells(doc, writes)
}

/// The `Connect` rows of the page of a shape whose connection points are numbered again: a row glued to a point that moves follows it (`ToPart` and `ToCell`), and one glued to
/// a point that went, or to a section that went, is dropped, and its end stands where it was ([`stand_free`]). → how many rows changed.
fn follow_connects(doc: &mut Document, remap: &Remap) -> Result<usize, Problem> {
    let SheetRef::Shape(at) = &remap.sheet else { return Ok(0) };
    let Owner::Page(page) = at.owner else { return Ok(0) };
    if remap.name.as_ref() != "Connection" {
        return Ok(0);
    }
    let Some(id) = doc.shape(at).map(|shape| shape.id) else { return Ok(0) };
    let Some(held) = doc.page(page) else { return Ok(0) };
    let whole = matches!(remap.sections.get(&None), Some(Fate::Goes));
    let fate_of = |ix: u32| -> Option<Fate> {
        if whole {
            return Some(Fate::Goes);
        }
        if remap.rows_of == Some(None) { remap.rows.get(&ix).copied().or_else(|| remap.named_places.get(&ix).copied()) } else { None }
    };
    let mut changed = 0_usize;
    let mut list: Vec<Connect> = Vec::with_capacity(held.connects.len());
    let mut gone: Vec<Connect> = Vec::new();
    for connect in held.connects.iter() {
        let mut connect = connect.clone();
        if connect.to_sheet != id {
            list.push(connect);
            continue;
        }
        // The point it is glued to: by its `ToPart` (100 plus the `IX`), else by the reference in its `ToCell`.
        let by_cell = connect
            .to_cell
            .as_deref()
            .and_then(|text| cell_address(text).ok())
            .filter(|a| a.section.as_ref().is_some_and(|k| k.name.as_str() == "Connection"));
        let old_ix = match (connect.to_part, &by_cell) {
            (Some(part), _) if part >= TO_PART_BASE => Some(part - TO_PART_BASE),
            (_, Some(addr)) => match &addr.row {
                Some(RowKey::Ix(ix)) => Some(*ix),
                _ => None,
            },
            _ => None,
        };
        // A row that tells its point by name alone (no `ToPart`) goes with the point, whatever letter case it spells the name in, as the evaluator reads names.
        let named = by_cell.as_ref().filter(|_| connect.to_part.is_none()).and_then(|addr| match &addr.row {
            Some(RowKey::Name(name)) => Some(name),
            _ => None,
        });
        let goes_by_name =
            |name: &Arc<str>| whole || remap.named_rows.iter().any(|(gone, fate)| *fate == Fate::Goes && gone.eq_ignore_ascii_case(name));
        let fate = if named.is_some_and(goes_by_name) { Some(Fate::Goes) } else { old_ix.and_then(fate_of) };
        match fate {
            None => list.push(connect),
            Some(Fate::Goes) => {
                changed += 1;
                gone.push(connect);
            }
            Some(Fate::To(new)) => {
                connect.to_part = connect.to_part.map(|_| TO_PART_BASE.saturating_add(new));
                if let Some(mut addr) = by_cell {
                    addr.row = Some(RowKey::Ix(new));
                    if let Some(text) = reference_name(&addr) {
                        connect.to_cell = Some(Arc::from(text));
                    }
                }
                changed += 1;
                list.push(connect);
            }
        }
    }
    if changed > 0 {
        let page = crate::draw::page_mut(doc, page).ok_or_else(|| Problem::failed("the page went away"))?;
        page.connects = Connects::from_vec(list);
    }
    stand_free(doc, page, &gone)?;
    Ok(changed)
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/sheet/sheet_follow/tests.rs"]
mod tests;
