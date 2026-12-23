//! What a document holds, counted from the document itself ([`Figures`]): its shapes, its cells and the bytes of text in them.
//!
//! The reader takes these figures of the model it made ([`crate::ReadCost`]), and a save takes them again of the model it is given, so that what the
//! caller's model grew by after the read is known before the file is read again. Both are this one walk, so the two figures are comparable.
//!
//! **Every byte a model can hold is in the walk**: the names and text of cells, rows, sections, shapes, pages, styles, masters and the document, the
//! attributes and elements a model keeps beside its fields, the pictures and themes, the colours and the fonts. The walk keeps a stack of the lists
//! still to walk, touches each shape, cell, row and node once, and is counted ([`Figures::steps`]).

mod records;

use std::collections::HashSet;
use std::sync::Arc;

use diacraft_doc::{
    Cell, Cells, Connects, Document, Ext, Held, Kept, Master, OdfDoc, OdfPage, OdfRow, OdfShape, OdfStyle, OdfText, OdfTextStyle, Passthrough,
    Placed, RawAttrs, RawElement, RawNode, Shape, ShapeList, Sheet, Style, TextPart,
};

/// The most levels of nested shape lists the walk follows: the model's own cap is 200 ([`diacraft_doc::MAX_SHAPE_DEPTH`]); past this the
/// document is one the walk will not count, and says so by saturating.
const MOST_DEPTH: usize = 1_024;

/// What a document holds, as the walk counts it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Figures {
    /// Shapes, groups and their members included.
    pub shapes: u64,
    /// Cells: those of the document's, pages', shapes' and styles' sheets, in their sections and rows too.
    pub cells: u64,
    /// Rows, sections, connections, styles, masters, and the attributes and nodes a model keeps beside its fields: what a model holds besides
    /// cells and shapes, each a small allocation of its own.
    pub nodes: u64,
    /// Bytes of text the model holds: in cells (formula, value, unit, error, extra text, and the cell's name), rows (name, local name, type),
    /// sections (name), names, the text of shapes, the attributes and nodes kept whole, the names and properties of the document, its styles and
    /// masters, the colours and the fonts.
    pub text_bytes: u64,
    /// Bytes of pictures and themes the model holds (a picture shown by many shapes is counted once).
    pub media_bytes: u64,
    /// The units the walk went through: shapes, cells, rows, nodes and text parts, each once.
    pub steps: u64,
}

impl Figures {
    fn text(&mut self, text: &str) {
        self.text_bytes = self.text_bytes.saturating_add(text.len() as u64);
    }

    fn opt(&mut self, text: Option<&Arc<str>>) {
        if let Some(t) = text {
            self.text(t);
        }
    }

    fn node(&mut self) {
        self.nodes = self.nodes.saturating_add(1);
        self.steps = self.steps.saturating_add(1);
    }

    /// The attributes a model keeps beside its fields: each a node, with its name and its value.
    fn raw(&mut self, attrs: &RawAttrs) {
        for (name, value) in attrs.iter() {
            self.node();
            self.text(name);
            self.text(value);
        }
    }

    /// The elements a model keeps whole, counted by a walk that holds the nodes still to be seen and nothing deeper than that (no recursion).
    fn passthrough(&mut self, kept: &Passthrough) {
        self.nodes(kept.iter().map(|p| &p.node));
    }

    /// An element kept whole, as [`Figures::passthrough`] counts its kin.
    fn element(&mut self, element: &RawElement) {
        self.node();
        self.text(&element.name);
        self.raw(&element.attrs);
        self.nodes(element.children.iter());
    }

    /// The nodes of `list` and everything in them, by the walk of [`Figures::passthrough`].
    fn nodes<'a>(&mut self, list: impl Iterator<Item = &'a RawNode>) {
        let mut stack: Vec<&RawNode> = list.collect();
        while let Some(node) = stack.pop() {
            self.node();
            match node {
                RawNode::Element(e) => {
                    self.text(&e.name);
                    self.raw(&e.attrs);
                    stack.extend(e.children.iter());
                }
                RawNode::Text(t) | RawNode::Comment(t) => self.text(t),
                RawNode::Pi { target, data } => {
                    self.text(target);
                    self.text(data);
                }
            }
        }
    }

    /// What an object keeps beside its fields, tagged by format: the attributes and nodes of a [`Kept`].
    fn kept(&mut self, kept: &Kept) {
        self.raw(&kept.raw);
        self.passthrough(&kept.kept);
    }

    /// An extension slot, whatever it holds: the slot is a node, its `odf` side is counted by `odf`, and the VSDX elements and the unknown `.diacraft` content by their own
    /// walks. A slot that holds nothing costs nothing (it is a null pointer). **Every slot of the model is counted here**, so that a model that holds a great deal in one is
    /// no smaller to the gate than one that holds it in a field (without
    /// the slots, 12 masters of one shape with 100 MB of kept `ext` text come to 125 KB, and the save aborts).
    fn slot<T: Default + Clone + PartialEq>(&mut self, ext: &Ext<T>, odf: impl FnOnce(&mut Figures, &T)) {
        let Some(data) = ext.get() else { return };
        self.node();
        odf(self, &data.odf);
        for (key, kept) in &data.vsdx.0 {
            self.node();
            self.text(key);
            self.kept(kept);
        }
        self.kept(&data.native);
    }

    /// A slot that holds markup alone.
    fn kept_slot(&mut self, ext: &Ext<Kept>) {
        self.slot(ext, |f, kept| f.kept(kept));
    }

    /// A held value: its attributes and the nodes inside it (its stamp is a number).
    fn held(&mut self, held: &Held) {
        self.node();
        self.raw(&held.attrs);
        self.passthrough(&held.kept);
    }

    /// What a style a paragraph or run named holds.
    fn text_style(&mut self, style: &OdfTextStyle) {
        self.node();
        self.opt(style.name.as_ref());
        for value in &style.held {
            self.node();
            self.raw(&value.attrs);
            self.passthrough(&value.kept);
        }
    }

    fn odf_text(&mut self, text: &OdfText) {
        self.kept(&text.kept);
        for paragraph in &text.paragraphs {
            self.text_style(&paragraph.style);
            if let Some(element) = &paragraph.element {
                self.element(element);
            }
            for level in &paragraph.levels {
                self.node();
                for element in [&level.list, &level.item].into_iter().flatten() {
                    self.element(element);
                }
            }
            for run in &paragraph.runs {
                self.text_style(&run.style);
                if let Some(element) = &run.element {
                    self.element(element);
                }
            }
        }
    }

    fn odf_shape(&mut self, shape: &OdfShape) {
        self.kept(&shape.kept);
        self.opt(shape.style_name.as_ref());
        for held in &shape.held {
            self.held(held);
        }
        self.raw(&shape.units);
    }

    fn odf_row(&mut self, row: &OdfRow) {
        self.kept(&row.kept);
        self.opt(row.style_name.as_ref());
        if let Some(held) = &row.held {
            self.held(held);
        }
    }

    fn odf_page(&mut self, page: &OdfPage) {
        self.kept(&page.kept);
        self.opt(page.master_page.as_ref());
        self.opt(page.layout.as_ref());
        self.raw(&page.master_page_attrs);
        self.raw(&page.layout_props);
        if let Some(style) = &page.drawing_page_style {
            self.element(style);
        }
        self.raw(&page.units);
    }

    fn odf_style(&mut self, style: &OdfStyle) {
        self.kept(&style.kept);
        for t in [&style.name, &style.display_name, &style.parent, &style.family] {
            self.opt(t.as_ref());
        }
        self.raw(&style.unmapped);
        self.raw(&style.units);
        for held in &style.held {
            self.held(held);
        }
        for value in &style.text_held {
            self.node();
            self.raw(&value.attrs);
            self.passthrough(&value.kept);
        }
    }

    /// The document's own `.odg` data and its parts: the roots, the manifest's rows, `meta.xml`'s fields, `settings.xml`, the definitions (a fill image's bytes are media), the
    /// layer set and the other style families.
    fn odf_doc(&mut self, doc: &OdfDoc, pictures: &mut HashSet<usize>) {
        self.kept(&doc.kept);
        self.opt(doc.mimetype.as_ref());
        for (name, attrs) in doc.roots.iter().chain(doc.manifest_rows.iter()) {
            self.node();
            self.text(name);
            self.raw(attrs);
        }
        self.passthrough(&doc.meta);
        if let Some(settings) = &doc.settings {
            self.element(settings);
        }
        for definition in &doc.definitions {
            self.node();
            self.text(&definition.name);
            self.element(&definition.element);
            if let Some(bytes) = &definition.bytes
                && pictures.insert(Arc::as_ptr(bytes).cast::<u8>() as usize)
            {
                self.media_bytes = self.media_bytes.saturating_add(bytes.len() as u64);
            }
        }
        for layer in &doc.layers {
            self.element(layer);
        }
        for style in &doc.styles {
            self.node();
            self.text(&style.family);
            self.text(&style.name);
            self.element(&style.element);
        }
    }

    /// One node of a text, the way the kept ones are counted: a part is a step, and what a kept part holds is walked.
    fn text_part(&mut self, part: &TextPart) {
        self.steps = self.steps.saturating_add(1);
        match part {
            TextPart::Chars(chars) => self.text_bytes = self.text_bytes.saturating_add(chars.len() as u64),
            TextPart::Fld { text, .. } => self.text_bytes = self.text_bytes.saturating_add(text.len() as u64),
            TextPart::Raw(node) => self.nodes(std::iter::once(node)),
            TextPart::OdfRaw(node) | TextPart::NativeRaw(node) => self.nodes(std::iter::once(&**node)),
            TextPart::Cp(_) | TextPart::Pp(_) | TextPart::Tp(_) => {}
        }
    }

    fn cell(&mut self, cell: &Cell) {
        self.cells = self.cells.saturating_add(1);
        self.steps = self.steps.saturating_add(1);
        let held = cell.formula.text().map_or(0, str::len)
            + cell.value.as_ref().map_or(0, |v| v.text().len())
            + cell.unit.as_deref().map_or(0, str::len)
            + cell.error.as_deref().map_or(0, str::len)
            + cell.text().map_or(0, str::len);
        self.text_bytes = self.text_bytes.saturating_add(held as u64);
        self.raw(&cell.raw);
        if let Some(extra) = &cell.extra {
            self.passthrough(&extra.passthrough);
            self.kept_slot(&extra.ext);
        }
    }

    fn cells(&mut self, cells: &Cells) {
        for (name, cell) in cells.iter() {
            self.text(name.as_str());
            self.cell(cell);
        }
    }

    fn sheet(&mut self, sheet: &Sheet) {
        self.cells(&sheet.cells);
        self.raw(&sheet.raw);
        self.passthrough(&sheet.passthrough);
        self.kept_slot(&sheet.ext);
        for section in &sheet.sections {
            self.node();
            self.text(section.name.as_str());
            self.cells(&section.cells);
            self.raw(&section.raw);
            self.passthrough(&section.passthrough);
            self.kept_slot(&section.ext);
            for row in section.rows.iter() {
                self.node();
                self.opt(row.name.as_ref());
                self.opt(row.local_name.as_ref());
                self.opt(row.row_type.as_ref());
                self.cells(&row.cells);
                self.raw(&row.raw);
                self.passthrough(&row.passthrough);
                self.slot(&row.ext, |f, odf| f.odf_row(odf));
            }
        }
    }

    fn connects(&mut self, connects: &Connects) {
        for c in connects {
            self.node();
            self.opt(c.from_cell.as_ref());
            self.opt(c.to_cell.as_ref());
            self.raw(&c.raw);
            self.kept_slot(&c.ext);
        }
    }

    fn shape(&mut self, shape: &Shape, pictures: &mut HashSet<usize>) {
        self.shapes = self.shapes.saturating_add(1);
        self.steps = self.steps.saturating_add(1);
        self.sheet(&shape.sheet);
        self.opt(shape.name.as_ref());
        self.opt(shape.name_u.as_ref());
        self.opt(shape.data1.as_ref());
        self.opt(shape.data2.as_ref());
        self.opt(shape.data3.as_ref());
        self.raw(&shape.raw);
        self.passthrough(&shape.passthrough);
        self.slot(&shape.ext, |f, odf| f.odf_shape(odf));
        if let Some(foreign) = &shape.foreign {
            self.node();
            self.raw(&foreign.attrs);
            self.opt(foreign.rel_id.as_ref());
            self.opt(foreign.text.as_ref());
            self.passthrough(&foreign.passthrough);
            self.kept_slot(&foreign.ext);
            if let Some(picture) = &foreign.picture
                && pictures.insert(Arc::as_ptr(picture) as usize)
            {
                self.text(&picture.part);
                self.text(&picture.content_type);
                self.media_bytes = self.media_bytes.saturating_add(picture.bytes.len() as u64);
            }
        }
        if let Some(text) = &shape.text {
            for part in &text.parts {
                self.text_part(part);
            }
            self.slot(&text.ext, |f, odf| f.odf_text(odf));
        }
    }

    /// The shapes of a list and of the lists inside them: a stack of the lists still to walk, as deep as the shapes nest. `false` for a list nested
    /// deeper than the walk follows.
    fn shapes_of(&mut self, shapes: &ShapeList, pictures: &mut HashSet<usize>) -> bool {
        let mut stack: Vec<(&ShapeList, usize)> = vec![(shapes, 0)];
        while let Some((list, at)) = stack.pop() {
            let Some(shape) = list.get(at) else { continue };
            stack.push((list, at + 1));
            self.shape(shape, pictures);
            if !shape.children.is_empty() {
                if stack.len() >= MOST_DEPTH {
                    return false;
                }
                stack.push((&shape.children, 0));
            }
        }
        true
    }

    fn style(&mut self, style: &Style) {
        self.node();
        self.opt(style.name.as_ref());
        self.opt(style.name_u.as_ref());
        self.sheet(&style.sheet);
        self.raw(&style.raw);
        self.passthrough(&style.passthrough);
        self.slot(&style.ext, |f, odf| f.odf_style(odf));
    }

    fn master(&mut self, master: &Master, pictures: &mut HashSet<usize>) -> bool {
        self.node();
        for t in [&master.name, &master.name_u, &master.unique_id, &master.rel_id, &master.icon] {
            self.opt(t.as_ref());
        }
        self.sheet(&master.sheet);
        self.connects(&master.connects);
        self.raw(&master.raw);
        self.passthrough(&master.passthrough);
        self.kept_slot(&master.ext);
        self.opt(master.part_name.as_ref());
        self.shapes_of(&master.shapes, pictures)
    }

    fn document_tables(&mut self, doc: &Document) {
        self.sheet(&doc.sheet);
        self.text(&doc.title);
        let p = &*doc.props;
        for t in [
            &p.subject,
            &p.creator,
            &p.last_modified_by,
            &p.keywords,
            &p.description,
            &p.category,
            &p.company,
            &p.manager,
            &p.hyperlink_base,
            &p.app_version,
            &p.created,
            &p.modified,
            &p.last_printed,
            &p.language,
        ] {
            self.opt(t.as_ref());
        }
    }

    fn document_styles(&mut self, doc: &Document, pictures: &mut HashSet<usize>) {
        for style in doc.styles.iter() {
            self.style(style);
        }
        for theme in doc.themes.iter() {
            self.node();
            self.text(&theme.part);
            self.media_bytes = self.media_bytes.saturating_add(theme.bytes.len() as u64);
        }
        for colour in doc.colors.iter() {
            self.node();
            self.text(&colour.rgb);
        }
        for face in doc.fonts.iter() {
            self.node();
            self.text(&face.name_u);
            self.raw(&face.raw);
            self.kept_slot(&face.ext);
        }
        for prop in &doc.props.custom {
            self.node();
            self.text(&prop.name);
            self.text(&prop.value_type);
            self.text(&prop.value);
            self.raw(&prop.raw);
        }
        self.slot(&doc.ext, |f, odf| f.odf_doc(odf, pictures));
    }

    fn document_parts(&mut self, doc: &Document, pictures: &mut HashSet<usize>) {
        for part in doc.parts.iter() {
            self.node();
            self.text(&part.name);
            self.text(&part.media_type);
            self.raw(&part.manifest);
            for rel in part.rels.iter() {
                self.node();
                for t in [&rel.source, &rel.id, &rel.kind, &rel.target] {
                    self.text(t);
                }
            }
            if pictures.insert(Arc::as_ptr(&part.bytes).cast::<u8>() as usize) {
                self.media_bytes = self.media_bytes.saturating_add(part.bytes.len() as u64);
            }
        }
    }

    fn document_vsdx(&mut self, doc: &Document) {
        if let Some(held) = &doc.vsdx {
            for rel in &held.rels {
                self.node();
                for t in [&rel.source, &rel.id, &rel.kind, &rel.target] {
                    self.text(t);
                }
            }
            for row in &held.content_types {
                self.node();
                match row {
                    diacraft_doc::ContentTypeRow::Default { extension, content_type } => {
                        self.text(extension);
                        self.text(content_type);
                    }
                    diacraft_doc::ContentTypeRow::Override { part, content_type } => {
                        self.text(part);
                        self.text(content_type);
                    }
                }
            }
            for (name, kept) in &held.props_rest {
                self.node();
                self.text(name);
                self.kept(kept);
            }
            if let Some(windows) = &held.windows {
                self.element(windows);
            }
        }
    }

    fn document_kept(&mut self, doc: &Document) {
        self.passthrough(&doc.passthrough);
        if let Some(kept) = &doc.diacraft {
            self.passthrough(&Passthrough::from_nodes(vec![Placed { after: 0, node: RawNode::Element((**kept).clone()) }]));
        }
    }

    fn document_masters(&mut self, doc: &Document, pictures: &mut HashSet<usize>) -> bool {
        for master in doc.masters.iter() {
            if !self.master(master, pictures) {
                return false;
            }
        }
        true
    }

    fn document_pages(&mut self, doc: &Document, pictures: &mut HashSet<usize>) -> bool {
        for page in doc.pages.iter() {
            self.sheet(&page.sheet);
            self.text(&page.name);
            self.opt(page.name_u.as_ref());
            self.opt(page.rel_id.as_ref());
            self.raw(&page.raw);
            self.passthrough(&page.passthrough);
            self.slot(&page.ext, |f, odf| f.odf_page(odf));
            self.opt(page.part_name.as_ref());
            self.connects(&page.connects);
            if !self.shapes_of(&page.shapes, pictures) {
                return false;
            }
        }
        true
    }

    /// The figures saturated, for a document nested deeper than the walk follows: any comparison with it is a refusal.
    fn saturated() -> Figures {
        let most = u64::MAX / 4;
        Figures { shapes: most, cells: most, nodes: most, text_bytes: most, media_bytes: most, steps: 0 }
    }
}

/// The figures of `masters` alone, counted as [`of`] counts them (a picture shown by many shapes is counted once, over all the masters): what a writer that makes trees of
/// the masters' bodies knows before it makes them. `saturated` for masters nested deeper than the walk follows.
pub(crate) fn of_masters<'a>(masters: impl IntoIterator<Item = &'a Arc<Master>>) -> Figures {
    let mut figures = Figures::default();
    let mut pictures: HashSet<usize> = HashSet::new();
    for master in masters {
        if !figures.master(master, &mut pictures) {
            return Figures::saturated();
        }
    }
    figures
}

/// The figures of `shapes` and the shapes under them, counted as [`of_masters`] counts them.
pub(crate) fn of_shapes<'a>(shapes: impl IntoIterator<Item = &'a Arc<Shape>>) -> Figures {
    let mut figures = Figures::default();
    let mut pictures: HashSet<usize> = HashSet::new();
    for shape in shapes {
        figures.shape(shape, &mut pictures);
        if !figures.shapes_of(&shape.children, &mut pictures) {
            return Figures::saturated();
        }
    }
    figures
}

/// The figures of one sheet.
pub(crate) fn of_sheet(sheet: &Sheet) -> Figures {
    let mut figures = Figures::default();
    figures.sheet(sheet);
    figures
}

/// The figures of `doc`.
pub fn of(doc: &Document) -> Figures {
    let mut figures = Figures::default();
    let mut pictures: HashSet<usize> = HashSet::new();
    figures.document_tables(doc);
    figures.document_styles(doc, &mut pictures);
    figures.document_parts(doc, &mut pictures);
    figures.document_vsdx(doc);
    figures.document_kept(doc);
    figures.document_records(doc, &mut pictures);
    if !figures.document_masters(doc, &mut pictures) || !figures.document_pages(doc, &mut pictures) {
        return Figures::saturated();
    }
    figures
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/odg/src/figures/tests.rs"]
mod tests;
