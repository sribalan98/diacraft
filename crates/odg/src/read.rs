//! Reading a drawing into the ShapeSheet model: [`read()`], the
//! [`Reader`] its steps share, and what each piece of the model costs it ([`cost`]).
//!
//! A read takes the package, then `meta.xml` and `settings.xml`, `styles.xml` and `content.xml`, each tree parsed once and dropped before the next is
//! parsed; [`read()`] gives the order. A part that is not XML the container accepts, or whose root is not its fixed one,
//! refuses the file.
//!
//! Every cap is checked before what it counts is stored; nothing is truncated. What the model has no slot for is counted in the report (`kept`) and
//! stays in the file's bytes, which the caller keeps.

pub(crate) mod document;
#[path = "read/drawing/steps.rs"]
mod drawing;
pub(crate) mod elements;
pub(crate) mod kept;
pub(crate) mod styling;
pub(crate) mod values;

pub use elements::shapes::TEXT_OBJECT_ROW;

pub(crate) use self::kept::held::{
    EXTRUSION as EXTRUSION_HELD, EXTRUSION_PARTS as EXTRUSION_PARTS_HELD, EXTRUSION_RECORD as EXTRUSION_RECORD_HELD, End as HeldEnd,
    Value as HeldValue,
};
pub(crate) use document::pages::{FileMasters, LayoutSize, MasterInfo};
use std::collections::{HashMap, HashSet};
use std::rc::Rc;

use diacraft_container::xml::{self, El};
use diacraft_doc::{Document, Value};

use crate::error::{LimitKind, OdgError};
use crate::limits::Limits;
use crate::package::Package;
use crate::report::ReadReport;
use styling::styles::Tab;

pub(crate) use elements::connectors::glue_formula;
pub(crate) use elements::connectors::{Boxed, Place};
pub(crate) use elements::connectors::{Placed, glue_row_beside};
pub(crate) use elements::custom::reads_no_glue_points;
pub(crate) use elements::shapes::MemberOutput;
pub(crate) use elements::shapes::text_turn_beside_flips;
pub(crate) use elements::shapes::{Affine, FrameRead, frame_read, transform_map, turn_beside_mirrors};
pub(crate) use elements::shapes::{Kindof, glue_box};
pub(crate) use elements::shapes::{is_dimension_line, is_scene};
pub(crate) use kept::spelled::size_is_positive;
pub(crate) use styling::styles::mirrors_said;
pub(crate) use styling::styles::reads as reads_text_attribute;

/// The items a cell costs the document's total ([`Limits::max_items`]): what the VSDX reader charges for the same cell's markup (a `Cell`
/// element and its `N`, `V` and `U` attributes, four XML items). At [`ITEM_BYTES`] an item that is 256 bytes: a cell's entry in its map
/// (its name and the cell, 104 bytes) in a node at least half full, and its value's text.
pub(crate) const ITEMS_PER_CELL: usize = 4;

/// The bytes of the model's memory one item stands for, where a thing is charged by its size (text, names, rows, shapes); see `limits.rs`.
#[expect(clippy::cast_possible_truncation, reason = "the figure is 64, which fits usize on every target")]
pub(crate) const ITEM_BYTES: usize = crate::MODEL_ITEM_BYTES as usize;

/// What the model's parts cost in items ([`ITEM_BYTES`] each), from the sizes of their own types: a map of cells allocates a node of eleven
/// entries for its first cell (the standard library's `BTreeMap` node holds eleven), and each part behind an `Arc` carries two counts.
pub(crate) mod cost {
    use std::mem::size_of;

    use diacraft_doc::{Cell, CellName, Row, Section, Shape, Sheet};

    use super::ITEM_BYTES;

    /// A map's first node of cells.
    const NODE: usize = 16 + 11 * (size_of::<CellName>() + size_of::<Cell>());
    /// The counts in front of what an `Arc` holds.
    const ARC: usize = 16;

    /// A row and its first node of cells: a row of up to eleven cells holds no more (its cells are charged on their own besides).
    pub(crate) const ROW: usize = (ARC + size_of::<Row>() + NODE).div_ceil(ITEM_BYTES);
    /// A section and its place in its sheet.
    pub(crate) const SECTION: usize = (ARC + size_of::<Section>() + 8).div_ceil(ITEM_BYTES);
    /// The node of cells of a section that holds cells of its own (a `Geometry` section's `NoFill`).
    pub(crate) const SECTION_CELLS: usize = NODE.div_ceil(ITEM_BYTES);
    /// The extension slot of a shape that holds `.odg` data (`Shape::ext`): the allocation behind its pointer, rounded up to whole items. The attributes and
    /// the nodes it holds are charged on their own, where they are made.
    pub(crate) const EXT_SHAPE: usize = (ARC + size_of::<diacraft_doc::ExtData<diacraft_doc::OdfShape>>()).div_ceil(ITEM_BYTES);
    /// The extension slot of a page that holds `.odg` data (`Page::ext`).
    pub(crate) const EXT_PAGE: usize = (ARC + size_of::<diacraft_doc::ExtData<diacraft_doc::OdfPage>>()).div_ceil(ITEM_BYTES);
    /// A common style sheet beside its cells, rows and extension slot (charged where they are made): the style in the list and its sheet behind an `Arc`, two items, since a
    /// sheet's cells hold one pointer more (the order they are written in), and a style that holds a fill would otherwise be charged 0.998 of the law.
    pub(crate) const STYLE_SHEET: usize = 2;
    /// The extension slot of a style sheet that holds `.odg` data (`Style::ext`).
    pub(crate) const EXT_STYLE: usize = (ARC + size_of::<diacraft_doc::ExtData<diacraft_doc::OdfStyle>>()).div_ceil(ITEM_BYTES);
    /// The extension slot of the document (`Document::ext`): one, whatever it holds.
    pub(crate) const EXT_DOC: usize = (ARC + size_of::<diacraft_doc::ExtData<diacraft_doc::OdfDoc>>()).div_ceil(ITEM_BYTES);
    /// The extension slot of a `Connection` row that holds a glue point's attributes (`Row::ext`).
    pub(crate) const EXT_ROW: usize = (ARC + size_of::<diacraft_doc::ExtData<diacraft_doc::OdfRow>>()).div_ceil(ITEM_BYTES);
    /// The extension slot of a text that holds the file's paragraphs (`Text::ext`).
    pub(crate) const EXT_TEXT: usize = (ARC + size_of::<diacraft_doc::ExtData<diacraft_doc::OdfText>>()).div_ceil(ITEM_BYTES);
    /// The extension slot of a picture's `ForeignData` that holds the `draw:image` attributes.
    pub(crate) const EXT_FOREIGN: usize = (ARC + size_of::<diacraft_doc::ExtData<diacraft_doc::Kept>>()).div_ceil(ITEM_BYTES);
    /// One held value of a shape (`OdfShape::held`), in whole items: the list is made exactly as long as it is (`shrink_to_fit`), so that `n` values are `n * 40 + 16` bytes (the
    /// allocation's own) and `n` items cover them.
    pub(crate) const HELD: usize = size_of::<diacraft_doc::Held>().div_ceil(ITEM_BYTES);
    /// One paragraph of a text's `OdfText` (`OdfParagraph`), in whole items.
    pub(crate) const TEXT_PARAGRAPH: usize = size_of::<diacraft_doc::OdfParagraph>().div_ceil(ITEM_BYTES);
    /// One level of the lists round a paragraph (`OdfListLevel`), in whole items.
    pub(crate) const TEXT_LEVEL: usize = size_of::<diacraft_doc::OdfListLevel>().div_ceil(ITEM_BYTES);
    /// One run of a paragraph (`OdfRun`), in whole items.
    pub(crate) const TEXT_RUN: usize = size_of::<diacraft_doc::OdfRun>().div_ceil(ITEM_BYTES);
    /// A shape and its sheet, each an allocation of its own behind an `Arc` and each rounded up to whole items, and the sheet's first
    /// node of cells.
    pub(crate) const SHAPE: usize =
        (ARC + size_of::<Shape>()).div_ceil(ITEM_BYTES) + (ARC + size_of::<Sheet>()).div_ceil(ITEM_BYTES) + NODE.div_ceil(ITEM_BYTES);

    /// What text of `n` bytes is charged, in bytes: **nine eighths of its length, rounded up**, the eighth that the law of the memory tests holds
    /// for the size classes of the app's allocator beside what the model keeps (`diacraft_sheetxml::model::cost::text_bytes`, the codec's). Charged
    /// by its length alone, text would fall short of the law: a paragraph of 64 KiB would pay 0.991 of what it asks, a kept text of 1 MiB 0.894.
    pub(crate) const fn text(n: usize) -> usize {
        n.saturating_add(n.div_ceil(8))
    }

    // ---- what a kind keeps, by the law of the memory tests ----------------------------------------------------------------------------------------------

    /// What the allocators give an allocation of `n` bytes **by the law the memory tests hold a model to** (`integration-tests/crates/odg/it/read/memory_counted.rs`; for the allocator the app ships with):
    /// the bytes, an eighth of them for the size classes of mimalloc, and the most glibc adds to one (24).
    pub(crate) const fn held(n: usize) -> usize {
        n.saturating_add(n / 8).saturating_add(24)
    }

    /// What an entry of `size` bytes holds in a list that grows by doubling, **at its emptiest** (room for twice what it holds, at a count one past a power of two),
    /// with the eighth of the law: the list is one allocation for all its entries, so no entry pays the 24 of one.
    pub(crate) const fn slot(size: usize) -> usize {
        let room = size.saturating_mul(2);
        room.saturating_add(room / 8)
    }

    /// The items that pay for `need` bytes (counted by [`held`](kept::held) and [`slot`]) **a quarter above**, in whole items: the rule the memory prices are raised by when a
    /// count finds one short.
    pub(crate) const fn priced(need: usize) -> usize {
        need.saturating_add(need / 4).div_ceil(ITEM_BYTES)
    }

    /// A page, beside its cells, its attributes and its extension slot (charged where they are made): the page and its sheet, each behind an `Arc`, its two names and
    /// the names of its master page and layout (`Arc<str>`s, whose bytes are charged where they are read), its place in the document's list of pages and its place in
    /// the index of the read ([`crate::index::PageShapes`], which the engine holds beside the model). Counted on 2026-11-22, an empty page kept 3,016
    /// bytes in 20 allocations, for which the law asks 3,875 (44 items, 2,816 bytes, were too few).
    pub(crate) const PAGE: usize = priced(
        held(ARC + size_of::<diacraft_doc::Page>())
            + held(ARC + size_of::<Sheet>())
            + 4 * held(ARC)
            + slot(size_of::<std::sync::Arc<diacraft_doc::Page>>())
            + slot(size_of::<crate::index::PageShapes>()),
    );

    /// A part of a text (`Text::parts`: a run of characters, a marker, a field) beside the bytes of its characters: its place in the list of parts, which grows by
    /// doubling, and the `Arc<str>` of a run of characters. Counted on 2026-11-22, a paragraph of a span (a run of characters, a marker and a run of
    /// characters more) kept 640 bytes in 3 allocations, for which the law asks 792 (10 items were too few).
    pub(crate) const TEXT_PART: usize = priced(slot(size_of::<diacraft_doc::TextPart>()) + held(ARC));

    /// A node of markup kept whole in a list of kept nodes (`Passthrough`), beside the items of the markup itself (`shapes::element_cost`): its place in the list,
    /// which grows by doubling. Counted on 2026-11-22, a kept hyperlink's wrapper round a rectangle kept 752 bytes in 17 allocations, for which the
    /// law asks 1,254 (18 items, with no charge for the place, were too few).
    pub(crate) const KEPT_SLOT: usize = priced(slot(size_of::<diacraft_doc::Placed>()));

    /// The marker section `User.DiaCraftRoute` of a connector, beside its one cell: the section and its row behind their `Arc`s, the list of its rows (room for four at
    /// the first), the row's node of cells, its name and its place in the sheet's list of sections. Counted on 2026-11-22, a connector kept 9,616
    /// bytes in 49 allocations, for which the law asks 11,995 (187 items were too few).
    pub(crate) const ROUTE_MARKER: usize = priced(
        held(ARC + size_of::<Section>())
            + held(4 * size_of::<std::sync::Arc<Row>>())
            + held(ARC + size_of::<Row>())
            + held(NODE)
            + held(ARC + "DiaCraftRoute".len())
            + slot(size_of::<std::sync::Arc<Section>>()),
    );

    /// A row of alt text (`User.visAltText` or `User.visAltDescription`, `alt.rs`) beside its two cells and its text (charged where they are made): the row behind its `Arc`, its
    /// node of cells, its name and its place in the section's list of rows.
    pub(crate) const ALT_ROW: usize =
        priced(held(ARC + size_of::<Row>()) + held(NODE) + held(ARC + "visAltDescription".len()) + slot(size_of::<std::sync::Arc<Row>>()));

    /// The `User` section a shape that had none is given for its alt text: the section behind its `Arc`, the list of its rows (room for four at the first) and its place in
    /// the sheet's list of sections.
    pub(crate) const ALT_SECTION: usize =
        priced(held(ARC + size_of::<Section>()) + held(4 * size_of::<std::sync::Arc<Row>>()) + slot(size_of::<std::sync::Arc<Section>>()));

    /// A `Connect` row of a connector's glued end: its place in the page's list of connects, which grows by doubling, and its two cell names (`BeginX` or `EndX`,
    /// and `PinX` or `Connections.X<n>`, at most 24 bytes each). Counted on 2026-11-22, a glued connector's two ends kept 400 bytes in 4 allocations,
    /// for which the law asks 546 (8 items were too few).
    pub(crate) const CONNECT: usize = priced(slot(size_of::<diacraft_doc::Connect>()) + 2 * held(ARC + 24));
}

/// Everything one read keeps: the caps and what is left of each, the report, and the formulas parsed so far.
pub(crate) struct Reader<'l> {
    pub limits: &'l Limits,
    pub report: ReadReport,
    member_outputs: Option<(MemberSelection, Vec<MemberOutput>)>,
    items_left: usize,
    cells_left: usize,
    shapes_left: usize,
    text_left: usize,
    pub media_left: u64,
    /// What is left of the bytes DiaCraft's entries of one file may hold (`ext::items::MAX_CARRIED_BYTES`).
    pub(crate) carried_left: u64,
    pub forms: values::cells::Forms,
    /// Each style's text shown in cells, by a hash of the text, so that two places holding equal texts share one value
    /// ([`Reader::shared_value`]); the values by where their text is held are in each [`styling::texts::StyleTexts`].
    style_texts_by_hash: HashMap<u64, Vec<Value>>,
    /// Each style's tab stops, by a hash of the stops, so that two styles holding equal stops share one list ([`Reader::shared_tabs`]).
    tab_lists_by_hash: HashMap<u64, Vec<Rc<[Tab]>>>,
    /// Debug builds: the address of the text of each value `shared_value` made longer than [`values::cells::SHORT_TEXT`], the only long texts a
    /// cell of a text row may hold (`elements::text::key_of` names such a value by where it is held, which is sound only for a value that stays put
    /// for the whole read).
    #[cfg(debug_assertions)]
    shared_long: HashSet<usize>,
    /// Warning classes given once per document.
    once: HashSet<&'static str>,
    /// Style names already warned of as naming no style (one warning per name).
    missing: HashSet<u64>,
    /// The sheet reader the fragments of DiaCraft's extension are read through, with the budgets of this read.
    pub(crate) ext: crate::ext::payload::ReadState,
    /// DiaCraft's document file's entries for groups, read before the pages so that a group is given its data as it is built.
    pub(crate) groups: crate::ext::docfile::Groups,
    /// What DiaCraft's document file says of the master pages: which are background pages and which are copies, read before the master pages are.
    pub(crate) marks: crate::ext::docfile::MasterMarks,
    /// The place in the document of the background page each master page is read as, by the master page's name.
    pub(crate) master_pages: HashMap<String, usize>,
    /// The pictures DiaCraft's document file lists, read once (`ext::docfile::pictures_of`).
    pub(crate) docfile_pictures: Option<std::sync::Arc<crate::ext::body::Pictures>>,
    /// The master pages that are copies of a background page's, each with the name of the one it is a copy of.
    pub(crate) master_copies: Vec<(String, String)>,
    /// Style names already warned of as held twice by one container (one warning per name), by a hash of the name.
    repeated: HashSet<u64>,
    /// The `Layer` section a page with no layer set of its own was given (the document's), found at the first such page: `Some(None)` for a document whose layer set
    /// holds no row, `None` while no page has been read without a layer set of its own.
    document_layers: Option<Option<std::sync::Arc<diacraft_doc::Section>>>,
    /// The font faces the two parts' `office:font-face-decls` declared, held as the document's font table (`keep.rs`).
    pub(crate) faces: kept::keep::Faces,
    /// What the document's containers hold that no field reads (`unread.rs`).
    pub(crate) unread: kept::unread::Unread,
    /// The comments the pages' annotations gave, and what they have taken of the model's caps so far (`comments.rs`).
    pub(crate) gather: document::comments::Gather,
}

/// Page source and ordinal of the member to measure, or of its group when the group's box can have changed.
type MemberSelection = HashSet<(crate::index::PageSource, u32)>;

impl<'l> Reader<'l> {
    pub(crate) fn new(limits: &'l Limits) -> Reader<'l> {
        Reader {
            limits,
            report: ReadReport::default(),
            member_outputs: None,
            items_left: limits.max_items,
            cells_left: limits.max_cells,
            shapes_left: limits.max_shapes,
            text_left: limits.max_text_bytes,
            media_left: limits.max_media_bytes,
            carried_left: crate::ext::items::MAX_CARRIED_BYTES,
            forms: values::cells::Forms::with_budget(limits.max_items.saturating_mul(ITEM_BYTES) / values::cells::FORMULA_NODE_BYTES),
            style_texts_by_hash: HashMap::new(),
            tab_lists_by_hash: HashMap::new(),
            #[cfg(debug_assertions)]
            shared_long: HashSet::new(),
            once: HashSet::new(),
            missing: HashSet::new(),
            ext: crate::ext::payload::ReadState::new(diacraft_sheetxml::Caps {
                cells: limits.max_cells,
                items: limits.max_items,
                formula_nodes: limits.max_items.saturating_mul(ITEM_BYTES) / values::cells::FORMULA_NODE_BYTES,
            }),
            groups: crate::ext::docfile::Groups::default(),
            marks: crate::ext::docfile::MasterMarks::default(),
            master_pages: HashMap::new(),
            docfile_pictures: None,
            master_copies: Vec::new(),
            repeated: HashSet::new(),
            document_layers: None,
            faces: kept::keep::Faces::default(),
            unread: kept::unread::Unread::default(),
            gather: document::comments::Gather::default(),
        }
    }

    fn finish(mut self) -> ReadReport {
        // One word for the document about the shapes drawn as boxes for want of a kind this reader knows: the box is all that is shown of
        // them, and a person is told, with how many (the renderer cannot tell such a shape from a rectangle).
        let unknown = self.report.boxed_shapes;
        if unknown > 0 {
            self.warn("unknown_shape_type", || {
                if unknown == 1 {
                    "1 custom shape is of a kind DiaCraft does not know and is drawn as a box".to_owned()
                } else {
                    format!("{unknown} custom shapes are of a kind DiaCraft does not know and are drawn as boxes")
                }
            });
        }
        // What the drawing does not hold: a line with its count for each class, the first of the warnings, so that the open says them whatever else it says.
        let lines = self.report.not_kept_note();
        if !lines.is_empty() {
            let count = self.report.warning_counts.entry(crate::report::NOT_KEPT_WARNING).or_insert(0);
            *count = count.saturating_add(lines.len() as u64);
            let shown = lines.len();
            self.report.warnings.splice(0..0, lines);
            self.report.warnings.truncate(self.limits.max_report_entries.max(shown));
        }
        let cost = self.report.work.cost();
        self.report.index.set_read_cost(cost);
        self.report
    }

    /// `n` more of `class` that the drawing does not hold ([`ReadReport::not_kept`]): counted where the read meets them, and said once, in the note.
    pub(crate) fn not_kept(&mut self, class: &'static str, n: u64) {
        let count = self.report.not_kept.entry(class).or_insert(0);
        *count = count.saturating_add(n);
    }

    /// A warning of `class`: counted, and named in words while the list has room.
    pub(crate) fn warn(&mut self, class: &'static str, words: impl FnOnce() -> String) {
        let count = self.report.warning_counts.entry(class).or_insert(0);
        *count = count.saturating_add(1);
        if self.report.warnings.len() < self.limits.max_report_entries {
            self.report.warnings.push(words());
        }
    }

    /// `n` warnings of `class` at once (a shape's whole list of stale items, or of fingerprints that are none): all counted, and named in words once per document
    /// whatever `n` is, so that a drawing of 100,000 stale items has one line of words and not 100,000.
    pub(crate) fn warn_counted(&mut self, class: &'static str, n: u64, words: impl FnOnce() -> String) {
        let count = self.report.warning_counts.entry(class).or_insert(0);
        *count = count.saturating_add(n);
        if self.once.insert(class) && self.report.warnings.len() < self.limits.max_report_entries {
            self.report.warnings.push(words());
        }
    }

    /// A warning of `class` given at most once per document.
    pub(crate) fn warn_once(&mut self, class: &'static str, words: impl FnOnce() -> String) {
        if self.once.insert(class) {
            self.warn(class, words);
        }
    }

    /// Whether `name` is a style name not yet warned of as naming no style; it is noted, as a hash and not a copy, so that names nothing
    /// holds cost eight bytes each however long they are (two names of one hash share one warning).
    pub(crate) fn first_missing(&mut self, name: &str) -> bool {
        self.missing.insert(name_hash(name))
    }

    /// Whether `name` is a style name not yet warned of as held twice by a container; noted as a hash, as [`Reader::first_missing`] notes its names.
    pub(crate) fn first_repeated(&mut self, name: &str) -> bool {
        self.repeated.insert(name_hash(name))
    }

    /// One more thing of `kind` kept without a cell or a slot in the model.
    pub(crate) fn keep(&mut self, kind: &'static str) {
        self.keep_n(kind, 1);
    }

    /// `n` more things of `kind` kept without a slot in the model.
    pub(crate) fn keep_n(&mut self, kind: &'static str, n: u64) {
        let count = self.report.kept.entry(kind).or_insert(0);
        *count = count.saturating_add(n);
    }

    /// **The connections DiaCraft's own cells glue by formula**: a drawing DiaCraft saved from a VSDX file keeps a shape's glue
    /// formulas in its own data, and the connection an end of a connector makes is written as the file's glue (and read back as a record of the file's); a pin glued by `LOCTOPAR` has
    /// no ODF glue, so the open works it out again from the formulas, as a VSDX or a `.diacraft` open does ([`diacraft_doc::formula_glue`]). A file no DiaCraft wrote holds no such
    /// formula and gets no record. Each record is charged as a `Connect` row the file holds is, before it is kept, and a page's records are charged before the next page's are made: a page makes no more of
    /// them than the items left pay for and one.
    fn derive_glue(&mut self, doc: &mut Document) -> Result<(), OdgError> {
        let res = diacraft_doc::Resolver::new(doc);
        let mut found = Vec::new();
        for (at, page) in doc.pages.iter().enumerate() {
            // One record more than the items left pay for is enough for the charge below to refuse by.
            let most = (self.items_left / cost::CONNECT).saturating_add(1);
            let records = diacraft_doc::formula_glue::derive_page_within(&res, page, most);
            self.report.work.glue_records = self.report.work.glue_records.saturating_add(records.len() as u64);
            self.take_items(records.len().saturating_mul(cost::CONNECT))?;
            if !records.is_empty() || page.connects.has_derived() {
                found.push((at, records));
            }
        }
        diacraft_doc::formula_glue::put_derived(doc, found);
        Ok(())
    }

    /// Takes `n` items from the document's total, before what they pay for is stored.
    pub(crate) fn take_items(&mut self, n: usize) -> Result<(), OdgError> {
        // The formulas parsed since the last charge are paid for with these items: a cell's tree costs its nodes, whatever the text's length.
        let (formula_bytes, formula_nodes) = self.forms.settle();
        self.report.work.formula_nodes = self.report.work.formula_nodes.saturating_add(formula_nodes);
        // A tree the document's budget of nodes could not hold was not built: the document is past its items, as the charge would say.
        if self.forms.over_budget() {
            return Err(OdgError::Limit { kind: LimitKind::Items, max: self.limits.max_items as u64 });
        }
        let n = n.saturating_add(formula_bytes.div_ceil(ITEM_BYTES));
        match self.items_left.checked_sub(n) {
            Some(left) => {
                self.items_left = left;
                self.report.work.items = self.report.work.items.saturating_add(n as u64);
                Ok(())
            }
            None => Err(OdgError::Limit { kind: LimitKind::Items, max: self.limits.max_items as u64 }),
        }
    }

    /// Takes the items text of `n` bytes stands for ([`ITEM_BYTES`] each), before it is stored: text, names and other strings, by their length, **at nine eighths of it**
    /// ([`cost::text`]).
    pub(crate) fn take_bytes(&mut self, n: usize) -> Result<(), OdgError> {
        self.take_items(cost::text(n).div_ceil(ITEM_BYTES))
    }

    /// Takes the items `n` bytes stand for as they are: what is not text the model keeps by its length (a decode's spend, priced by the codec already; the backstop of a
    /// part's bytes; the base64 of bytes the model keeps decoded, three quarters of it; the work of a fingerprint or of a compiled expression).
    pub(crate) fn take_model_bytes(&mut self, n: usize) -> Result<(), OdgError> {
        self.take_items(n.div_ceil(ITEM_BYTES))
    }

    /// The one value a style's text is shown by (a font's family, a bullet's characters), made when the text is first shown: it is hashed
    /// once, an equal text held in another place gives the value it already has, and a new one is charged by its bytes before it is made.
    /// [`styling::texts::StyleTexts::value`] finds it again by where the text is held, so that a family named by many styles is one copy and not one
    /// for each conversion.
    fn shared_value(&mut self, text: &str) -> Result<Value, OdgError> {
        let hash = {
            use std::hash::{Hash, Hasher};
            let mut hasher = std::hash::DefaultHasher::new();
            text.hash(&mut hasher);
            hasher.finish()
        };
        self.take_items(1)?;
        let same = self.style_texts_by_hash.get(&hash).and_then(|list| list.iter().find(|v| v.text() == text)).cloned();
        match same {
            Some(value) => Ok(value),
            None => {
                self.take_bytes(text.len())?;
                let value = Value::from_text(text);
                #[cfg(debug_assertions)]
                if text.len() > values::cells::SHORT_TEXT {
                    self.shared_long.insert(value.text().as_ptr() as usize);
                }
                self.style_texts_by_hash.entry(hash).or_default().push(value.clone());
                Ok(value)
            }
        }
    }

    /// Debug builds: asserts that `text`, a cell's text longer than [`values::cells::SHORT_TEXT`], is a value [`Reader::shared_value`] made, which
    /// the reader holds for the whole read, so that the address a row's key names it by is never freed and never taken by another text. A
    /// new kind of cell that holds a long text of any other making fails here, in every test that reads one.
    #[cfg(debug_assertions)]
    pub(crate) fn assert_shared_long(&self, text: &str) {
        debug_assert!(
            self.shared_long.contains(&(text.as_ptr() as usize)),
            "a cell of a text row holds a text of {} bytes that is not a shared value",
            text.len()
        );
    }

    /// The one list a style's tab stops are shared as, made when the style is read: a list equal to one an earlier style holds is that list,
    /// found by a hash of its stops and then by comparing them, so equal lists are one list and two lists that are not the same list are
    /// different ones. A shape-style pair then compares the lists it shows by identity (`styling::sheets::same_tabs`) and reads no stop, however many
    /// stops (up to `styling::styles::MOST_TABS`) the styles hold; the walk is made here, for each style read, and its stops are counted
    /// ([`crate::ReadWork::tab_stops_walked`]).
    pub(crate) fn shared_tabs(&mut self, tabs: Vec<Tab>) -> Rc<[Tab]> {
        let hash = tab_hash(&tabs);
        // The hash walks the stops once, and each list of the same hash and length is walked once to compare it.
        let mut walked = tabs.len();
        let mut same = None;
        for list in self.tab_lists_by_hash.get(&hash).map_or(&[][..], Vec::as_slice) {
            if list.len() != tabs.len() {
                continue;
            }
            walked = walked.saturating_add(tabs.len());
            if **list == *tabs {
                same = Some(Rc::clone(list));
                break;
            }
        }
        self.report.work.tab_stops_walked = self.report.work.tab_stops_walked.saturating_add(walked as u64);
        match same {
            Some(list) => list,
            None => {
                let made: Rc<[Tab]> = Rc::from(tabs);
                self.tab_lists_by_hash.entry(hash).or_default().push(Rc::clone(&made));
                made
            }
        }
    }

    /// Takes `n` bytes of text from the document's total ([`Limits::max_text_bytes`]), and the items they stand for, before the text is made.
    pub(crate) fn take_text(&mut self, n: usize) -> Result<(), OdgError> {
        match self.text_left.checked_sub(n) {
            Some(left) => {
                self.text_left = left;
                self.report.work.text_bytes = self.report.work.text_bytes.saturating_add(n as u64);
                self.take_bytes(n)
            }
            None => Err(OdgError::Limit { kind: LimitKind::TextBytes, max: self.limits.max_text_bytes as u64 }),
        }
    }

    /// Takes `n` cells from the document's total, and [`ITEMS_PER_CELL`] items for each, before they are stored.
    pub(crate) fn take_cells(&mut self, n: usize) -> Result<(), OdgError> {
        match self.cells_left.checked_sub(n) {
            Some(left) => {
                self.cells_left = left;
                self.report.stats.cells = self.report.stats.cells.saturating_add(n);
                self.take_items(n.saturating_mul(ITEMS_PER_CELL))
            }
            None => Err(OdgError::Limit { kind: LimitKind::Cells, max: self.limits.max_cells as u64 }),
        }
    }

    /// What is left of the items a read may take: the room a decode of something the codec reads is given to spend, before it builds anything.
    pub(crate) fn items_room(&self) -> usize {
        self.items_left
    }

    /// Counts `n` cells against the document's cells and the figures of the read, and takes no items: for the cells of a sheet the codec decoded, which charged its own
    /// items and bytes ([`Reader::take_cells`] takes [`ITEMS_PER_CELL`] besides).
    pub(crate) fn count_cells(&mut self, n: usize) -> Result<(), OdgError> {
        match self.cells_left.checked_sub(n) {
            Some(left) => {
                self.cells_left = left;
                self.report.stats.cells = self.report.stats.cells.saturating_add(n);
                Ok(())
            }
            None => Err(OdgError::Limit { kind: LimitKind::Cells, max: self.limits.max_cells as u64 }),
        }
    }

    /// Counts `n` shapes against the document's shapes, and takes no items (see [`Reader::count_cells`]).
    pub(crate) fn count_shapes(&mut self, n: usize) -> Result<(), OdgError> {
        match self.shapes_left.checked_sub(n) {
            Some(left) => {
                self.shapes_left = left;
                Ok(())
            }
            None => Err(OdgError::Limit { kind: LimitKind::Shapes, max: self.limits.max_shapes as u64 }),
        }
    }

    /// Takes one shape from the document's total, before it is built.
    pub(crate) fn take_shape(&mut self) -> Result<(), OdgError> {
        match self.shapes_left.checked_sub(1) {
            Some(left) => {
                self.shapes_left = left;
                self.take_items(cost::SHAPE)
            }
            None => Err(OdgError::Limit { kind: LimitKind::Shapes, max: self.limits.max_shapes as u64 }),
        }
    }

    pub(crate) fn saw_element(&mut self) {
        self.report.work.elements = self.report.work.elements.saturating_add(1);
    }

    /// `n` elements and attributes a decode of the codec read, counted as the tree they were (the figure a save's memory estimate goes by).
    pub(crate) fn saw_elements(&mut self, n: u64) {
        self.report.work.elements = self.report.work.elements.saturating_add(n);
    }

    pub(crate) fn saw_attrs(&mut self, n: usize) {
        self.report.work.attributes = self.report.work.attributes.saturating_add(n as u64);
    }

    pub(crate) fn style_step(&mut self) {
        self.report.work.style_steps = self.report.work.style_steps.saturating_add(1);
    }

    pub(crate) fn path_units(&mut self, n: usize) {
        self.report.work.path_units = self.report.work.path_units.saturating_add(n as u64);
    }

    pub(crate) fn text_units(&mut self, n: usize) {
        self.report.work.text_units = self.report.work.text_units.saturating_add(n as u64);
    }

    /// `n` bytes of a style name hashed to look a list style or a font face up by name.
    pub(crate) fn name_bytes(&mut self, n: usize) {
        self.report.work.name_bytes = self.report.work.name_bytes.saturating_add(n as u64);
    }

    /// `n` steps of the search for rings among the connectors that name connectors.
    pub(crate) fn ring_steps(&mut self, n: u64) {
        self.report.work.ring_steps = self.report.work.ring_steps.saturating_add(n);
    }

    /// `n` more style values parsed.
    pub(crate) fn value_parses(&mut self, n: u64) {
        self.report.work.value_parses = self.report.work.value_parses.saturating_add(n);
    }

    /// `n` levels of a list style visited to choose the one a list's depth names.
    pub(crate) fn list_levels(&mut self, n: u64) {
        self.report.work.list_levels = self.report.work.list_levels.saturating_add(n);
    }

    /// `n` bytes of two cells' texts compared one by one.
    pub(crate) fn compared_bytes(&mut self, n: usize) {
        self.report.work.compared_bytes = self.report.work.compared_bytes.saturating_add(n as u64);
    }

    /// `n` entries of a cell list visited by the search for a cell of the same name.
    pub(crate) fn cells_scanned(&mut self, n: usize) {
        self.report.work.cells_scanned = self.report.work.cells_scanned.saturating_add(n as u64);
    }

    /// A length read in `px`: warns once per document.
    pub(crate) fn saw_px(&mut self, length: values::units::Length) {
        if length.unit == values::units::LenUnit::Px {
            self.warn_once("length_in_px", || "a length is written in px, which is read as 1/96 inch".to_owned());
        }
    }

    /// The whole read (steps 1 to 5).
    fn read_drawing(&mut self, bytes: &[u8]) -> Result<Document, OdgError> {
        // A flat drawing is one XML document, read as the package that holds the same elements (`read/document/flat.rs`).
        if crate::Form::of(bytes) == crate::Form::Flat {
            return self.read_flat(bytes);
        }
        let mut drawing = drawing::open_package(self, bytes)?;
        drawing::read_meta(self, &mut drawing)?;
        drawing::read_docfile(self, &mut drawing)?;
        drawing::read_styles(self, &mut drawing)?;
        drawing::read_content(self, &mut drawing)?;
        drawing::assemble(self, &mut drawing)
    }

    /// The tree of `name`, one of the package's two tree parts, parsed now and counted.
    fn tree(&mut self, package: &mut Package, name: &str) -> Option<Result<El, OdgError>> {
        let mut work = diacraft_container::Work::default();
        // The reader's trees have a tighter item cap than the package layer's (`Limits::max_read_xml_nodes`).
        let mut limits = self.limits.clone();
        limits.container.xml.max_nodes = limits.container.xml.max_nodes.min(limits.max_read_xml_nodes);
        let tree = package.parse_tree(name, &limits, &mut work);
        self.report.work.package.xml_events = self.report.work.package.xml_events.saturating_add(work.xml_events);
        tree
    }

    /// The tree of a small part (`meta.xml`, `settings.xml`), parsed here: `None` when the package has none, or one larger than
    /// [`Limits::max_small_part_bytes`], which is left unread with a warning.
    fn small_part(&mut self, package: &Package, name: &'static str) -> Result<Option<El>, OdgError> {
        let Some(bytes) = package.part(name) else { return Ok(None) };
        let most = self.limits.max_small_part_bytes;
        if bytes.len() as u64 > most {
            self.warn("part_left_unread", || format!("{name} is larger than {most} bytes and was not read"));
            return Ok(None);
        }
        self.report.work.small_part_bytes = self.report.work.small_part_bytes.saturating_add(bytes.len() as u64);
        let mut work = diacraft_container::Work::default();
        let tree =
            xml::parse_counted(bytes, &self.limits.container.xml, &mut work).map_err(|error| OdgError::Xml { part: name.to_owned(), error })?;
        self.report.work.package.xml_events = self.report.work.package.xml_events.saturating_add(work.xml_events);
        Ok(Some(tree))
    }
}

/// Reads the drawing in `bytes` within `limits`, in this order:
///
/// 1. **The package** (`Package::read_kept`): the archive and the manifest. A package with no `content.xml` is `no_drawing_content`.
///    Every other file is inflated, each charged to the media budget before it is inflated, so that the model can keep it (step 6).
/// 2. **`meta.xml` and `settings.xml`**, under [`Limits::max_small_part_bytes`]: the generator, the drawing scale, and what the
///    model keeps of them.
/// 3. **`styles.xml`**: the font faces, the common and default styles with their dashes, markers, gradients and list styles, the automatic styles and
///    page layouts, the layer set and the master pages; then the root style, the style sheets and the background pages
///    of the master pages that hold shapes. Each style's values are parsed once, as the style is read, and the names it holds
///    are looked up once, when its part has been read (`StyleSet::resolve`).
/// 4. **`content.xml`**: its font faces and automatic styles, then each `draw:page` with its shapes. Beside the cells, the reader fills the model's
///    `odf` slots with what no cell reads and what cells only approximate, each charged before it is made; a style's values are made once and shared
///    by every shape that names it.
/// 5. **The document**: the pages in document order with `ID`s 0, 1, 2, ..., the background pages after them, the styles and the [`ShapeIndex`](crate::ShapeIndex),
///    checked once more against the model's caps.
/// 6. **What the model keeps beside the drawing** (`read/kept/keep.rs`): the font faces, the roots of the parts, `mimetype`, the manifest's rows, and
///    every package entry that no field reads, its bytes the package's own.
///
/// The trees of `styles.xml` and `content.xml` are each parsed once (`Package::parse_tree`, which looks them through for macros as [`Package::read`]
/// does) and dropped after their step, so that a read never holds both.
pub fn read(bytes: &[u8], limits: &Limits) -> Result<(Document, ReadReport), OdgError> {
    let (result, report) = read_partial(bytes, limits);
    result.map(|doc| (doc, report))
}

/// As [`read`], and the report is given whether or not the drawing was read: a refused file reports what the reader knew when it refused it.
pub fn read_partial(bytes: &[u8], limits: &Limits) -> (Result<Document, OdgError>, ReadReport) {
    let mut reader = Reader::new(limits);
    let result = reader.read_drawing(bytes).and_then(|mut doc| reader.derive_glue(&mut doc).map(|()| doc));
    let report = reader.finish();
    match result {
        Ok(doc) => match doc.check_limits() {
            Ok(()) => {
                // What the model holds, counted from the model, for the save's gate to compare the caller's model with later.
                let mut report = report;
                report.index.set_figures(crate::figures::of(&doc));
                (Ok(doc), report)
            }
            Err(e) => (Err(OdgError::Model(e)), report),
        },
        Err(e) => (Err(e), report),
    }
}

/// Measure selected native outputs after all markup edits, using the normal reader's coordinates and limits. Gives, beside the outputs or the refusal, the bytes the read inflated.
pub(crate) fn member_outputs(bytes: &[u8], limits: &Limits, wanted: MemberSelection) -> (Result<Vec<MemberOutput>, OdgError>, u64) {
    let mut r = Reader::new(limits);
    r.member_outputs = Some((wanted, Vec::new()));
    let result = r.read_drawing(bytes).and_then(|doc| doc.check_limits().map_err(OdgError::Model));
    let inflated = r.report.work.package.inflated;
    (result.map(|()| r.member_outputs.take().map(|(_, positions)| positions).unwrap_or_default()), inflated)
}

fn name_hash(name: &str) -> u64 {
    let mut hasher = std::hash::DefaultHasher::new();
    std::hash::Hash::hash(name, &mut hasher);
    std::hash::Hasher::finish(&hasher)
}

/// The hash a list of tab stops is found by (`Reader::shared_tabs`): its length, and each stop's position, unit and alignment. Every field
/// of a stop takes part, so that two lists that differ in one are, but for a collision, found apart; a collision is then settled by comparing
/// the lists, which is what makes the list shared by identity the list that was asked for.
fn tab_hash(tabs: &[Tab]) -> u64 {
    use std::hash::{Hash, Hasher};
    if crate::fault::collide() {
        return 0;
    }
    let mut hasher = std::hash::DefaultHasher::new();
    tabs.len().hash(&mut hasher);
    for tab in tabs {
        // `-0` and `0` are equal positions: one bit pattern for both.
        (tab.position.inches + 0.0).to_bits().hash(&mut hasher);
        (tab.position.unit as u8).hash(&mut hasher);
        tab.alignment.hash(&mut hasher);
    }
    hasher.finish()
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/odg/src/read/tests.rs"]
mod tests;
