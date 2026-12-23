//! One bounded scan of a page for a report (`docs/commands/file.md`, "Shape reports"). The walk ([`walk_page`]) is shared by the
//! run and by the export to a file (`export.rs`), which differ in what they keep of a match: the nine reports a row for each shape
//! of their class, the four process lists in the order of their Displayed Text ([`matches_by_text`]), and Inventory a row for
//! each name of a master (`inventory.rs`).
//!
//! The walk is the one the page's other readers make (`draw/place/scan.rs`): depth first in document order, a group before its members, no deeper than the
//! model allows. It reads **at most [`MAX_REPORT_SHAPES`] shapes** (top-level shapes and members together) and keeps **at most [`MAX_REPORT_ROWS`]
//! rows** (a process list the first ones by Displayed Text); past either it stops, reports what it has, says so in its notes, and never walks on. A
//! shape that is a report's own table (`User.DiaCraftReport`) is passed over with its members, so a second run does not report the first one's table.
//! **A cell is plain text** ([`plain`]), cut at [`MAX_CELL_CHARS`] characters with an ellipsis.

use std::sync::Arc;

use diacraft_doc::{CellAddr, Document, MAX_SHAPE_DEPTH, Owner, RowKey, Shape, ShapeList, ShapeRef, SheetRef, TextPart};

use super::defs::{Column, Match, Report, Rows, Section, Source};
use super::inventory::{self, Tally};
use crate::draw::shapedata::{Field, read_at};
use crate::draw::worked::Worked;
use crate::draw::{Problem, Reader};

/// The most shapes a scan reads, top-level shapes and members together.
pub const MAX_REPORT_SHAPES: usize = 20_000;
/// The most rows a report keeps.
pub const MAX_REPORT_ROWS: usize = 500;
/// The most columns a definition holds.
pub const MAX_REPORT_COLUMNS: usize = 16;
/// The most characters a cell keeps.
pub const MAX_CELL_CHARS: usize = 160;
/// The `User` row that marks a report's table, holding the id of its report.
pub const REPORT_ROW: &str = "DiaCraftReport";
/// The `User` row that holds a process component's tag (`V-0`, `E-2`), read where a shape has no text of its own.
const TAG_ROW: &str = "PEComponentTag";

/// What a scan found.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Scanned {
    /// How many shapes matched, the ones past the row cap counted too.
    pub matched: usize,
    /// The columns the run shows, in order: the report's (`columns_of`).
    pub columns: Vec<Column>,
    /// One row for each match kept, a cell for each column of `columns`, in order (named so that no list of the model is taken for it).
    pub kept: Vec<Vec<String>>,
    /// How many shapes the scan read.
    pub read: usize,
    /// Whether the scan stopped at a cap: the rows are the first ones.
    pub cut: bool,
    /// What the caller is told besides: a cap met, a shape whose data could not be read.
    pub notes: Vec<String>,
}

/// How much of a shape's text a cell reads: a table's cell keeps [`MAX_CELL_CHARS`] characters of it, and a file's cell the most a field of the file may hold
/// (four bytes a character, and a few more so that a longer text is known to be one).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Cells {
    /// A table's cell: plain text cut at [`MAX_CELL_CHARS`] characters.
    Cut,
    /// A file's cell: plain text, whole.
    Whole,
}

/// How a walk of one page ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum End {
    /// Every shape of the page was read.
    Done,
    /// The cap of shapes on one page stopped it.
    PageCap,
    /// The cap of shapes in all stopped it.
    TotalCap,
    /// What took the matches asked to stop.
    Stopped,
}

/// The shapes read so far and the most that may be read, on one page and in all.
#[derive(Clone, Copy, Debug)]
pub(super) struct Reads {
    pub page_cap: usize,
    pub total_cap: usize,
    pub total: usize,
}

impl Cells {
    fn text_bytes(self) -> usize {
        match self {
            Cells::Cut => MAX_CELL_CHARS.saturating_mul(8),
            Cells::Whole => diacraft_data::MAX_FIELD_CHARS.saturating_mul(4).saturating_add(16),
        }
    }

    fn plain(self, raw: &str) -> String {
        match self {
            Cells::Cut => plain(raw),
            Cells::Whole => plain_whole(raw),
        }
    }
}

/// `text` as plain text for a cell: control characters and separators as blanks, the blanks at either end left out, at most [`MAX_CELL_CHARS`]
/// characters (a longer text ends in an ellipsis).
pub fn plain(text: &str) -> String {
    let cleaned: String = text
        .chars()
        .map(|c| if c.is_control() || matches!(c, '\u{2028}' | '\u{2029}' | '\u{fffc}' | '\u{fffe}' | '\u{ffff}') { ' ' } else { c })
        .collect();
    let trimmed = cleaned.trim();
    match trimmed.char_indices().nth(MAX_CELL_CHARS) {
        None => trimmed.to_owned(),
        Some((at, _)) => {
            let kept = trimmed.get(..at).unwrap_or_default();
            let mut out: String = kept.chars().take(MAX_CELL_CHARS.saturating_sub(1)).collect();
            out.push('\u{2026}');
            out
        }
    }
}

/// `text` as plain text for a cell of a file: as [`plain`], and **not cut** (the file's writer cuts a field at the length a spreadsheet's cell holds, and counts it).
pub(crate) fn plain_whole(text: &str) -> String {
    let cleaned: String = text
        .chars()
        .map(|c| if c.is_control() || matches!(c, '\u{2028}' | '\u{2029}' | '\u{fffc}' | '\u{fffe}' | '\u{ffff}') { ' ' } else { c })
        .collect();
    cleaned.trim().to_owned()
}

/// The text of the `Value` cell of the row `row` of `section` (`Property` or `User`) of the shape at `at`, saved or worked out; `None` for a row the
/// shape does not have, its master's included.
fn row_value(worked: &Worked<'_>, at: &ShapeRef, section: &str, row: &str) -> Option<String> {
    let sheet = SheetRef::Shape(at.clone());
    let addr = CellAddr::in_row(section, None, RowKey::Name(Arc::from(row)), "Value");
    let found = worked.resolver().resolve(&sheet, &addr)?;
    worked.text_of(&sheet, &addr, &found)
}

/// Whether the shape at `at` passes one of the report's tests.
fn passes(worked: &Worked<'_>, at: &ShapeRef, filter: &[Match]) -> bool {
    filter.iter().any(|test| {
        let section = match test.section {
            Section::Prop => "Property",
            Section::User => "User",
        };
        row_value(worked, at, section, test.row).is_some_and(|v| test.values.iter().any(|want| v.trim().eq_ignore_ascii_case(want)))
    })
}

/// Whether the shape at `at` is a report's own table.
fn is_table(worked: &Worked<'_>, at: &ShapeRef) -> bool {
    let sheet = SheetRef::Shape(at.clone());
    let addr = CellAddr::in_row("User", None, RowKey::Name(Arc::from(REPORT_ROW)), "Value");
    // A resolver answers for a row a shape lacks too, with no cell: the mark is a row whose cell is there, the shape's own or its master's.
    worked.resolver().resolve(&sheet, &addr).is_some_and(|found| found.value.cell.is_some())
}

/// The text the shape at `at` shows, its fields' results in place, read until it holds more than `most` bytes (a text of a megabyte is not copied whole to be cut).
fn shown_text(worked: &Worked<'_>, at: &ShapeRef, most: usize) -> String {
    let mut out = String::new();
    for part in crate::draw::shown_parts_with(worked.resolver(), at).iter() {
        match part {
            TextPart::Chars(s) => out.push_str(s),
            TextPart::Fld { text, .. } => out.push_str(text),
            _ => {}
        }
        if out.len() > most {
            break;
        }
    }
    out
}

/// The shown value of the Shape Data row `row` of `fields`; empty for a row the shape lacks or holds hidden (`even_hidden` reads it all the same).
fn shown_field(fields: &[Field], row: &str, even_hidden: bool) -> String {
    fields.iter().find(|f| f.row.eq_ignore_ascii_case(row)).filter(|f| even_hidden || !f.invisible).map(|f| f.shown.clone()).unwrap_or_default()
}

/// The component tag of the shape at `at`, or nothing for a shape with none and for a tag equal to `unnumbered`.
fn tag_at(worked: &Worked<'_>, at: &ShapeRef, unnumbered: Option<&str>) -> String {
    let tag = row_value(worked, at, "User", TAG_ROW).unwrap_or_default();
    if unnumbered.is_some_and(|none| tag.trim() == none) { String::new() } else { tag }
}

/// The cell of `column` for the shape at `at`, whose Shape Data rows are `fields`.
pub(super) fn cell(worked: &Worked<'_>, at: &ShapeRef, fields: &[Field], column: &Column, cells: Cells) -> String {
    let raw = match column.source {
        Source::Text => shown_text(worked, at, cells.text_bytes()),
        Source::TextOrTag { unnumbered } => {
            let own = shown_text(worked, at, cells.text_bytes());
            if cells.plain(&own).is_empty() { tag_at(worked, at, unnumbered) } else { own }
        }
        Source::Prop(row) => shown_field(fields, row, column.even_hidden),
        Source::One => "1".to_owned(),
        // A row of one shape has no count, nor a kind of its own: the columns of a report that counts by master (`inventory.rs`).
        Source::MasterName | Source::Quantity => String::new(),
    };
    cells.plain(&raw)
}

/// The columns a run of `report` shows: the definition's, at most [`MAX_REPORT_COLUMNS`]. The one place they are read, for a run and for a file.
pub(super) fn columns_of(report: &Report) -> Vec<Column> {
    report.columns.iter().take(MAX_REPORT_COLUMNS).copied().collect()
}

/// Whether the walk gives the shape at `at` to the report: for the nine a shape that passes one of the report's tests, for Inventory every shape, which
/// the tally judges ([`Tally::add`]) by its master and, for a connector, by its cells.
fn picks(worked: &Worked<'_>, at: &ShapeRef, report: &Report) -> bool {
    match report.rows {
        Rows::EachShape | Rows::EachShapeByText => passes(worked, at, report.filter),
        Rows::ByMaster => true,
    }
}

/// Walks page `page`, whose top-level shapes are `top`, depth first in document order, a group before its members, and gives each shape the
/// report picks ([`picks`]) to `found`, with where it is, which answers whether to go on. A report's own table is passed over with its members.
pub(super) fn walk_page(
    worked: &Worked<'_>,
    page: u32,
    top: &ShapeList,
    report: &Report,
    reads: &mut Reads,
    mut found: impl FnMut(&ShapeRef, &Shape) -> bool,
) -> End {
    let mut read_here = 0_usize;
    let mut stack: Vec<(&ShapeList, usize)> = vec![(top, 0)];
    let mut path: Vec<u32> = Vec::new();
    while let Some(frame) = stack.last_mut() {
        let (list, at) = *frame;
        let Some(shape) = list.get(at) else {
            stack.pop();
            continue;
        };
        frame.1 = at.saturating_add(1);
        // A deleted-member marker is no shape of the page, and a report lists none.
        if shape.del {
            continue;
        }
        if read_here >= reads.page_cap {
            return End::PageCap;
        }
        if reads.total >= reads.total_cap {
            return End::TotalCap;
        }
        read_here = read_here.saturating_add(1);
        reads.total = reads.total.saturating_add(1);
        let depth = stack.len();
        path.truncate(depth.saturating_sub(1));
        path.push(u32::try_from(at).unwrap_or(u32::MAX));
        let here = ShapeRef { owner: Owner::Page(page), path: path.clone() };
        // A report's own table is not read, nor its members.
        if is_table(worked, &here) {
            continue;
        }
        if picks(worked, &here, report) && !found(&here, shape) {
            return End::Stopped;
        }
        if depth < MAX_SHAPE_DEPTH && !shape.children.is_empty() {
            stack.push((&shape.children, 0));
        }
    }
    End::Done
}

/// The Shape Data rows of the shape at `at`, or none when they cannot be read (`unread` counts those).
pub(super) fn fields_at(doc: &Document, at: &ShapeRef, unread: &mut usize) -> Vec<Field> {
    match read_at(doc, at) {
        Ok(listed) => listed.fields,
        Err(_) => {
            *unread = unread.saturating_add(1);
            Vec::new()
        }
    }
}

/// The matches of a report of [`Rows::EachShapeByText`] on one page, in the order of names of their Displayed Text, and how the walk ended;
/// rows of one Displayed Text keep the order of the walk. Only the Displayed Text and the place of each match are held, at most one pair for each
/// shape the walk may read. The first column of such a report reads no Shape Data. The table and the file both take their order from here.
pub(super) fn matches_by_text(worked: &Worked<'_>, page: u32, top: &ShapeList, report: &Report, reads: &mut Reads) -> (Vec<ShapeRef>, End) {
    let first = report.columns.first();
    let mut matches: Vec<(String, ShapeRef)> = Vec::new();
    let end = walk_page(worked, page, top, report, reads, |here, _| {
        let text = first.map(|column| cell(worked, here, &[], column, Cells::Cut)).unwrap_or_default();
        matches.push((text, here.clone()));
        true
    });
    matches.sort_by(|a, b| inventory::name_order(&a.0, &b.0));
    (matches.into_iter().map(|(_, here)| here).collect(), end)
}

/// The note for shapes whose Shape Data could not be read whole.
pub(super) fn unread_note(unread: usize) -> String {
    format!("The Shape Data of {unread} shapes could not be read whole, and their cells are empty.")
}

/// Reads page `page` of `doc` for `report`.
pub fn scan(doc: &Document, page: u32, report: &Report) -> Result<Scanned, Problem> {
    let top = &doc.page(page).ok_or_else(|| Problem::bad(format!("there is no page {page}")))?.shapes;
    let reader = Reader::new(doc);
    let mut out = Scanned::default();
    let mut reads = Reads { page_cap: MAX_REPORT_SHAPES, total_cap: MAX_REPORT_SHAPES, total: 0 };
    let (end, unread) = match report.rows {
        Rows::EachShape => each_shape(doc, reader.worked(), page, top, report, &mut reads, &mut out),
        Rows::EachShapeByText => by_text(doc, reader.worked(), page, top, report, &mut reads, &mut out),
        Rows::ByMaster => (by_master(&reader, page, top, report, &mut reads, &mut out), 0),
    };
    out.read = reads.total;
    if matches!(end, End::PageCap | End::TotalCap) {
        out.cut = true;
        out.notes.push(format!("The page holds more than {MAX_REPORT_SHAPES} shapes: the report read the first {MAX_REPORT_SHAPES}."));
    }
    if unread > 0 {
        out.notes.push(unread_note(unread));
    }
    Ok(out)
}

/// The row of a table for the shape at `at`, its cells cut; `unread` counts a shape whose Shape Data could not be read.
fn row_at(doc: &Document, worked: &Worked<'_>, at: &ShapeRef, columns: &[Column], unread: &mut usize) -> Vec<String> {
    let fields = fields_at(doc, at, unread);
    columns.iter().map(|c| cell(worked, at, &fields, c, Cells::Cut)).collect()
}

/// The note of a run that keeps fewer rows than there are matches.
fn rows_note() -> String {
    format!("More than {MAX_REPORT_ROWS} shapes match: the report keeps the first {MAX_REPORT_ROWS}.")
}

/// The scan of one of the process lists: a row for each shape of the report's class in the order of [`matches_by_text`], the first [`MAX_REPORT_ROWS`]
/// of that order kept. → how the walk ended, and how many of the kept shapes' Shape Data could not be read.
fn by_text(doc: &Document, worked: &Worked<'_>, page: u32, top: &ShapeList, report: &Report, reads: &mut Reads, out: &mut Scanned) -> (End, usize) {
    let mut unread = 0_usize;
    let all = columns_of(report);
    let (matches, end) = matches_by_text(worked, page, top, report, reads);
    out.matched = matches.len();
    if matches.len() > MAX_REPORT_ROWS {
        out.cut = true;
        out.notes.push(rows_note());
    }
    out.kept = matches.iter().take(MAX_REPORT_ROWS).map(|here| row_at(doc, worked, here, &all, &mut unread)).collect();
    out.columns = all;
    (end, unread)
}

/// The scan of one of the floor plan's five: a row for each shape of the report's class, the first [`MAX_REPORT_ROWS`] kept. → how the walk ended, and
/// how many shapes' Shape Data could not be read.
fn each_shape(
    doc: &Document,
    worked: &Worked<'_>,
    page: u32,
    top: &ShapeList,
    report: &Report,
    reads: &mut Reads,
    out: &mut Scanned,
) -> (End, usize) {
    let mut unread = 0_usize;
    let all = columns_of(report);
    let end = walk_page(worked, page, top, report, reads, |here, _| {
        out.matched = out.matched.saturating_add(1);
        if out.kept.len() < MAX_REPORT_ROWS {
            out.kept.push(row_at(doc, worked, here, &all, &mut unread));
        } else if !out.cut {
            out.cut = true;
            out.notes.push(rows_note());
        }
        true
    });
    out.columns = all;
    (end, unread)
}

/// The scan of Inventory: the shapes counted by kind, a row `[Master Name, Quantity]` for each kind in name order, the first
/// [`MAX_REPORT_ROWS`] kept; `matched` is the shapes counted, the sum of the quantities. A name is cut at [`MAX_CELL_CHARS`] as any cell of a table.
fn by_master(reader: &Reader<'_>, page: u32, top: &ShapeList, report: &Report, reads: &mut Reads, out: &mut Scanned) -> End {
    let mut tally = Tally::default();
    let end = walk_page(reader.worked(), page, top, report, reads, |here, shape| {
        tally.add(reader, here, shape);
        true
    });
    out.matched = tally.counted();
    out.columns = columns_of(report);
    let kinds = tally.rows(reader.doc());
    if kinds.len() > MAX_REPORT_ROWS {
        out.cut = true;
        out.notes.push(inventory::kinds_note(MAX_REPORT_ROWS));
    }
    out.kept = kinds.iter().take(MAX_REPORT_ROWS).map(|(name, n)| vec![plain(name), n.to_string()]).collect();
    end
}

/// The words a run that matches nothing answers, when the scan read `read` shapes.
pub(crate) fn nothing_matched(report: &Report, read: usize) -> String {
    inventory::with_what_it_counts(report, read, format!("No shape on the page matches the report \"{}\", so nothing was placed.", report.name))
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/solutions/report/scan/tests.rs"]
mod tests;
