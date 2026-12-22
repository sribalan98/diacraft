//! What prices shapes: the formulas it has priced already, by the pointer each is shared by.

use super::{ARC, FORMULA_TREE, NODE_BYTES};
use diacraft_doc::{
    Cell, CellName, Ext, ExtData, ForeignData, FormulaSlot, Kept, Media, OdfRow, OdfShape, Part, Rel, Row, Section, Shape, Sheet, Text, TextPart,
    VsdxRest,
};
use std::collections::{HashMap, HashSet};
use std::mem::size_of;
use std::sync::Arc;

/// What a map of cells costs for each cell besides the cell itself: the node's share of the entry.
const MAP_ENTRY: u64 = 24;

/// What prices shapes: the formulas and allocations it has priced already, by the pointer each is shared by. A formula is behind an `Arc` and the reader gives
/// every cell that has the same text one (`cells::Forms`), so a drawing of 350,000 shapes whose cells hold `Width*0.5` holds that tree once; a formula nobody else
/// shares is priced in full, at the tree's cost (about 25 times its text, the reader's own measure), whatever the hostile text.
#[derive(Default)]
pub(crate) struct Sizer {
    formulas: HashSet<usize>,
    /// The sections whose formulas [`Sizer::share`] has marked, by pointer: a section the copies of a shape share is marked once.
    shared: HashSet<usize>,
    /// The sections the pricing of the versions an edit replaced ([`Sizer::sheet_beside`] with a next version) has priced, by pointer: a section the copies of a shape
    /// share is one allocation, priced once (ten thousand connectors that share a route of 4,000 rows, routed again, would price it ten thousand times).
    priced: HashSet<usize>,
    /// The foreign objects priced or held by the next version, by the pointer of their `Arc`: each allocation once.
    foreigns: HashSet<usize>,
    /// The picture records priced or held by the next version, by the pointer of their `Arc`: each allocation once.
    pictures: HashSet<usize>,
    /// What was charged for the bytes of pictures and document parts, by the pointer of their `Arc<[u8]>`: one buffer is one allocation, whichever of the two
    /// holds it, and 0 for one marked as held by the next version.
    blobs: HashMap<usize, u64>,
}

impl Sizer {
    /// The bytes a cell holds: itself, its name's entry in its map, its text, and its formula's tree unless that tree is one already priced.
    pub(super) fn cell(&mut self, name: &CellName, cell: &Cell) -> u64 {
        let formula = match &cell.formula {
            FormulaSlot::Local(f) if self.formulas.insert(Arc::as_ptr(f) as usize) => {
                (f.source.len() as u64).saturating_mul(FORMULA_TREE).saturating_add(NODE_BYTES)
            }
            _ => 0,
        };
        let value = cell.value.as_ref().map_or(0, |v| v.text().len() as u64);
        let unit = cell.unit.as_ref().map_or(0, |u| u.len() as u64);
        (size_of::<CellName>() as u64)
            .saturating_add(size_of::<Cell>() as u64)
            .saturating_add(MAP_ENTRY)
            .saturating_add(name.as_str().len() as u64)
            .saturating_add(formula)
            .saturating_add(value)
            .saturating_add(unit)
    }

    fn row(&mut self, row: &Row) -> u64 {
        let mut bytes = ARC + size_of::<Row>() as u64;
        for t in [&row.name, &row.local_name, &row.row_type] {
            bytes = bytes.saturating_add(t.as_ref().map_or(0, |t| t.len() as u64));
        }
        for (name, cell) in row.cells.iter() {
            bytes = bytes.saturating_add(self.cell(name, cell));
        }
        bytes = bytes.saturating_add(slot_bytes(&row.ext, |o: &OdfRow| kept_nodes(&o.kept) + u64::from(o.held.is_some())));
        bytes.saturating_add((row.raw.iter().count() as u64 + row.passthrough.iter().count() as u64).saturating_mul(NODE_BYTES))
    }

    pub(super) fn section(&mut self, section: &Section) -> u64 {
        crate::tally::io::row_looked_at(section.rows.len());
        let mut bytes = ARC + size_of::<Section>() as u64 + section.name.as_str().len() as u64;
        for (name, cell) in section.cells.iter() {
            bytes = bytes.saturating_add(self.cell(name, cell));
        }
        for row in section.rows.iter() {
            bytes = bytes.saturating_add(self.row(row));
        }
        bytes = bytes.saturating_add(slot_bytes(&section.ext, kept_nodes));
        bytes.saturating_add((section.raw.iter().count() as u64 + section.passthrough.iter().count() as u64).saturating_mul(NODE_BYTES))
    }

    /// What a sheet holds: every cell, row and section, and the attributes and nodes it keeps.
    pub(crate) fn sheet(&mut self, sheet: &Sheet) -> u64 {
        self.sheet_beside(sheet, None)
    }

    /// [`Sizer::sheet`] of a version of a shape that the next one replaced, whose sheet is `kept`: less the sections `kept` holds behind the same pointer (the next version
    /// holds those, and dropping this one frees none of them), and less a section this pricing has priced already (the copies of a shape share their sections, and a section
    /// is one allocation however many hold it). A move of ten thousand connectors that share a route of 4,000 rows would price the route for each of them, forty
    /// million rows for a step that holds their cells, and so charge the step thousands of times what it holds. With no `kept`, every section is priced, as [`Sizer::sheet`]
    /// prices a sheet.
    fn sheet_beside(&mut self, sheet: &Sheet, kept: Option<&Sheet>) -> u64 {
        let mut bytes = ARC + size_of::<Sheet>() as u64;
        for (name, cell) in sheet.cells.iter() {
            bytes = bytes.saturating_add(self.cell(name, cell));
        }
        let held: HashSet<usize> = kept.map(|k| k.sections.iter().map(|section| Arc::as_ptr(section) as usize).collect()).unwrap_or_default();
        for section in sheet.sections.iter() {
            let at = Arc::as_ptr(section) as usize;
            if kept.is_some() && (held.contains(&at) || !self.priced.insert(at)) {
                continue;
            }
            bytes = bytes.saturating_add(self.section(section));
        }
        bytes = bytes.saturating_add(slot_bytes(&sheet.ext, kept_nodes));
        bytes.saturating_add((sheet.raw.iter().count() as u64 + sheet.passthrough.iter().count() as u64).saturating_mul(NODE_BYTES))
    }

    /// What one shape holds in memory, **its own and not its members'**: the shape, its sheet with every cell, row and section, its text, its data and the
    /// attributes and nodes it keeps.
    pub(crate) fn shape(&mut self, shape: &Shape) -> u64 {
        self.shape_beside(shape, None)
    }

    /// [`Sizer::shape`], less the sections the sheet of `kept` (the next version's) holds behind the same pointer ([`Sizer::sheet_beside`]), and less the foreign
    /// object and picture it shows behind the same pointer.
    pub(super) fn shape_beside(&mut self, shape: &Shape, kept: Option<&Shape>) -> u64 {
        let mut bytes = ARC + size_of::<Shape>() as u64;
        for t in [&shape.name, &shape.name_u] {
            bytes = bytes.saturating_add(t.as_ref().map_or(0, |t| t.len() as u64));
        }
        for t in [&shape.data1, &shape.data2, &shape.data3] {
            bytes = bytes.saturating_add(t.as_ref().map_or(0, |t| t.len() as u64));
        }
        bytes = bytes.saturating_add(self.sheet_beside(&shape.sheet, kept.map(|k| k.sheet.as_ref())));
        bytes = bytes.saturating_add(shape.text.as_ref().map_or(0, |t| text_bytes(t)));
        bytes = bytes.saturating_add(self.foreign_beside(shape.foreign.as_ref(), kept.and_then(|k| k.foreign.as_ref())));
        // The slot of the shape's `.odg` and VSDX data: the markup the `.odg` reader keeps for the shape is there and not in `raw`.
        bytes = bytes.saturating_add(slot_bytes(&shape.ext, |o: &OdfShape| kept_nodes(&o.kept) + o.held.len() as u64 + o.units.len() as u64));
        bytes.saturating_add((shape.raw.iter().count() as u64 + shape.passthrough.iter().count() as u64).saturating_mul(NODE_BYTES))
    }

    /// What a foreign object holds: the object, its names, the markup it keeps and its picture, unless `kept` (the next version) holds the same allocations.
    fn foreign_beside(&mut self, foreign: Option<&Arc<ForeignData>>, kept: Option<&Arc<ForeignData>>) -> u64 {
        let Some(foreign) = foreign else { return 0 };
        if let Some(kept) = kept {
            self.mark_foreign(kept);
            if Arc::ptr_eq(foreign, kept) {
                return 0;
            }
        }
        if !self.foreigns.insert(Arc::as_ptr(foreign) as usize) {
            return 0;
        }
        let mut bytes = ARC + size_of::<ForeignData>() as u64;
        for t in [&foreign.rel_id, &foreign.text] {
            bytes = bytes.saturating_add(t.as_ref().map_or(0, |t| t.len() as u64));
        }
        bytes = bytes.saturating_add((foreign.attrs.iter().count() as u64 + foreign.passthrough.iter().count() as u64).saturating_mul(NODE_BYTES));
        bytes = bytes.saturating_add(slot_bytes(&foreign.ext, kept_nodes));
        if let Some(media) = &foreign.picture {
            bytes = bytes.saturating_add(self.picture(media));
        }
        bytes
    }

    /// Marks a foreign object, its picture record and the picture's bytes as held by the next version: none of them is charged to the version it replaced.
    fn mark_foreign(&mut self, foreign: &Arc<ForeignData>) {
        self.foreigns.insert(Arc::as_ptr(foreign) as usize);
        if let Some(media) = &foreign.picture {
            self.pictures.insert(Arc::as_ptr(media) as usize);
            self.blobs.entry(blob_address(&media.bytes)).or_insert(0);
        }
    }

    /// Marks the foreign object and picture of `shape` as held, as the `.odg` save's walk marks the drawing it is given.
    pub(super) fn share_shape(&mut self, shape: &Shape) {
        if let Some(foreign) = &shape.foreign {
            self.mark_foreign(foreign);
        }
    }

    /// What a picture record holds: the record, its names and its bytes, each allocation once.
    fn picture(&mut self, media: &Arc<Media>) -> u64 {
        let mut bytes = 0u64;
        if self.pictures.insert(Arc::as_ptr(media) as usize) {
            bytes = bytes
                .saturating_add(ARC + size_of::<Media>() as u64)
                .saturating_add(media.part.len() as u64)
                .saturating_add(media.content_type.len() as u64);
        }
        bytes.saturating_add(self.blob(&media.bytes))
    }

    /// What a byte buffer holds, once for the allocation behind it: the bytes themselves and their `Arc` header. Its price goes in the map of buffers, where a
    /// buffer marked as held or priced already costs nothing.
    fn blob(&mut self, data: &Arc<[u8]>) -> u64 {
        let at = blob_address(data);
        if self.blobs.contains_key(&at) {
            return 0;
        }
        let bytes = ARC.saturating_add(data.len() as u64);
        self.blobs.insert(at, bytes);
        bytes
    }

    /// How many buffers this pricing charged for: the ones whose price in the map is not 0.
    pub(super) fn charged(&self) -> usize {
        self.blobs.values().filter(|&bytes| *bytes > 0).count()
    }

    /// Takes back what was charged for `data` and takes it out of the map: 0 when nothing was charged for it.
    pub(super) fn take_back(&mut self, data: &Arc<[u8]>) -> u64 {
        self.blobs.remove(&blob_address(data)).unwrap_or(0)
    }

    /// Marks the bytes of one part as held by the next version.
    pub(super) fn share_part(&mut self, part: &Part) {
        self.blobs.entry(blob_address(&part.bytes)).or_insert(0);
    }

    /// What a part holds: the part, its names, the markup it keeps, its relationships and its bytes, each allocation once.
    pub(super) fn part(&mut self, part: &Part) -> u64 {
        let mut bytes = ARC + size_of::<Part>() as u64;
        for t in [&part.name, &part.media_type] {
            bytes = bytes.saturating_add(t.len() as u64);
        }
        bytes = bytes.saturating_add((part.manifest.iter().count() as u64).saturating_mul(NODE_BYTES));
        if !part.rels.is_empty() {
            bytes = bytes.saturating_add(ARC + (part.rels.len() as u64).saturating_mul(size_of::<Rel>() as u64 + NODE_BYTES));
            for rel in part.rels.iter() {
                for t in [&rel.source, &rel.id, &rel.kind, &rel.target] {
                    bytes = bytes.saturating_add(t.len() as u64);
                }
            }
        }
        bytes.saturating_add(self.blob(&part.bytes))
    }
}

// ---- what an edit leaves in the history -------------------------------------------------------------------------------------------------

impl Sizer {
    /// Marks the formulas of `sheet` as priced: they are shared with a shape that holds them still, so what holds the same trees besides is not charged for them.
    pub(super) fn share(&mut self, sheet: &Sheet) {
        let mut mark = |cell: &Cell| {
            if let FormulaSlot::Local(f) = &cell.formula {
                self.formulas.insert(Arc::as_ptr(f) as usize);
            }
        };
        for cell in sheet.cells.values() {
            mark(cell);
        }
        for section in &sheet.sections {
            // A section met before was marked then: the copies of a shape share their sections, and are marked once.
            if !self.shared.insert(Arc::as_ptr(section) as usize) {
                continue;
            }
            crate::tally::io::row_looked_at(section.rows.len());
            for cell in section.cells.values() {
                mark(cell);
            }
            for row in section.rows.iter() {
                for cell in row.cells.values() {
                    mark(cell);
                }
            }
        }
    }
}

/// The address of a byte buffer's allocation.
fn blob_address(data: &Arc<[u8]>) -> usize {
    Arc::as_ptr(data).cast::<u8>().addr()
}

/// The attributes and the nodes a [`Kept`] holds, as the walk counts them (the top level of each, as it counts `raw` and `passthrough`).
fn kept_nodes(kept: &Kept) -> u64 {
    kept.raw.iter().count() as u64 + kept.kept.iter().count() as u64
}

/// What an extension slot holds in memory: none for a slot that holds nothing, and for one that does the allocation behind its pointer and a node for
/// each attribute and element of each side, the VSDX elements and a newer build's content among them. `own` is the nodes the ODF side holds besides its kept markup.
fn slot_bytes<T: Default + Clone + PartialEq>(ext: &Ext<T>, odf_nodes: impl Fn(&T) -> u64) -> u64 {
    ext.get().map_or(0, |d: &ExtData<T>| {
        let vsdx = |rest: &VsdxRest| rest.0.iter().map(|(_, k)| 1 + kept_nodes(k)).fold(0u64, u64::saturating_add);
        let nodes = odf_nodes(&d.odf).saturating_add(vsdx(&d.vsdx)).saturating_add(kept_nodes(&d.native));
        (ARC + size_of::<ExtData<T>>() as u64).saturating_add(nodes.saturating_mul(NODE_BYTES))
    })
}

/// What the text of a shape holds: **each part is a [`TextPart`] of its own** (`size_of::<TextPart>()` bytes in the vector, whatever the part says), and a text
/// edit clones the whole vector. A run of characters and a field also hold their text behind an `Arc`; a kept node is an allocation of its own.
fn text_bytes(text: &Text) -> u64 {
    text.parts
        .iter()
        .map(|p| {
            (size_of::<TextPart>() as u64).saturating_add(match p {
                TextPart::Chars(c) => ARC + c.len() as u64,
                TextPart::Fld { text, .. } => ARC + text.len() as u64,
                TextPart::Raw(_) | TextPart::OdfRaw(_) | TextPart::NativeRaw(_) => NODE_BYTES,
                _ => 0,
            })
        })
        .fold(ARC, u64::saturating_add)
}

#[cfg(test)]
#[path = "../../../../../../../unit-tests/crates/engine/src/io/formats/odgfile/hold/sizer/tests.rs"]
mod tests;
