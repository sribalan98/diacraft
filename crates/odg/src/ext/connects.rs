//! The connections of a page that no element of an `.odg` says as the drawing has them: a line glued to a guide, a shape glued to a guide or by its side, a
//! second place for one end, a row that names a shape the page does not hold, and the row of a connector that is glued but whose cells or parts are not the ones the reader gives it.
//!
//! **An element of a line says one place for each of its two ends**, and the reader makes one form of row of it. The writer therefore takes the page's rows apart before anything is made of the
//! drawing ([`take`]), as it takes its deleted-member markers out: a row an element says stays on the page in the reader's form, so that the comparison with the file, the numbering of the glue
//! points and the checks meet that form alone, and the rest rides in the `page` entry of DiaCraft's document file (`ext::docfile::connects`), a connector's own spelling of a row beside it. The
//! reader puts each back.

mod end_glue;
mod kept_glue;
mod kept_row;
mod on_page;

pub use end_glue::EndGlue;
pub(crate) use kept_glue::KeptGlue;
pub(crate) use kept_row::KeptRow;
pub(crate) use on_page::OnPage;

use std::collections::{BTreeMap, HashMap, HashSet};
use std::sync::Arc;

use diacraft_doc::{Connect, Connects, Document, MAX_ROWS_PER_SECTION, Page, RawAttrs};

use crate::read::elements::connectors::{Glue, Which, connect};
use crate::write::{SaveNote, WriteWork};

/// The first `ToPart` of a connection point: the part is this and the row.
const FIRST_ROW_PART: u32 = 100;

/// The `ToPart` of a whole shape.
const WHOLE_SHAPE: u32 = 3;

/// What a shape is to a row of glue.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Role {
    /// A line or a connector, whose element names what its two ends are glued to.
    Line,
    /// A one-dimensional shape that holds shapes, whose `group` entry says what its ends are glued to.
    LineGroup,
    Guide,
    Other,
}

/// The rows of a page, taken apart.
struct Split {
    /// The rows an element or the entry of a group says, in the reader's form.
    said: Vec<Connect>,
    /// What DiaCraft's data keeps: the spellings by the connector and its end, then the rows no element says in the order of the page.
    kept: Vec<KeptRow>,
}

/// The rows of `connects` taken apart, by the shapes of `on_page`. A row that DiaCraft worked out itself stays when an element says it, and is worked out again on the read when none does.
fn split(connects: &Connects, on_page: &OnPage<'_>) -> Split {
    let mut out = Split { said: Vec::new(), kept: Vec::new() };
    let mut spelled: BTreeMap<(u32, bool), KeptRow> = BTreeMap::new();
    let mut ends: HashSet<(u32, bool)> = HashSet::new();
    for row in connects {
        match said_row(row, on_page) {
            // An element says one place for an end: the first.
            Some((begin, said)) if ends.insert((row.from_sheet, begin)) => {
                if !row.derived && !same_row(row, &said) {
                    spelled.insert((row.from_sheet, !begin), KeptRow::spelled(row));
                }
                out.said.push(Connect { raw: row.raw.clone(), ext: row.ext.clone(), ..said });
            }
            _ if row.derived => {}
            _ => out.kept.push(KeptRow::alone(row, on_page)),
        }
    }
    // The order of the elements is the file's, so the spellings are in an order that is not the page's.
    out.kept.splice(0..0, spelled.into_values());
    out
}

/// Whether two rows say the same with their cells and parts.
pub(crate) fn same_row(a: &Connect, b: &Connect) -> bool {
    (a.from_sheet, &a.from_cell, a.from_part, a.to_sheet, &a.to_cell, a.to_part)
        == (b.from_sheet, &b.from_cell, b.from_part, b.to_sheet, &b.to_cell, b.to_part)
}

/// The end a row is from, `true` for the begin: by the cell it names (`BeginX`, `EndY`), and by its part when it names none (`FromPart` 7 to 9 are the begin's, 10 to 12 the end's).
pub(crate) fn end_of(row: &Connect) -> Option<bool> {
    match row.from_cell.as_deref().filter(|cell| !cell.is_empty()) {
        Some("BeginX" | "BeginY") => Some(true),
        Some("EndX" | "EndY") => Some(false),
        Some(_) => None,
        None => match row.from_part {
            Some(7..=9) => Some(true),
            Some(10..=12) => Some(false),
            _ => None,
        },
    }
}

/// What the row `row` of the end `begin` is glued to, as an element can say it: `Some(None)` for the whole shape and `Some(Some(row))` for a connection point; `None` for any other part (a side, a
/// guide). A row with no `ToPart` is glued to what its cell names, the pin being the whole shape, and one with no cell either to what the end's own formula says ([`OnPage::point_of_end`]); one to a
/// guide says no more than that it is held by the guide.
fn target_of(row: &Connect, begin: bool, to: Role, on_page: &OnPage<'_>) -> Option<Option<u32>> {
    let point = match row.to_part {
        Some(WHOLE_SHAPE) => return Some(None),
        Some(part) => part.checked_sub(FIRST_ROW_PART)?,
        None if to == Role::Guide => return None,
        None => match named_cell(row) {
            None => return Some(on_page.point_of_end(row, begin)),
            Some("PinX" | "PinY") => return Some(None),
            Some(cell) => point_of(cell)?,
        },
    };
    is_row(point).then_some(Some(point))
}

/// The cell the row is glued to, when it names one.
fn named_cell(row: &Connect) -> Option<&str> {
    row.to_cell.as_deref().filter(|cell| !cell.is_empty())
}

/// Whether a section may hold a row at `point`.
fn is_row(point: u32) -> bool {
    usize::try_from(point).is_ok_and(|at| at < MAX_ROWS_PER_SECTION)
}

/// The row of the connection point a cell is of, from 0: `Connections.X3`, `Connections.Y3` and `Connections.Row_3.X` are of the row 2.
fn point_of(cell: &str) -> Option<u32> {
    let rest = cell.strip_prefix("Connections.")?;
    let number = match rest.strip_prefix("Row_") {
        Some(named) => named.strip_suffix(".X").or_else(|| named.strip_suffix(".Y"))?,
        None => rest.strip_prefix(['X', 'Y'])?,
    };
    diacraft_sheetxml::passthrough::canonical_u32(number)?.checked_sub(1)
}

/// The end `row` is from and the row the reader makes of what the file says of it; `None` for a row the file says nowhere but in DiaCraft's data.
pub(crate) fn said_row(row: &Connect, on_page: &OnPage<'_>) -> Option<(bool, Connect)> {
    said_from(row, on_page.role(row.from_sheet)?, on_page)
}

/// [`said_row`] for a row from a shape of the role `from`.
fn said_from(row: &Connect, from: Role, on_page: &OnPage<'_>) -> Option<(bool, Connect)> {
    let (to, begin) = (on_page.role(row.to_sheet)?, end_of(row)?);
    let said = match from {
        Role::Line => {
            let glue = Glue { target: row.to_sheet, row: target_of(row, begin, to, on_page)? };
            connect(row.from_sheet, if begin { Which::Begin } else { Which::End }, glue)
        }
        // The entry of the group says the cell and the parts as they are.
        Role::LineGroup if named_cell(row).is_some() => Connect {
            from_cell: Some(Arc::from(if begin { "BeginX" } else { "EndX" })),
            raw: RawAttrs::new(),
            ext: Default::default(),
            derived: false,
            ..row.clone()
        },
        _ => return None,
    };
    Some((begin, said))
}

/// `doc` with the rows an element says alone, each in the reader's form, and the rows DiaCraft's data keeps; `None` when that is every page as it is, which costs a look at each shape of a page that has
/// connections. The shapes and the rows looked at are counted in `steps`.
pub(crate) fn take(doc: &Document, steps: &mut u64) -> Option<(Document, KeptGlue)> {
    let mut out: Option<Document> = None;
    let mut glue = KeptGlue::default();
    for (at, page) in doc.pages.iter().enumerate() {
        let Some((said, kept)) = take_page(page, steps) else { continue };
        glue.put(page.id, kept);
        if let Some(slot) = out.get_or_insert_with(|| doc.clone()).pages.get_mut(at) {
            Arc::make_mut(slot).connects = said;
        }
    }
    out.map(|doc| (doc, glue))
}

/// [`take`] for one page: its rows in the reader's form, and what is kept.
pub(crate) fn take_page(page: &Page, steps: &mut u64) -> Option<(Connects, Vec<KeptRow>)> {
    if page.connects.is_empty() {
        return None;
    }
    let on_page = OnPage::of(page, steps);
    *steps = steps.saturating_add(page.connects.len() as u64);
    let split = split(&page.connects, &on_page);
    let as_it_is = split.kept.is_empty() && split.said.len() == page.connects.len();
    (!as_it_is).then(|| (Connects::from_vec(split.said), split.kept))
}

/// [`take`] for the drawing a save is given, its steps counted in the save's.
pub(crate) fn take_counted(doc: &Document, work: &mut WriteWork) -> Option<(Document, Arc<KeptGlue>)> {
    let mut steps = 0;
    let split = take(doc, &mut steps);
    work.cells_compared = work.cells_compared.saturating_add(steps);
    split.map(|(doc, glue)| (doc, Arc::new(glue)))
}

/// [`take`] for the drawing read again of the file a save goes into: what its data keeps is noted, and the drawing holds the rows its elements say.
pub(crate) fn take_of_file(baseline: Document, work: &mut WriteWork) -> Document {
    let (baseline, glue) = match take_counted(&baseline, work) {
        Some(split) => split,
        None => (baseline, Arc::default()),
    };
    work.base_kept_glue = Some(glue);
    baseline
}

/// What a save says of the connections between two shapes of a page that the file's markup does not say: those a package holds anew in DiaCraft's data, and those one flat drawing, which has no such
/// data, leaves out. A save that wrote the file's own bytes says nothing.
pub(crate) fn notes(doc: &Document, work: &WriteWork) -> Vec<SaveNote> {
    let Some(of_file) = &work.base_kept_glue else { return Vec::new() };
    let mut out = Vec::new();
    for (at, page) in doc.pages.iter().enumerate() {
        // The rows of a page and those of the file are in one order, so one that is in both is found at once.
        let mut held = of_file.of(page.id).iter().filter(|kept| kept.ties() && !work.flat).peekable();
        let ties = work.kept_glue.of(page.id).iter().filter(|kept| kept.ties());
        let rows = ties.filter(|kept| held.next_if(|was| was.same(kept)).is_none()).count();
        if rows > 0 {
            out.push(if work.flat { SaveNote::GlueLeftOut { page: at, rows } } else { SaveNote::GlueByData { page: at, rows } });
        }
    }
    out
}

/// The lines of `page` that are glued by an element of the file when they are written, by `ID`, each with what the element glues its begin and its end to: an end that is glued to a guide, by a side or
/// to a shape the page does not hold is written as its cells have it, and so is one whose row names neither a part nor a cell, for its own formula says what it is glued to. The steps are the shapes and
/// the rows looked at.
pub fn glued_ends(page: &Page) -> (HashMap<u32, [Option<EndGlue>; 2]>, u64) {
    let mut out: HashMap<u32, [Option<EndGlue>; 2]> = HashMap::new();
    if page.connects.is_empty() {
        return (out, 0);
    }
    let mut steps = page.connects.len() as u64;
    let on_page = OnPage::of(page, &mut steps);
    for row in &page.connects {
        if let Some((begin, said)) = said_from(row, Role::Line, &on_page) {
            let end = &mut out.entry(row.from_sheet).or_default()[usize::from(!begin)];
            // An element says one place for an end: the first.
            if end.is_none() && (row.to_part.is_some() || named_cell(row).is_some()) {
                *end = Some(EndGlue::of(&said));
            }
        }
    }
    (out, steps)
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/odg/src/ext/connects/tests.rs"]
mod tests;
