//! Alt text of a shape, a page and a master: the title and the description a screen reader speaks in place of the picture.
//!
//! The texts are the `Value` cells of the `User` rows `visAltText` and `visAltDescription`, and a read is [`diacraft_doc::alt_text::read`]: the
//! sheet's own row, else its master shape's. A master's texts are those of its master shape, and its page sheet is not read.
//!
//! A write follows `docs/commands/review.md`, "Alt text and the accessibility check":
//! the sheet's own row only, clearing is the empty string and never a deleted row, a guarded cell is refused,
//! and a text is at most [`MAX_TEXT_CHARS`] characters, kept character for character. A call checks every text before it writes anything, and writes
//! the rows in one batch, all or nothing.

use diacraft_doc::alt_text::{self, AltText, Where};
use diacraft_doc::{
    Cell, CellAddr, CellEdit, CellWrite, Document, FormulaSlot, Lookup, Owner, Resolver, ShapeRef, SheetRef, Value, WriteOrigin, WriteOutcome,
};

use crate::draw::remap::shown_formula;
use crate::draw::{Problem, require_page, require_shape};

/// The most characters one text is given with, and the most a read answers whole.
pub const MAX_TEXT_CHARS: usize = 32_768;
/// The most shape ids a refusal of a master with several shapes names.
const MAX_NAMED: usize = 8;

/// What a call works on.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Target {
    /// A shape of a page, by its `ID`: a group, a member of a group, an instance.
    Shape { page: u32, id: u32 },
    /// A page.
    Page(u32),
    /// A master, and one of its shapes (the master's one top-level shape when `None`).
    Master { id: u32, shape: Option<u32> },
}

/// The sheet a target is, checked: the sheet and, for a sheet on a page, the page (what a recalculation after a write works on).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Located {
    pub sheet: SheetRef,
    pub page: Option<u32>,
    /// The `ID` of the shape the texts are the row of, for a shape and a master.
    pub shape: Option<u32>,
}

/// One text, as an answer holds it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Part {
    /// The text, cut at [`MAX_TEXT_CHARS`] characters.
    pub text: String,
    /// How many characters the whole text has.
    pub length: usize,
    pub from: Where,
    /// The formula the cell holds when it is not a string constant.
    pub formula: Option<String>,
    /// A `GUARD` protects the cell.
    pub protected: bool,
}

/// The title and the description of a sheet as an answer holds them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Read {
    pub title: Part,
    pub description: Part,
    /// Whether the sheet has alt text.
    pub has_alt_text: bool,
}

impl Part {
    /// The text of the row `row` of `sheet`, its formula shown as a sheet shows it: one of the master names the shapes of the page.
    fn on(res: &Resolver<'_>, sheet: &SheetRef, row: &str, text: &alt_text::Text<'_>) -> Part {
        let shown = text.formula.and_then(|_| shown_formula(res, &res.resolve(sheet, &alt_text::value_addr(row))?));
        Part::of(&alt_text::Text { formula: shown.as_deref().or(text.formula), ..*text })
    }

    fn of(text: &alt_text::Text<'_>) -> Part {
        let end = text.text.char_indices().nth(MAX_TEXT_CHARS).map_or(text.text.len(), |(at, _)| at);
        let whole = text.text.get(..end).unwrap_or_default();
        let length = if end == text.text.len() { whole.chars().count() } else { text.text.chars().count() };
        Part {
            text: whole.to_owned(),
            length,
            from: text.from,
            formula: text.formula.map(|f| f.chars().take(MAX_TEXT_CHARS).collect()),
            protected: text.guarded,
        }
    }
}

/// The ids of a master's top-level shapes that are not deleted, in order.
fn live_top_level(doc: &Document, master: u32) -> Vec<u32> {
    doc.master(master).map(|m| m.shapes.iter().filter(|s| !s.del).map(|s| s.id).collect()).unwrap_or_default()
}

/// The sheet `target` names, which must be there ([`Target::Master`]).
pub fn locate(doc: &Document, target: &Target) -> Result<Located, Problem> {
    match target {
        Target::Shape { page, id } => {
            let at = require_shape(doc, *page, *id)?;
            Ok(Located { sheet: SheetRef::Shape(at), page: Some(*page), shape: Some(*id) })
        }
        Target::Page(page) => {
            require_page(doc, *page)?;
            Ok(Located { sheet: SheetRef::Page(*page), page: Some(*page), shape: None })
        }
        Target::Master { id, shape } => {
            if doc.master(*id).is_none() {
                return Err(Problem::bad(format!("there is no master {id}")));
            }
            let shape_id = match shape {
                Some(shape_id) => *shape_id,
                None => match live_top_level(doc, *id).as_slice() {
                    [only] => *only,
                    [] => return Err(Problem::bad(format!("master {id} has no shape to carry alt text"))),
                    many => {
                        let named: Vec<String> = many.iter().take(MAX_NAMED).map(u32::to_string).collect();
                        let more = many.len().saturating_sub(MAX_NAMED);
                        return Err(Problem::bad(format!(
                            "master {id} has {} top-level shapes (ids {}{}): give `shape`, the id of the one that carries the alt text",
                            many.len(),
                            named.join(", "),
                            if more > 0 { format!(" and {more} more") } else { String::new() }
                        )));
                    }
                },
            };
            let at: ShapeRef =
                doc.find_shape(Owner::Master(*id), shape_id).ok_or_else(|| Problem::bad(format!("master {id} has no shape {shape_id}")))?;
            Ok(Located { sheet: SheetRef::Shape(at), page: None, shape: Some(shape_id) })
        }
    }
}

/// What the sheet has now.
pub fn read(doc: &Document, at: &Located) -> Read {
    let res = Resolver::new(doc);
    let found = alt_text::read(&res, &at.sheet);
    let title = Part::on(&res, &at.sheet, alt_text::TITLE_ROW, &found.title);
    let description = Part::on(&res, &at.sheet, alt_text::DESCRIPTION_ROW, &found.description);
    Read { title, description, has_alt_text: found.has_text() }
}

/// Whether `text` is one a call may give: at most [`MAX_TEXT_CHARS`] characters, and no character XML 1.0 cannot hold.
pub fn check_text(what: &str, text: &str) -> Result<(), Problem> {
    if text.chars().take(MAX_TEXT_CHARS + 1).count() > MAX_TEXT_CHARS {
        return Err(Problem::bad(format!("the {what} must be at most {MAX_TEXT_CHARS} characters")));
    }
    if text.chars().any(|c| (c < ' ' && !matches!(c, '\t' | '\n' | '\r')) || matches!(c, '\u{fffe}' | '\u{ffff}')) {
        return Err(Problem::bad(format!("the {what} must not hold control characters other than tab, line feed and carriage return")));
    }
    Ok(())
}

/// The cell `name` of the row `row` of the sheet's own `User` section, if the sheet has one of its own.
fn own_cell<'a>(res: &Resolver<'a>, sheet: &SheetRef, row: &str, name: &str) -> Option<&'a Cell> {
    let local = res.sheet(sheet)?;
    let addr = CellAddr::in_row(alt_text::SECTION, None, diacraft_doc::RowKey::name(row), name);
    match res.lookup(local, &addr) {
        Lookup::Found(cell) => Some(cell),
        Lookup::Missing | Lookup::Deleted => None,
    }
}

/// Whether a cell is already a string constant of exactly this text: nothing to write.
fn already(cell: &Cell, text: &str) -> bool {
    matches!(cell.formula, FormulaSlot::Absent) && cell.error.is_none() && cell.value.as_ref().is_some_and(|v| v.text() == text)
}

/// The writes that set one text of the sheet, or none when there is nothing to change, or why the text may not be set.
fn writes_for(
    res: &Resolver<'_>,
    sheet: &SheetRef,
    row: &str,
    what: &str,
    now: &alt_text::Text<'_>,
    text: &str,
    out: &mut Vec<(SheetRef, CellWrite)>,
) -> Result<(), Problem> {
    let own = own_cell(res, sheet, row, alt_text::VALUE_CELL);
    match own {
        Some(cell) if already(cell, text) => return Ok(()),
        // Clearing what is not there: no row is made to hold an empty text.
        None if text.is_empty() && now.text.is_empty() => return Ok(()),
        _ => {}
    }
    if now.guarded {
        return Err(Problem::failed(format!("the {what} is protected by GUARD and cannot be changed here")));
    }
    // The cell the sheet keeps: its own, as a constant string, with its other attributes; or a new one.
    let mut cell = own.cloned().unwrap_or_default();
    cell.formula = FormulaSlot::Absent;
    cell.value = Some(Value::from_text(text));
    cell.error = None;
    cell.unit = Some(std::sync::Arc::from(alt_text::STRING_UNIT));
    let write = |addr: CellAddr, cell: Cell| (sheet.clone(), CellWrite { addr, edit: CellEdit::Cell(cell), origin: WriteOrigin::Drawing });
    out.push(write(alt_text::value_addr(row), cell));
    // A row made for the text holds an empty prompt beside it.
    if own_cell(res, sheet, row, alt_text::PROMPT_CELL).is_none() {
        let prompt = CellAddr::in_row(alt_text::SECTION, None, diacraft_doc::RowKey::name(row), alt_text::PROMPT_CELL);
        out.push(write(prompt, Cell::constant(Value::from_text(""))));
    }
    Ok(())
}

/// Sets the title and the description given of the sheet: → whether anything changed. All or nothing: a text a call may not give, a cell a `GUARD` protects and a write the model refuses
/// change nothing.
pub fn apply(doc: &mut Document, at: &Located, title: Option<&str>, description: Option<&str>) -> Result<bool, Problem> {
    if let Some(text) = title {
        check_text("title", text)?;
    }
    if let Some(text) = description {
        check_text("description", text)?;
    }
    let mut writes: Vec<(SheetRef, CellWrite)> = Vec::new();
    {
        let res = Resolver::new(doc);
        let now: AltText<'_> = alt_text::read(&res, &at.sheet);
        if let Some(text) = title {
            writes_for(&res, &at.sheet, alt_text::TITLE_ROW, "title", &now.title, text, &mut writes)?;
        }
        if let Some(text) = description {
            writes_for(&res, &at.sheet, alt_text::DESCRIPTION_ROW, "description", &now.description, text, &mut writes)?;
        }
    }
    if writes.is_empty() {
        return Ok(false);
    }
    let touched: Vec<(SheetRef, CellAddr)> =
        writes.iter().filter(|(_, w)| w.addr.cell.as_str() == alt_text::VALUE_CELL).map(|(s, w)| (s.clone(), w.addr.clone())).collect();
    let outcomes = doc.write_batch(writes).map_err(Problem::from)?;
    if outcomes.contains(&WriteOutcome::KeptGuarded) {
        return Err(Problem::failed("the cell is protected by GUARD and cannot be changed here"));
    }
    if let Some(page) = at.page {
        crate::draw::settle::settle_cells(doc, page, touched)?;
    }
    Ok(true)
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/accessibility/alt_text/tests.rs"]
mod tests;
