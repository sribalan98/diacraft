//! A reader of test vectors in TSV: a header row, `#` comment lines, tab-separated cells and `\t`, `\n`, `\0` and `\\` escapes.

use std::fmt::Display;
use std::sync::Arc;

/// One data row of a test vector table.
#[derive(Clone, Debug)]
pub struct Row {
    columns: Arc<[String]>,
    cells: Vec<String>,
    line: usize,
}

impl Row {
    /// The cell of `column`, with escapes decoded. Panics naming the row's line when the header has no such column.
    pub fn get(&self, column: &str) -> &str {
        let at = self
            .columns
            .iter()
            .position(|name| name == column)
            .unwrap_or_else(|| fail(Some(self.line), format_args!("no column {column:?} in the header {:?}", self.columns)));
        self.cells.get(at).map_or_else(|| fail(Some(self.line), format_args!("no cell for column {column:?}")), String::as_str)
    }

    /// The cell of the `id` column, by which a test says which row failed. Empty when the table has no such column, as in the public
    /// tree, from which the export takes it out: a test reads that column only by this.
    pub fn id(&self) -> &str {
        if self.columns.iter().any(|name| name == "id") { self.get("id") } else { "" }
    }

    /// The cell of `column` parsed as an `f64`. Panics naming the row's line when it is not a number.
    pub fn f64(&self, column: &str) -> f64 {
        let text = self.get(column);
        text.parse().unwrap_or_else(|_| fail(Some(self.line), format_args!("column {column:?} is {text:?}, not a number")))
    }

    /// The cell of `column` parsed as an `i64`. Panics naming the row's line when it is not a whole number.
    pub fn i64(&self, column: &str) -> i64 {
        let text = self.get(column);
        text.parse().unwrap_or_else(|_| fail(Some(self.line), format_args!("column {column:?} is {text:?}, not a whole number")))
    }

    /// The cell of `column` read as `true` or `false`. Panics naming the row's line for any other value.
    pub fn bool(&self, column: &str) -> bool {
        match self.get(column) {
            "true" => true,
            "false" => false,
            other => fail(Some(self.line), format_args!("column {column:?} is {other:?}, not true or false")),
        }
    }

    /// The cell of `column`, or `None` when it is empty. Panics naming the row's line when the header has no such column.
    pub fn option(&self, column: &str) -> Option<&str> {
        let text = self.get(column);
        (!text.is_empty()).then_some(text)
    }
}

/// The data rows of a TSV test vector table.
///
/// The first line that is neither blank nor a `#` comment names the columns; each later such line is a row with one cell per
/// column, split at tabs. `\t`, `\n`, `\0` and `\\` in a cell decode to a tab, a line feed, a NUL byte and a backslash. A malformed header or
/// row panics naming its line.
pub fn rows(text: &str) -> Vec<Row> {
    let mut columns: Option<Arc<[String]>> = None;
    let mut out = Vec::new();
    for (index, raw) in text.lines().enumerate() {
        let number = index + 1;
        let line = if index == 0 { raw.strip_prefix('\u{feff}').unwrap_or(raw) } else { raw };
        if line.trim().is_empty() || line.starts_with('#') {
            continue;
        }
        let cells = parse_line(line, number);
        if columns.is_none() {
            columns = Some(column_names(cells, number));
            continue;
        }
        let Some(head) = columns.as_ref() else { fail(None, "no header row") };
        if cells.len() != head.len() {
            fail(Some(number), format_args!("expected {} cells, found {} in line {line:?}", head.len(), cells.len()));
        }
        out.push(Row { columns: Arc::clone(head), cells, line: number });
    }
    if columns.is_none() {
        fail(None, "no header row");
    }
    out
}

fn parse_line(line: &str, number: usize) -> Vec<String> {
    line.split('\t').map(|cell| unescape(cell, number)).collect()
}

fn unescape(raw: &str, line: usize) -> String {
    if !raw.contains('\\') {
        return raw.to_owned();
    }
    let mut out = String::with_capacity(raw.len());
    let mut chars = raw.chars();
    while let Some(c) = chars.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        match chars.next() {
            Some('t') => out.push('\t'),
            Some('n') => out.push('\n'),
            Some('0') => out.push('\0'),
            Some('\\') => out.push('\\'),
            Some(other) => fail(Some(line), format_args!("unknown escape `\\{other}` in {raw:?}")),
            None => fail(Some(line), format_args!("a backslash at the end of {raw:?}")),
        }
    }
    out
}

fn column_names(cells: Vec<String>, line: usize) -> Arc<[String]> {
    for (at, name) in cells.iter().enumerate() {
        if name.is_empty() {
            fail(Some(line), format_args!("column {} has no name", at + 1));
        }
        if cells.get(..at).is_some_and(|before| before.contains(name)) {
            fail(Some(line), format_args!("duplicate column {name:?}"));
        }
    }
    Arc::from(cells)
}

#[expect(clippy::panic, reason = "a malformed test vector fails the test that reads it, as an assertion does")]
fn fail(line: Option<usize>, message: impl Display) -> ! {
    match line {
        Some(number) => panic!("tsv line {number}: {message}"),
        None => panic!("tsv: {message}"),
    }
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/testkit-base/src/tsv/tests.rs"]
mod tests;
