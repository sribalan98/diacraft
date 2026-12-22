//! Read delimited text: the records of a CSV, a TSV or a text file with any one delimiter, as rows of cells of the first record's width.

use crate::{Cell, Error, MAX_CELLS, MAX_COLUMNS, MAX_FIELD_CHARS, MAX_ROWS};

/// The most bytes a delimited cell holds: a field of [`MAX_FIELD_CHARS`] four-byte characters, with room for the quotes a writer adds.
const MAX_DELIMITED_CELL_BYTES: usize = 4 * MAX_FIELD_CHARS + 64;

#[derive(Default)]
struct Records {
    rows: Vec<Vec<Cell>>,
    row: Vec<Cell>,
    count: usize,
}

impl Records {
    fn field(&mut self, text: String, quoted: bool) -> Result<(), Error> {
        if self.row.len() == MAX_COLUMNS {
            return Err(Error::Limit("columns"));
        }
        if self.count == MAX_CELLS {
            return Err(Error::Limit("cells"));
        }
        self.row.push(if text.is_empty() && !quoted { Cell::Blank } else { Cell::Text(text.into()) });
        self.count += 1;
        Ok(())
    }

    /// Ends the record that starts on `line`. One with fewer fields than the first is filled with blanks; one with more is refused.
    fn end_row(&mut self, line: usize) -> Result<(), Error> {
        if self.rows.len() == MAX_ROWS {
            return Err(Error::Limit("rows"));
        }
        if let Some(first) = self.rows.first().map(Vec::len) {
            let found = self.row.len();
            if found > first {
                return Err(Error::Fields { line, found, first });
            }
            while self.row.len() < first {
                self.field(String::new(), false)?;
            }
        }
        self.rows.push(std::mem::take(&mut self.row));
        Ok(())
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
                records.field(std::mem::take(&mut field), closed)?;
                records.end_row(start)?;
            }
            (open, closed) = (false, false);
            line += 1;
            start = line;
        } else if ch == delimiter {
            records.field(std::mem::take(&mut field), closed)?;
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
        records.field(field, closed)?;
        records.end_row(start)?;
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
