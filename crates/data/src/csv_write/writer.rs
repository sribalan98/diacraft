//! A writer of delimited text that holds the file in memory, one record at a time, and never past its byte cap.

use std::borrow::Cow;

use super::{Separator, Written};
use crate::{Error, MAX_COLUMNS};

/// The most characters a field keeps: the most a cell of a spreadsheet holds.
pub const MAX_FIELD_CHARS: usize = 32_767;

/// The byte order mark that begins a file, so that a spreadsheet opens it as UTF-8 in any locale.
pub const BYTE_ORDER_MARK: [u8; 3] = [0xEF, 0xBB, 0xBF];

/// The mark that closes a field cut at [`MAX_FIELD_CHARS`].
pub const ELLIPSIS: char = '\u{2026}';

/// A writer of delimited text that holds the file in memory, one record at a time, and never past its byte cap.
#[derive(Debug)]
pub struct Writer {
    pub(crate) out: Vec<u8>,
    separator: Separator,
    cap: usize,
    width: Option<usize>,
    records: usize,
    guarded: usize,
    cut: usize,
}

/// One field as it is written, before the quotes that enclose it.
struct Made {
    text: String,
    guarded: bool,
    cut: bool,
}

impl Writer {
    /// A writer with only the byte order mark written. `cap` is the most bytes the file may have; a cap too small for the mark is [`Error::Limit`].
    pub fn new(separator: Separator, cap: usize) -> Result<Writer, Error> {
        if cap < BYTE_ORDER_MARK.len() {
            return Err(Error::Limit("file bytes"));
        }
        Ok(Writer { out: BYTE_ORDER_MARK.to_vec(), separator, cap, width: None, records: 0, guarded: 0, cut: 0 })
    }

    /// The records written so far, the header included.
    pub fn records(&self) -> usize {
        self.records
    }

    /// Writes one record (the first is the header). A record of another width than the first, or of more than [`MAX_COLUMNS`] fields, is [`Error::Invalid`]
    /// or [`Error::Limit`]; one that would take the file past the cap is [`Error::Limit`] (`file bytes`). **A record that is refused changes nothing.**
    pub fn record<S: AsRef<str>>(&mut self, fields: &[S]) -> Result<(), Error> {
        if fields.is_empty() {
            return Err(Error::Invalid("a record has no fields"));
        }
        if fields.len() > MAX_COLUMNS {
            return Err(Error::Limit("columns"));
        }
        if self.width.is_some_and(|w| w != fields.len()) {
            return Err(Error::Invalid("a record has another number of fields than the header"));
        }
        let (start, guarded, cut) = (self.out.len(), self.guarded, self.cut);
        let written = self.fields_of(fields);
        if written.is_err() {
            self.out.truncate(start);
            self.guarded = guarded;
            self.cut = cut;
            return written;
        }
        self.width = Some(fields.len());
        self.records = self.records.saturating_add(1);
        Ok(())
    }

    fn fields_of<S: AsRef<str>>(&mut self, fields: &[S]) -> Result<(), Error> {
        let separator = self.separator.character();
        for (i, field) in fields.iter().enumerate() {
            if i > 0 {
                self.push_char(separator);
            }
            let made = field_text(field.as_ref());
            self.guarded = self.guarded.saturating_add(usize::from(made.guarded));
            self.cut = self.cut.saturating_add(usize::from(made.cut));
            if fields.len() == 1 && made.text.is_empty() {
                // The reader skips a line with nothing on it, so a record's only field is written as two quotes when empty, to read back.
                self.out.extend_from_slice(b"\"\"");
            } else {
                self.push_field(&made.text, separator);
            }
            self.within_cap()?;
        }
        self.out.extend_from_slice(b"\r\n");
        self.within_cap()
    }

    fn within_cap(&self) -> Result<(), Error> {
        if self.out.len() > self.cap { Err(Error::Limit("file bytes")) } else { Ok(()) }
    }

    fn push_char(&mut self, c: char) {
        let mut buf = [0_u8; 4];
        self.out.extend_from_slice(c.encode_utf8(&mut buf).as_bytes());
    }

    fn push_field(&mut self, text: &str, separator: char) {
        if !needs_quotes(text, separator) {
            self.out.extend_from_slice(text.as_bytes());
            return;
        }
        self.out.push(b'"');
        for c in text.chars() {
            if c == '"' {
                self.out.push(b'"');
            }
            self.push_char(c);
        }
        self.out.push(b'"');
    }

    /// The file and its counts.
    pub fn finish(self) -> Written {
        Written { bytes: self.out, records: self.records, guarded: self.guarded, cut: self.cut }
    }
}

/// `raw` with a NUL made a blank (this crate's reader cannot read a NUL back), the guard's quote in front when a spreadsheet would run it, and at
/// most [`MAX_FIELD_CHARS`] characters.
fn field_text(raw: &str) -> Made {
    let raw: Cow<'_, str> = if raw.contains('\0') { Cow::Owned(raw.replace('\0', " ")) } else { Cow::Borrowed(raw) };
    let guarded = would_run(&raw);
    let mut text = String::new();
    if guarded {
        text.push('\'');
    }
    let room = MAX_FIELD_CHARS.saturating_sub(text.chars().count());
    let mut chars = raw.chars();
    text.extend(chars.by_ref().take(room));
    let cut = chars.next().is_some();
    if cut {
        // The last kept character gives way to the ellipsis, so the field is exactly the cap.
        text.pop();
        text.push(ELLIPSIS);
    }
    Made { text, guarded, cut }
}

/// Whether a spreadsheet may read `text` as a formula: it begins with a tab, a CR or an LF, or its first character after any blanks is one of the
/// characters that start a formula and what follows is not a plain number.
pub(super) fn would_run(text: &str) -> bool {
    if text.starts_with(['\t', '\r', '\n']) {
        return true;
    }
    let rest = text.trim_start_matches(char::is_whitespace);
    matches!(rest.chars().next(), Some('=' | '+' | '-' | '@' | '\u{ff1d}' | '\u{ff0b}' | '\u{ff0d}' | '\u{ff20}')) && !is_plain_number(rest)
}

/// Whether `text` as a whole is an optional sign, digits with at most one decimal point (digits on at least one side of it), and an optional exponent.
pub(super) fn is_plain_number(text: &str) -> bool {
    let bytes = text.as_bytes();
    let mut at = usize::from(matches!(bytes.first(), Some(b'+' | b'-')));
    let whole = digits_from(bytes, at);
    at = at.saturating_add(whole);
    let mut fraction = 0;
    if bytes.get(at) == Some(&b'.') {
        at = at.saturating_add(1);
        fraction = digits_from(bytes, at);
        at = at.saturating_add(fraction);
    }
    if whole == 0 && fraction == 0 {
        return false;
    }
    if matches!(bytes.get(at), Some(b'e' | b'E')) {
        at = at.saturating_add(1);
        at = at.saturating_add(usize::from(matches!(bytes.get(at), Some(b'+' | b'-'))));
        let exponent = digits_from(bytes, at);
        if exponent == 0 {
            return false;
        }
        at = at.saturating_add(exponent);
    }
    at == bytes.len()
}

/// How many ASCII digits `bytes` has in a row from `at`.
fn digits_from(bytes: &[u8], at: usize) -> usize {
    bytes.get(at..).map_or(0, |rest| rest.iter().take_while(|b| b.is_ascii_digit()).count())
}

/// Whether a field must be enclosed in double quotes: it holds the separator, a double quote, a CR or an LF, or begins or ends with a blank.
fn needs_quotes(text: &str, separator: char) -> bool {
    text.chars().any(|c| c == separator || c == '"' || c == '\r' || c == '\n')
        || text.chars().next().is_some_and(char::is_whitespace)
        || text.chars().next_back().is_some_and(char::is_whitespace)
}

#[cfg(kani)]
#[path = "../../../../kani-tests/crates/data/src/csv_write/writer/kani_proofs.rs"]
mod kani_proofs;
