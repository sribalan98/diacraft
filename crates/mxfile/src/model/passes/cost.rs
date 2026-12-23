//! What the model a read builds holds, in bytes, so that the budget of memory (`Limits::max_model_bytes`) is held by what is built and not by what a file claims.
//!
//! **Every allocation is named and charged once**, by the size of its type (`size_of`), a vector's capacity or a string's length. A map of cells is its nodes and
//! the allocations of its cells; a row is its block and the text of its type and name; a section is its block and its list of rows. The price of an allocation is
//! what the other readers' prices ask of it (`odg`'s `cost`): the bytes, an eighth of them for the allocator's size classes, 24 for the block, and a sixteenth
//! more ([`PAD`]) for what no price names. The drawings of `integration-tests/crates/mxfile/it/model/memory_counted.rs` are charged 1.08 to 1.13 times what the
//! allocator counted.
//!
//! **A map of cells** allocates a node of eleven entries at its first cell, and a node more for every five to six after that at most: a node of a map that is
//! only inserted into holds five at the least once it has split, so a map of `n` cells has at most `n / 6` leaves. The refusal comes after at most one shape.

use std::mem::size_of;
use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Cells, ForeignData, Media, Page, Row, Section, Shape, Sheet, Text, TextPart};

use crate::error::DrawioError;

/// The share of every allocation, as a denominator, that the price carries for what no price names (a vector that grows once more, the lookup table a search of rows builds, the
/// engine's own count of the model, which is up to a tenth over what the allocator counts): a sixteenth. See the module's documentation.
const PAD: usize = 16;

/// The counts in front of what an `Arc` holds.
const ARC: usize = 16;

/// An entry of a map of cells.
const ENTRY: usize = size_of::<CellName>() + size_of::<Cell>();

/// A leaf of a map of cells: eleven entries and the node's own fields (a parent, its place in it and a count).
const LEAF: usize = 16 + 11 * ENTRY;

/// An inner node of that map: a leaf and twelve edges.
const INNER: usize = LEAF + 12 * 8;

/// What a cell that has an `extra` holds beyond the others: the part behind its `Arc`.
const EXTRA: usize = held(ARC + size_of::<diacraft_doc::CellExtra>());

/// A shape and its sheet, each behind an `Arc`, and the shape's room in the list of its page or its group.
const SHAPE: usize = held(ARC + size_of::<Shape>()) + held(ARC + size_of::<Sheet>()) + slot(size_of::<Arc<Shape>>());

/// A section behind its `Arc`: its name, its flags and its rows' list are charged where they are held.
const SECTION: usize = held(ARC + size_of::<Section>());

/// A row behind its `Arc`.
const ROW: usize = held(ARC + size_of::<Row>());

/// What the engine's own count of the model (`held_bytes_of`) holds a cell of a row at beside the node of the map that holds it, which the law prices whole: 28 bytes. Its price of a cell is
/// 80, and it counts that beside the nodes of a map that it counts by eleven cells a node, so a drawing made of rows of many cells (a stencil's curves: 154 cells to a shape, 120 of them
/// in rows) was charged 2.3 to 4 percent under that count while 4 to 5 percent over the law. A share of it, 28, puts the charge over the count and under 1.15 times the law
/// (`integration-tests/crates/mxfile/it/model/memory_counted.rs`, and `drawiofile`'s test of the same at 129 shapes of each kind).
const ROW_CELL: usize = 28;

/// What a connection point's row costs at the least, for the check of a shape's rows against the budget before they are made: the row, its node and its five cells' values (`X`, `Y`,
/// `DirX`, `DirY`, `Type`).
pub(in crate::model) const POINT_ROW_BYTES: usize = ROW + nodes(5) + 5 * word(1);

/// What a row of a stencil's outline costs at least, for the check of a drawing's rows against the budget before they are made: the row, its node and two values.
pub(in crate::model) const OUTLINE_ROW_BYTES: usize = ROW + nodes(2) + 2 * word(1);

/// What a row of Shape Data costs, for the check of a wrapper's properties against the budget before their rows are made: the row, its node and its three cells' values (`Label`,
/// `Value`, `Type`).
pub(in crate::model) const PROP_ROW_BYTES: usize = ROW + nodes(3) + 3 * word(1);

/// What a row of a text's formats costs, for the check before it is made: a `Character` row of `IX` 1 or more has up to fourteen cells (its format's and the root's), and a
/// `Paragraph` row no more.
pub(in crate::model) const TEXT_ROW_BYTES: usize = ROW + nodes(14) + 14 * word(1);

/// What a read holds before the first page is made, which is charged with the first page: the drawing's root (the document an empty read begins with, its root style, its list of pages),
/// counted at 23 KB (`integration-tests/crates/mxfile/it/model/memory_counted.rs`), and what the engine's finish holds beside the model of the smallest drawing, measured at 12 KB for a page of one shape: 36 KiB. It is
/// what keeps the reader's budget the first to refuse for pages of small shapes (`drawiofile`'s `unattended_read_counts_the_input_beside_the_model`, and its test of the same at every
/// count), and no more: a connector that the engine routes still needs more than the reader charged for it (`the_import_finish_must_fit_beside_the_live_model_before_replacing_the_drawing`).
pub(in crate::model) const BASE: usize = 36 << 10;

/// The model's bytes against the budget of memory.
#[derive(Debug, Clone, Copy)]
pub(in crate::model) struct Tally {
    bytes: u64,
    max: u64,
}

impl Tally {
    pub(in crate::model) fn new(max: u64) -> Tally {
        Tally { bytes: 0, max }
    }

    /// Whether `n` more bytes would fit, with nothing charged: the check before a shape's rows are made, so that a shape of many rows is refused before its memory is held.
    pub(in crate::model) fn fits(&self, n: usize) -> bool {
        self.bytes.checked_add(u64::try_from(n).unwrap_or(u64::MAX)).is_some_and(|sum| sum <= self.max)
    }

    /// The budget.
    pub(in crate::model) fn max(&self) -> u64 {
        self.max
    }

    /// The bytes charged so far.
    pub(in crate::model) fn bytes(&self) -> u64 {
        self.bytes
    }

    /// Charges `n` bytes: kept when they fit, refused in words when they do not, and then the sum is what it was.
    pub(in crate::model) fn charge(&mut self, n: usize) -> Result<(), DrawioError> {
        let n = u64::try_from(n).unwrap_or(u64::MAX);
        match self.bytes.checked_add(n) {
            Some(sum) if sum <= self.max => {
                self.bytes = sum;
                Ok(())
            }
            _ => Err(DrawioError::too_much_memory(self.max)),
        }
    }
}

/// What the allocators give an allocation of `n` bytes: the bytes, an eighth of them, a sixteenth of them for what no price names ([`PAD`]) and 24.
const fn held(n: usize) -> usize {
    n.saturating_add(n / 8).saturating_add(n / PAD).saturating_add(24)
}

/// The room an item takes in a list that is charged by its allocation: its bytes and their shares, and no block of its own.
const fn slot(n: usize) -> usize {
    n.saturating_add(n / 8).saturating_add(n / PAD)
}

/// An allocation of `Arc<str>` of `len` bytes: the counts and the text, rounded up to a multiple of 8, as the allocator is asked for it. A length so near
/// `usize::MAX` that the rounding passes it (no text is that long) costs `usize::MAX`, as `held` saturates.
pub(in crate::model) const fn word(len: usize) -> usize {
    match ARC.saturating_add(len).checked_next_multiple_of(8) {
        Some(bytes) => held(bytes),
        None => usize::MAX,
    }
}

/// What the nodes of a map of `n` cells hold at the most, each node as the allocators give it: one leaf for up to eleven cells, and for more at the most one leaf for each six cells
/// (a leaf that has split holds five, and a separator is one more) with the inner nodes above them, at most one for each six nodes below.
const fn nodes(n: usize) -> usize {
    if n == 0 {
        return 0;
    }
    if n <= 11 {
        return held(LEAF);
    }
    let mut level = n / 6;
    let mut total = level.saturating_mul(held(LEAF));
    while level > 1 {
        level = if level <= 12 { 1 } else { level / 6 };
        total = total.saturating_add(level.saturating_mul(held(INNER)));
    }
    total
}

/// The bytes the cells of one place hold, and how many there are: the nodes of the map and what each cell allocates.
fn cells(cells: &Cells) -> (usize, usize) {
    let mut bytes = nodes(cells.len());
    for (name, cell) in cells {
        if name.is_allocated() {
            bytes = bytes.saturating_add(word(name.as_str().len()));
        }
        if let Some(value) = &cell.value {
            bytes = bytes.saturating_add(word(value.text().len()));
        }
        for text in [&cell.unit, &cell.error].into_iter().flatten() {
            bytes = bytes.saturating_add(word(text.len()));
        }
        if cell.extra.is_some() {
            bytes = bytes.saturating_add(EXTRA);
        }
    }
    (bytes, cells.len())
}

/// What the text of a row's type, its name and its local name hold.
fn row_words(row: &Row) -> usize {
    [&row.row_type, &row.name, &row.local_name].into_iter().flatten().map(|w| word(w.len())).fold(0, usize::saturating_add)
}

/// What a vector of `capacity` entries of `size` bytes holds: its buffer, as the allocator is asked for it, and nothing when it has none.
const fn buffer(capacity: usize, size: usize) -> usize {
    if capacity == 0 { 0 } else { held(capacity.saturating_mul(size)) }
}

/// What a sheet holds, as `(bytes, items)`: the items are its cells, its rows and its sections, the units of work a shape costs the read. The `Arc` of the sheet is the shape's (`SHAPE`).
pub(in crate::model) fn sheet(sheet: &Sheet) -> (usize, usize) {
    let (mut bytes, mut items) = cells(&sheet.cells);
    bytes = bytes.saturating_add(buffer(sheet.sections.capacity(), size_of::<Arc<Section>>()));
    for section in &sheet.sections {
        let (b, n) = section_of(section);
        bytes = bytes.saturating_add(b);
        items = items.saturating_add(n);
    }
    (bytes, items)
}

/// What a section holds, with its rows, as `(bytes, items)`: its block, the name when the catalogue does not list it, its cells and its rows' list, and each row.
fn section_of(section: &Section) -> (usize, usize) {
    let mut bytes = SECTION;
    if section.name.is_allocated() {
        bytes = bytes.saturating_add(word(section.name.as_str().len()));
    }
    let (b, mut items) = cells(&section.cells);
    bytes = bytes.saturating_add(b).saturating_add(buffer(section.rows.capacity(), size_of::<Arc<Row>>()));
    items = items.saturating_add(1);
    for row in &section.rows {
        let (b, n) = row_of(row);
        bytes = bytes.saturating_add(b);
        items = items.saturating_add(n);
    }
    (bytes, items)
}

/// What a row holds, as `(bytes, items)`: its block, the text of its type and names, its cells and the share of the engine's count that each is charged ([`ROW_CELL`]). Its room in its
/// section's list is the list's.
fn row_of(row: &Row) -> (usize, usize) {
    let (bytes, items) = cells(&row.cells);
    (ROW.saturating_add(row_words(row)).saturating_add(bytes).saturating_add(items.saturating_mul(ROW_CELL)), items.saturating_add(1))
}

/// What a row holds, as `(bytes, items)`: the row and its cells (a row of the `Layer` section, which is charged before the section is, [`section`]).
pub(in crate::model) fn row(row: &Row) -> (usize, usize) {
    row_of(row)
}

/// What a section holds beside its rows, which are charged one by one ([`row`]): its block and the room its list of `rows` has.
pub(in crate::model) fn section(rows: usize) -> usize {
    SECTION.saturating_add(buffer(rows, size_of::<Arc<Row>>()))
}

/// What an allocation of `n` bytes of text holds: the bytes and their shares, and the block, as the sheets are counted.
pub(in crate::model) const fn text_bytes(n: usize) -> usize {
    held(n)
}

/// What a `Text`'s parts hold, in bytes: its block, the list of its parts as it is (room for more than there are, as a list that grew has), and, for characters and fields, the text
/// behind each part's `Arc`.
pub(in crate::model) fn text_parts(parts: &Vec<TextPart>) -> usize {
    let mut bytes = held(ARC + size_of::<Text>()).saturating_add(buffer(parts.capacity(), size_of::<TextPart>()));
    for part in parts {
        match part {
            TextPart::Chars(s) | TextPart::Fld { text: s, .. } => bytes = bytes.saturating_add(word(s.len())),
            _ => {}
        }
    }
    bytes
}

/// A `Connect` row of a page: the record twice over (the list it is in may hold room for as many again), and the two names it holds (`BeginX`, `Connections.X3`), each behind an `Arc`.
pub(in crate::model) fn connect() -> usize {
    held(size_of::<diacraft_doc::Connect>().saturating_mul(2)).saturating_add(2 * word(16))
}

/// What the list of a page's connects holds beside the connects: its pointer.
pub(in crate::model) const fn connects_list() -> usize {
    held(ARC + size_of::<Vec<diacraft_doc::Connect>>())
}

/// What a picture held costs: its bytes behind an `Arc`, its record behind another and the two names the record holds.
pub(in crate::model) fn media(len: usize) -> usize {
    word(len).saturating_add(held(ARC + size_of::<Media>())).saturating_add(2 * word(32))
}

/// What the `ForeignData` of a shape costs: itself behind its `Arc`, and its one attribute (the list of attributes behind its `Arc`, its one pair and the two names).
pub(in crate::model) fn foreign() -> usize {
    held(ARC + size_of::<ForeignData>())
        .saturating_add(held(ARC + size_of::<Vec<(Arc<str>, Arc<str>)>>()))
        .saturating_add(held(size_of::<(Arc<str>, Arc<str>)>()))
        .saturating_add(word("ForeignType".len()))
        .saturating_add(word("Bitmap".len()))
}

/// What a list of `members` shapes holds beside the shapes (each is charged its own room, [`SHAPE`]): the pointer to the chunks, the list of chunks (room for one more than the
/// chunks are, as the list is made) and each chunk's `Arc` and block, a chunk holding 64 shapes.
pub(in crate::model) const fn list(members: usize) -> usize {
    if members == 0 {
        return 0;
    }
    let chunks = members.div_ceil(diacraft_doc::CHUNK);
    held(ARC + size_of::<Vec<Arc<Vec<Arc<Shape>>>>>())
        .saturating_add(held((members / diacraft_doc::CHUNK + 1).saturating_mul(size_of::<Arc<Vec<Arc<Shape>>>>())))
        .saturating_add(chunks.saturating_mul(held(ARC + size_of::<Vec<Arc<Shape>>>()).saturating_add(24)))
}

/// What a shape holds beside its sheet: itself, its sheet's block, its room in its list, and the list of its `members` as it is.
pub(in crate::model) fn shape(members: usize) -> usize {
    SHAPE.saturating_add(list(members))
}

/// What a page holds beside its sheet's cells and its shapes: itself, the block of its sheet, its room in the list of pages, and its name twice (`name` and `name_u`).
pub(in crate::model) fn page(name_len: usize) -> usize {
    held(ARC + size_of::<Page>())
        .saturating_add(held(ARC + size_of::<Sheet>()))
        .saturating_add(slot(size_of::<Arc<Page>>()))
        .saturating_add(2 * word(name_len))
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/mxfile/src/model/passes/cost/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../kani-tests/crates/mxfile/src/model/passes/cost/kani_k7.rs"]
mod kani_k7;
