//! Read delimited text: the records of a CSV, a TSV or a text file with any one delimiter, as rows of cells of the first record's width.

use crate::{Cell, Error, MAX_CELLS, MAX_COLUMNS, MAX_FIELD_CHARS, MAX_ROWS};

/// The most bytes a delimited cell holds: a field of [`MAX_FIELD_CHARS`] four-byte characters, with room for the quotes a writer adds.
const MAX_DELIMITED_CELL_BYTES: usize = 4 * MAX_FIELD_CHARS + 64;

/// A cap of a table's size.
#[derive(Clone, Copy)]
enum Cap {
    Rows,
    Columns,
    Cells,
}

/// The records read so far. Past a cap nothing more is stored and the rest is only counted, so that the refusal says what the file holds.
#[derive(Default)]
struct Records {
    rows: Vec<Vec<Cell>>,
    /// The record being read.
    row: Vec<Cell>,
    /// The records ended.
    ended: usize,
    /// The fields of the first record, of the record being read and of the widest one.
    first: usize,
    width: usize,
    widest: usize,
    /// The cells of the table, with the blanks that fill its shorter records.
    count: usize,
    /// The first cap the table is past.
    past: Option<Cap>,
}

impl Records {
    fn pass(&mut self, cap: Cap) {
        if self.past.is_none() {
            self.past = Some(cap);
            self.rows = Vec::new();
            self.row = Vec::new();
        }
    }

    fn field(&mut self, text: String, quoted: bool) {
        self.width = self.width.saturating_add(1);
        self.count = self.count.saturating_add(1);
        if self.width > MAX_COLUMNS {
            self.pass(Cap::Columns);
        } else if self.count > MAX_CELLS {
            self.pass(Cap::Cells);
        }
        if self.past.is_none() {
            self.row.push(if text.is_empty() && !quoted { Cell::Blank } else { Cell::Text(text.into()) });
        }
    }

    /// Ends the record that starts on `line`. One with fewer fields than the first is filled with blanks; one with more is refused.
    fn end_row(&mut self, line: usize) -> Result<(), Error> {
        if self.ended == MAX_ROWS {
            self.pass(Cap::Rows);
        }
        if self.ended == 0 {
            self.first = self.width;
        } else {
            if self.past.is_none() && self.width > self.first {
                return Err(Error::Fields { line, found: self.width, first: self.first });
            }
            while self.past.is_none() && self.width < self.first {
                self.field(String::new(), false);
            }
            // Past a cap the blanks are counted at once: a first record may be of any width.
            self.count = self.count.saturating_add(self.first.saturating_sub(self.width));
            self.width = self.width.max(self.first);
        }
        self.widest = self.widest.max(self.width);
        self.width = 0;
        self.ended = self.ended.saturating_add(1);
        if self.past.is_none() {
            self.rows.push(std::mem::take(&mut self.row));
        }
        Ok(())
    }

    /// Why the table is refused, if it is past a cap: the first it passed.
    fn refusal(&self) -> Option<Error> {
        let (found, unit, most) = match self.past? {
            Cap::Rows => (self.ended, "rows", MAX_ROWS),
            Cap::Columns => (self.widest, "columns", MAX_COLUMNS),
            Cap::Cells => (self.count, "cells", MAX_CELLS),
        };
        Some(Error::TooMany { found, unit, most })
    }
}

/// The delimiter of a text file nobody chose one for: a comma, unless the first line that holds anything has no comma outside quotes and has a semicolon (then a
/// semicolon) or a tab (then a tab).
pub(crate) fn default_delimiter(text: &str) -> char {
    let (mut comma, mut semicolon, mut tab) = (false, false, false);
    let (mut quoted, mut any) = (false, false);
    for ch in text.chars() {
        match ch {
            '"' => quoted = !quoted,
            '\r' | '\n' if !quoted => {
                if any {
                    break;
                }
                continue;
            }
            ',' if !quoted => comma = true,
            ';' if !quoted => semicolon = true,
            '\t' if !quoted => tab = true,
            _ => {}
        }
        any = true;
    }
    match (comma, semicolon, tab) {
        (false, true, _) => ';',
        (false, false, true) => '\t',
        _ => ',',
    }
}

/// Delimiters and record ends belong to the field inside quotes. A line with nothing on it is skipped. A refusal names the line its record starts on.
pub(crate) fn read(text: &str, delimiter: char) -> Result<Vec<Vec<Cell>>, Error> {
    let mut chars = text.chars().peekable();
    let mut records = Records::default();
    let mut field = String::new();
    let mut quoted = false;
    let mut closed = false;
    // Whether the record being read holds a character: a line with none is no record.
    let mut open = false;
    // The line being read, and the line the record being read starts on.
    let mut line = 1usize;
    let mut start = 1usize;
    while let Some(ch) = chars.next() {
        if ch == '\0' {
            return Err(Error::Line { line: start, problem: "NUL in delimited text" });
        }
        if quoted {
            if ch != '"' {
                // CRLF is one line end: it is counted at its LF.
                if ch == '\n' || (ch == '\r' && chars.peek() != Some(&'\n')) {
                    line += 1;
                }
                push(&mut field, ch)?;
            } else if chars.next_if_eq(&'"').is_some() {
                push(&mut field, '"')?;
            } else {
                quoted = false;
                closed = true;
            }
        } else if ch == '\n' || ch == '\r' {
            if ch == '\r' {
                chars.next_if_eq(&'\n');
            }
            if open {
                records.field(std::mem::take(&mut field), closed);
                records.end_row(start)?;
            }
            (open, closed) = (false, false);
            line += 1;
            start = line;
        } else if ch == delimiter {
            records.field(std::mem::take(&mut field), closed);
            (open, closed) = (true, false);
        } else if closed {
            return Err(Error::Line { line: start, problem: "unexpected text after a closing quote" });
        } else if ch == '"' {
            if !field.is_empty() {
                return Err(Error::Line { line: start, problem: "quote inside an unquoted field" });
            }
            (open, quoted) = (true, true);
        } else {
            push(&mut field, ch)?;
            open = true;
        }
    }
    if quoted {
        return Err(Error::Line { line: start, problem: "unterminated quoted field" });
    }
    if open {
        records.field(field, closed);
        records.end_row(start)?;
    }
    if let Some(refusal) = records.refusal() {
        return Err(refusal);
    }
    if records.rows.is_empty() {
        return Err(Error::Empty);
    }
    Ok(records.rows)
}

fn push(s: &mut String, ch: char) -> Result<(), Error> {
    if s.len() + ch.len_utf8() > MAX_DELIMITED_CELL_BYTES {
        return Err(Error::Limit("cell text bytes"));
    }
    s.push(ch);
    Ok(())
}

#[cfg(kani)]
#[path = "../../../kani-tests/crates/data/src/delimited/kani_proofs.rs"]
mod kani_proofs;
