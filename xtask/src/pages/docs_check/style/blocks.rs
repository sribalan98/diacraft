//! Splits a Markdown page into the units the limits apply to: headings, paragraphs, list items, quotes and table cells.
//!
//! Front matter, code fences, HTML comments and generated blocks are no text. A blank line ends a unit.

/// The start of the line that opens a block a tool writes, such as a command table.
const GENERATED: &str = "<!-- generated:";
/// The line that ends it.
pub(super) const END_GENERATED: &str = "<!-- end generated -->";

/// What a unit of a page is.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BlockKind {
    Heading,
    Paragraph,
    Item,
    Quote,
    Cell,
}

/// One unit of a page, with its Markdown as written (lines joined by a space) and the line it starts on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Block {
    pub kind: BlockKind,
    pub line: usize,
    pub raw: String,
    /// A cell of a column whose header names evidence.
    pub evidence: bool,
    /// A cell of a column whose header is `Feature`.
    pub feature: bool,
}

/// A table with rows that start with a date: the first such line and how many there are.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct DatedTable {
    pub line: usize,
    pub rows: usize,
}

/// A page split into its units.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Page {
    pub blocks: Vec<Block>,
    pub dated: Vec<DatedTable>,
    /// How many generated blocks were skipped.
    pub generated: usize,
    /// The line of a generated block that has no end, after which nothing was read.
    pub unclosed: Option<usize>,
}

#[derive(Debug, Default)]
struct Table {
    /// The cells of the row before, which a separator row turns into the header.
    last_cells: Vec<String>,
    evidence: Vec<bool>,
    feature: Vec<bool>,
    dated: Option<DatedTable>,
}

#[derive(Debug, Default)]
struct Splitter {
    page: Page,
    open: Option<Block>,
    table: Option<Table>,
    in_fence: bool,
    in_comment: bool,
    /// The line of the generated block being skipped.
    in_generated: Option<usize>,
}

impl Splitter {
    fn line(&mut self, number: usize, line: &str) {
        if self.in_generated.is_some() {
            if line.contains(END_GENERATED) {
                self.in_generated = None;
            }
            return;
        }
        let trimmed = line.trim_start();
        if self.in_comment {
            self.in_comment = !line.contains("-->");
        } else if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
            self.break_here();
            self.in_fence = !self.in_fence;
        } else if self.in_fence {
        } else if trimmed.starts_with("<!--") {
            self.break_here();
            if trimmed.starts_with(GENERATED) && !line.contains(END_GENERATED) {
                self.in_generated = Some(number);
                self.page.generated += 1;
            } else {
                self.in_comment = !line.contains("-->");
            }
        } else if trimmed.is_empty() {
            self.break_here();
        } else if let Some(title) = heading(line) {
            self.break_here();
            self.page.blocks.push(Block { kind: BlockKind::Heading, line: number, raw: title.to_string(), evidence: false, feature: false });
        } else if trimmed.starts_with('|') {
            self.row(number, trimmed);
        } else {
            self.end_table();
            self.text_line(number, line, trimmed);
        }
    }

    /// Ends the open unit and the open table.
    fn break_here(&mut self) {
        self.flush();
        self.end_table();
    }

    fn text_line(&mut self, number: usize, line: &str, trimmed: &str) {
        if let Some(body) = list_item(trimmed) {
            self.start(BlockKind::Item, number, body);
        } else if let Some(body) = trimmed.strip_prefix('>') {
            self.quote_line(number, body.strip_prefix(' ').unwrap_or(body));
        } else if image_only(trimmed) || tag_only(trimmed) {
            self.flush();
        } else if let Some(open) = &mut self.open {
            open.raw.push(' ');
            open.raw.push_str(line.trim());
        } else {
            self.start(BlockKind::Paragraph, number, line.trim());
        }
    }

    fn quote_line(&mut self, number: usize, body: &str) {
        match &mut self.open {
            Some(open) if open.kind == BlockKind::Quote => {
                open.raw.push(' ');
                open.raw.push_str(body);
            }
            _ => self.start(BlockKind::Quote, number, body),
        }
        if body.trim().is_empty() {
            self.flush();
        }
    }

    fn start(&mut self, kind: BlockKind, line: usize, raw: &str) {
        self.flush();
        self.open = Some(Block { kind, line, raw: raw.to_string(), evidence: false, feature: false });
    }

    fn flush(&mut self) {
        if let Some(block) = self.open.take() {
            self.page.blocks.push(block);
        }
    }

    fn row(&mut self, number: usize, row: &str) {
        if self.table.is_none() {
            self.flush();
        }
        let table = self.table.get_or_insert_with(Table::default);
        if is_separator(row) {
            table.evidence = table.last_cells.iter().map(|c| c.to_ascii_lowercase().contains("evidence")).collect();
            table.feature = table.last_cells.iter().map(|c| c.trim() == "Feature").collect();
            return;
        }
        let cells = split_cells(row);
        if cells.first().is_some_and(|c| starts_with_date(c)) {
            match &mut table.dated {
                Some(dated) => dated.rows += 1,
                None => table.dated = Some(DatedTable { line: number, rows: 1 }),
            }
        }
        for (column, cell) in cells.iter().enumerate() {
            let evidence = table.evidence.get(column).copied().unwrap_or(false);
            let feature = table.feature.get(column).copied().unwrap_or(false);
            self.page.blocks.push(Block { kind: BlockKind::Cell, line: number, raw: (*cell).to_string(), evidence, feature });
        }
        table.last_cells = cells.into_iter().map(str::to_string).collect();
    }

    fn end_table(&mut self) {
        if let Some(dated) = self.table.take().and_then(|t| t.dated) {
            self.page.dated.push(dated);
        }
    }
}

/// Splits `text`.
pub fn split(text: &str) -> Page {
    let lines: Vec<&str> = text.split('\n').collect();
    let mut splitter = Splitter::default();
    let mut skip = 0;
    if lines.first().is_some_and(|l| l.trim() == "---") {
        skip = lines.iter().skip(1).position(|l| l.trim() == "---").map_or(lines.len(), |p| p + 2);
    }
    for (number, line) in lines.iter().enumerate().skip(skip) {
        splitter.line(number + 1, line.trim_end_matches('\r'));
    }
    splitter.flush();
    splitter.end_table();
    splitter.page.unclosed = splitter.in_generated;
    splitter.page
}

/// The title of a heading line, without its `#` marks and its anchor.
fn heading(line: &str) -> Option<&str> {
    let trimmed = line.trim_start();
    if line.len() - trimmed.len() > 3 {
        return None;
    }
    let text = trimmed.trim_start_matches('#');
    let marks = trimmed.len() - text.len();
    if !(1..=6).contains(&marks) || !text.starts_with(char::is_whitespace) {
        return None;
    }
    let text = text.trim();
    Some(match text.strip_suffix('}').and_then(|t| t.rsplit_once("{#")) {
        Some((before, _)) => before.trim_end(),
        None => text,
    })
}

/// The text of a list item (`-`, `*`, `+` or a number with `.` or `)`).
fn list_item(line: &str) -> Option<&str> {
    let (marker, body) = line.split_once(char::is_whitespace)?;
    let digits = marker.chars().take_while(char::is_ascii_digit).count();
    let is_marker = matches!(marker, "-" | "*" | "+") || (digits > 0 && matches!(marker.get(digits..), Some("." | ")")));
    let body = body.trim_start();
    // `3. 5 in` after a number is a measure, not an item.
    let number_then_digit = digits > 0 && body.starts_with(|c: char| c.is_ascii_digit());
    (is_marker && !number_then_digit).then_some(body)
}

/// Whether the line is one image and nothing else.
fn image_only(line: &str) -> bool {
    line.trim_end()
        .strip_prefix("![")
        .and_then(|t| t.split_once("]("))
        .and_then(|(_, t)| t.strip_suffix(')'))
        .is_some_and(|address| !address.contains(')'))
}

/// Whether the line holds HTML tags and no text.
fn tag_only(line: &str) -> bool {
    if !line.starts_with('<') {
        return false;
    }
    let mut rest = line;
    while let Some(after) = rest.strip_prefix('<') {
        let Some((_, next)) = after.split_once('>') else { return false };
        rest = next.trim_start();
    }
    rest.is_empty()
}

/// Whether the row is the line under a table's header.
fn is_separator(row: &str) -> bool {
    split_cells(row).iter().all(|cell| {
        let cell = cell.strip_prefix(':').unwrap_or(cell);
        let cell = cell.strip_suffix(':').unwrap_or(cell);
        cell.len() >= 2 && cell.chars().all(|c| c == '-')
    })
}

/// The cells of a table row: every pipe that is not written `\|` ends one.
fn split_cells(row: &str) -> Vec<&str> {
    let row = row.trim();
    let row = row.strip_prefix('|').unwrap_or(row);
    let row = match row.strip_suffix('|') {
        Some(inner) if !inner.ends_with('\\') => inner,
        _ => row,
    };
    let mut cells = Vec::new();
    let (mut start, mut escaped) = (0, false);
    for (at, c) in row.char_indices() {
        if c == '|' && !escaped {
            cells.push(row.get(start..at).unwrap_or_default().trim());
            start = at + 1;
        }
        escaped = c == '\\';
    }
    cells.push(row.get(start..).unwrap_or_default().trim());
    cells
}

/// Whether the cell starts with a date written `20YY-MM-DD`, perhaps in bold.
fn starts_with_date(cell: &str) -> bool {
    let cell = cell.trim_start_matches('*');
    cell.get(..10)
        .is_some_and(|d| d.starts_with("20") && d.bytes().enumerate().all(|(i, b)| if i == 4 || i == 7 { b == b'-' } else { b.is_ascii_digit() }))
}
