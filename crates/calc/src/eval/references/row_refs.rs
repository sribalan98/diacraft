//! The references to a section's rows in formula text, found and renumbered.
//!
//! A row of the `Connection` section is named in a formula by its number (`Connections.X5`: the row's `IX` plus one, or its place plus one among the rows with
//! names), by no number (`Connections.X`: row 1), by a number in brackets (`Connections.DirX[7]`) or by its name
//! (`Connections.Row_3.X`, matched in any letter case), on the formula's own sheet or after `Sheet.<id>!`. When a command removes a row, or one
//! moves up to close the gap, every such reference has to follow it, and **only the number or the name changes**: [`renumber`] gives the text back character for
//! character everywhere else, as `crates/engine/src/draw/copy/remap.rs` does for `Sheet.<id>!`, and as a program that keeps its formulas must see.
//!
//! The scan reads text as `remap.rs` does, in one pass ([`find`] says what it reads), and charges the caller's budget for every byte it passes over and every
//! byte a renumbering writes; a spent budget and a row number past 4,294,967,295 are errors in words, and a refused renumbering gives no text.

mod row_ref_error;
mod row_target;
mod scan;

pub use row_ref_error::RowRefError;
pub use row_target::RowTarget;
pub use scan::digits_value;

use scan::Scan;

use diacraft_doc::MAX_NAME_BYTES;

/// The spelling of the one section this scanner reads: `Connection` rows are named by `Connections` in a reference (the table).
pub const CONNECTIONS: &str = "Connections";

/// The row a reference names, as the text says it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum RowName {
    /// A number: the row's `IX` plus one, or its place plus one in a section whose rows have names. A number of 0 names no row.
    Number(u32),
    /// A name, as the text spells it (a quoted name without its quotes and with its doubled quotes made one).
    Name(String),
    /// No row at all (`Connections.X`): row 1. [`renumber`] gives a map `Number(1)` for it.
    Default,
}

/// One reference to a row, found in a text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct RowRef {
    /// Where the part of the reference that says the cell and the row is, in bytes: after `Connections.` and up to the end of the reference. `X12` for
    /// `Connections.X12`, `DirX[7]` for `Connections.DirX[7]`, `Row_3.X` for `Connections.Row_3.X`, `X` for a bare `Connections.X`. It is what
    /// [`renumber`] replaces, and only that.
    pub start: usize,
    pub end: usize,
    /// The shape the reference names by `Sheet.<id>!`; `None` for a reference with no qualifier, which names the sheet the formula is on.
    pub sheet: Option<u32>,
    pub row: RowName,
    /// The cell, as the text spells it: `X`, `DirY`.
    pub cell: String,
}

/// How a reference spells its row, which is the form a new row is written in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Form {
    /// `X12`: the cell and the number run together.
    Attached,
    /// `DirX[7]`.
    Bracket,
    /// `X`: no number.
    Bare,
    /// `Row_3.X` or `'Row 3'.X`.
    Named,
}

/// A reference found, and what the renumbering needs of it beyond [`RowRef`].
struct Found {
    reference: RowRef,
    form: Form,
    /// Where a row number that does not fit starts: the reference is then no more than a place for an error.
    overflow: Option<usize>,
}

/// Whether the text holds the section's word in any letter case: one pass of its bytes that allocates nothing, so a caller that holds a great many formulas
/// reads each once before it pays for [`find`] or [`renumber`]. The caller charges the pass (the text's length).
pub fn mentions(text: &str, section: &str) -> bool {
    let word = section.as_bytes();
    !word.is_empty() && text.as_bytes().windows(word.len()).any(|window| window.eq_ignore_ascii_case(word))
}

/// Every reference to a row of `section` in `text`, in the order they stand, whichever sheet they name (`RowRef::sheet`): the ones with no qualifier and those
/// after `Sheet.<id>!`. `section` is its spelling in a reference, `Connections` ([`CONNECTIONS`]), in any letter case; another is refused and costs nothing.
///
/// A string (`"..."`) or a quoted name (`'...'`), a doubled quote inside either being a quote, holds no reference. A reference is a chain of dotted paths
/// joined by `!`, the last the target: one after another qualifier (`Pages[P]!Sheet.5!Connections.X1`), a shape's name, `ThePage!`, `TheDoc!` or a call
/// (`LISTSHEETREF()!`) names another shape or page and is left. The section's word and a row's name match in any letter case, a cell's name exactly.
///
/// Every byte of the text costs one step of `budget`; when it holds fewer, the call stops with [`RowRefError::BudgetSpent`] and `budget` is 0. A row number
/// that does not fit is [`RowRefError::NumberTooLarge`].
pub fn find(text: &str, section: &str, budget: &mut usize) -> Result<Vec<RowRef>, RowRefError> {
    let found = scan(text, section, budget)?;
    if let Some(at) = found.iter().find_map(|f| f.overflow) {
        return Err(RowRefError::NumberTooLarge { at });
    }
    Ok(found.into_iter().map(|f| f.reference).collect())
}

/// The text with each row of `of` that `map` moves given its new number or name, and every other byte as it was; `None` when nothing changes, so a caller keeps
/// the text it has. A reference is of `of` when it names the shape by `Sheet.<id>!`, or has no qualifier and `of.unqualified` holds ([`RowTarget`]); the others
/// are left, however they read.
///
/// `map` is given the row as the text names it (a bare `Connections.X` as `Number(1)`) and answers the row it is to name, or `None` to leave it. A row that it
/// names as it is, in any form (`Number(1)` for `X01`), changes no byte. A row written is in the form the text had: `X5` stays `X<n>`, `DirX[5]` stays `DirX[<n>]`,
/// a name stays `<name>.X` and is quoted when it is no plain word; a number given for a name, or a name for a number, takes the other form. A number of 0 and
/// a name that is empty or longer than the model's names are [`RowRefError::Unwritable`].
///
/// The budget is charged as [`find`] does, and the bytes written are charged too, one step each.
pub fn renumber(
    text: &str,
    section: &str,
    of: RowTarget,
    map: &dyn Fn(&RowName) -> Option<RowName>,
    budget: &mut usize,
) -> Result<Option<String>, RowRefError> {
    let found = scan(text, section, budget)?;
    let mut out = String::new();
    // The text before `copied` is in `out`.
    let mut copied = 0_usize;
    let mut changed = false;
    for f in &found {
        let applies = match f.reference.sheet {
            None => of.unqualified,
            Some(id) => id == of.sheet,
        };
        if !applies {
            continue;
        }
        if let Some(at) = f.overflow {
            return Err(RowRefError::NumberTooLarge { at });
        }
        let current = match &f.reference.row {
            RowName::Default => RowName::Number(1),
            other => other.clone(),
        };
        let new = match map(&current) {
            None => continue,
            Some(RowName::Default) => RowName::Number(1),
            Some(row) => row,
        };
        if new == current {
            continue;
        }
        let tail = spell(f, &new)?;
        spend(budget, tail.len())?;
        let (Some(before), true) = (text.get(copied..f.reference.start), f.reference.start >= copied) else { continue };
        out.push_str(before);
        out.push_str(&tail);
        copied = f.reference.end;
        changed = true;
    }
    if !changed {
        return Ok(None);
    }
    if let Some(rest) = text.get(copied..) {
        out.push_str(rest);
    }
    Ok(Some(out))
}

/// Charges `n` steps: an error, with nothing left, when there are fewer.
fn spend(budget: &mut usize, n: usize) -> Result<(), RowRefError> {
    match budget.checked_sub(n) {
        Some(left) => {
            *budget = left;
            Ok(())
        }
        None => {
            *budget = 0;
            Err(RowRefError::BudgetSpent)
        }
    }
}

/// The text a reference puts in place of its tail (`RowRef::start` to `RowRef::end`) to name `new`.
fn spell(found: &Found, new: &RowName) -> Result<String, RowRefError> {
    let cell = &found.reference.cell;
    match new {
        RowName::Number(0) => Err(RowRefError::Unwritable("row numbers start at 1".to_owned())),
        RowName::Number(n) if found.form == Form::Bracket => Ok(format!("{cell}[{n}]")),
        RowName::Number(n) => Ok(format!("{cell}{n}")),
        RowName::Default => Ok(format!("{cell}1")),
        RowName::Name(name) if name.is_empty() => Err(RowRefError::Unwritable("a row name cannot be empty".to_owned())),
        RowName::Name(name) if name.len() > MAX_NAME_BYTES => Err(RowRefError::Unwritable(format!("a row name is at most {MAX_NAME_BYTES} bytes"))),
        RowName::Name(name) => Ok(format!("{}.{cell}", name_text(name))),
    }
}

/// A row's name as a reference writes it: as it is when every byte is a letter, digit or underscore of ASCII, else in single quotes with a quote doubled.
fn name_text(name: &str) -> String {
    if name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_') { name.to_owned() } else { format!("'{}'", name.replace('\'', "''")) }
}

/// The references of `text` and the work done: see [`find`].
fn scan(text: &str, section: &str, budget: &mut usize) -> Result<Vec<Found>, RowRefError> {
    if !section.eq_ignore_ascii_case(CONNECTIONS) {
        return Err(RowRefError::UnknownSection(section.to_owned()));
    }
    let mut scan = Scan { text, bytes: text.as_bytes(), section, at: 0, last: 0, budget, found: Vec::new() };
    scan.run()?;
    Ok(scan.found)
}
