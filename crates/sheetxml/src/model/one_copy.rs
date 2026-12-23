//! **A model read from a file that was written from a drawing holds the drawing's own allocations wherever the two are equal**, so that the two are held once, and what differs.
//!
//! A save reads the file it made back, and a reader builds a model of its own, so without this a session holds the drawing twice from the first save on (the model of the file is the **baseline**
//! that the next save compares the drawing with), and a save needs the room of a second drawing while it checks its file. [`hold_once`] walks both models once and puts the drawing's own shape,
//! page, master and style in the place of each that is equal, and for one that differs its own members, sheet, sections and text; [`hold_shapes_once`] does so for one list of shapes, which a
//! reader asks for each page as soon as it is read.
//!
//! **What is equal is equal in every field and is written alike.** `==` does not look at the order the cells of a place were read in, which a writer writes them in
//! ([`Cells::same_read_order`]), so that is asked besides. The two records of a kind are taken apart field by field, so that a field added to the model is one the compiler asks about here.
//! A model that shares is the model it was, to everything that reads it.

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_doc::{CellPlace, Cells, Document, Master, Page, Section, Shape, ShapeList, SharedVec, Sheet, Style};

/// The sheets and sections that [`hold_shapes_once`] put in the place of a read one, by the address the read one had: what a reader's table of the units it has met is to hold in their place.
#[derive(Default)]
pub struct Twins {
    pub(crate) sheets: HashMap<usize, Arc<Sheet>>,
    pub(crate) sections: HashMap<usize, Arc<Section>>,
}

/// One walk of two models: with the twins it finds, when they are asked for.
struct Walk<'t> {
    twins: Option<&'t mut Twins>,
}

impl Walk<'_> {
    /// Shares the shapes of a list, each with the one of its `ID`.
    fn shapes(&mut self, read: &mut ShapeList, held: &ShapeList) {
        share_list(read, held, |shape| shape.id, &mut |shape, other| self.shape(shape, other));
    }

    /// Shares a page: what it holds, and the page itself when all of it is the held page's.
    fn page(&mut self, read: &mut Arc<Page>, held: &Arc<Page>) {
        let Some(page) = Arc::get_mut(read) else { return };
        self.shapes(&mut page.shapes, &held.shapes);
        self.sheet(&mut page.sheet, &held.sheet);
        take(&mut page.connects, &held.connects);
        let Page { id, name, name_u, background, back_page, rel_id, sheet, shapes, connects, raw, passthrough, ext, part_name } = &*page;
        let same = *id == held.id
            && *name == held.name
            && *name_u == held.name_u
            && *background == held.background
            && *back_page == held.back_page
            && *rel_id == held.rel_id
            && Arc::ptr_eq(sheet, &held.sheet)
            && same_shapes(shapes, &held.shapes)
            && *connects == held.connects
            && *raw == held.raw
            && *passthrough == held.passthrough
            && *ext == held.ext
            && *part_name == held.part_name;
        if same {
            *read = Arc::clone(held);
        }
    }

    /// Shares a master, as [`Walk::page`] shares a page.
    fn master(&mut self, read: &mut Arc<Master>, held: &Arc<Master>) {
        let Some(master) = Arc::get_mut(read) else { return };
        self.shapes(&mut master.shapes, &held.shapes);
        self.sheet(&mut master.sheet, &held.sheet);
        take(&mut master.connects, &held.connects);
        let Master { id, name, name_u, unique_id, pattern_flags, rel_id, icon, sheet, shapes, connects, raw, passthrough, ext, part_name } = &*master;
        let same = *id == held.id
            && *name == held.name
            && *name_u == held.name_u
            && *unique_id == held.unique_id
            && *pattern_flags == held.pattern_flags
            && *rel_id == held.rel_id
            && *icon == held.icon
            && Arc::ptr_eq(sheet, &held.sheet)
            && same_shapes(shapes, &held.shapes)
            && *connects == held.connects
            && *raw == held.raw
            && *passthrough == held.passthrough
            && *ext == held.ext
            && *part_name == held.part_name;
        if same {
            *read = Arc::clone(held);
        }
    }

    /// Shares a style sheet.
    fn style(&mut self, read: &mut Arc<Style>, held: &Arc<Style>) {
        let Some(style) = Arc::get_mut(read) else { return };
        self.sheet(&mut style.sheet, &held.sheet);
        let Style { id, name, name_u, sheet, raw, passthrough, ext } = &*style;
        let same = *id == held.id
            && *name == held.name
            && *name_u == held.name_u
            && Arc::ptr_eq(sheet, &held.sheet)
            && *raw == held.raw
            && *passthrough == held.passthrough
            && *ext == held.ext;
        if same {
            *read = Arc::clone(held);
        }
    }

    /// Shares a shape and, first, its members (a group is as deep as the reader lets a file be: `diacraft_doc::MAX_SHAPE_DEPTH`).
    fn shape(&mut self, read: &mut Arc<Shape>, held: &Arc<Shape>) {
        let Some(shape) = Arc::get_mut(read) else { return };
        self.shapes(&mut shape.children, &held.children);
        self.sheet(&mut shape.sheet, &held.sheet);
        take(&mut shape.text, &held.text);
        take(&mut shape.foreign, &held.foreign);
        let Shape { id, name, name_u, kind, master, master_shape, del, sheet, text, data1, data2, data3, foreign, children, raw, passthrough, ext } =
            &*shape;
        let same = *id == held.id
            && *name == held.name
            && *name_u == held.name_u
            && *kind == held.kind
            && *master == held.master
            && *master_shape == held.master_shape
            && *del == held.del
            && Arc::ptr_eq(sheet, &held.sheet)
            && *text == held.text
            && *data1 == held.data1
            && *data2 == held.data2
            && *data3 == held.data3
            && *foreign == held.foreign
            && same_shapes(children, &held.children)
            && *raw == held.raw
            && *passthrough == held.passthrough
            && *ext == held.ext;
        if same {
            *read = Arc::clone(held);
        }
    }

    /// Shares a sheet, and of one that differs each section that does not.
    fn sheet(&mut self, read: &mut Arc<Sheet>, held: &Arc<Sheet>) {
        if Arc::ptr_eq(read, held) {
            return;
        }
        if same_sheet(read, held) {
            self.twin_of(read, held);
            *read = Arc::clone(held);
            return;
        }
        let Some(sheet) = Arc::get_mut(read) else { return };
        for (section, other) in sheet.sections.iter_mut().zip(&held.sections) {
            if !Arc::ptr_eq(section, other) && same_section(section, other) {
                if let Some(twins) = self.twins.as_deref_mut() {
                    twins.sections.insert(Arc::as_ptr(section).addr(), Arc::clone(other));
                }
                *section = Arc::clone(other);
            }
        }
    }

    /// Notes that `held` and its sections stand in the place of `read` and its.
    fn twin_of(&mut self, read: &Arc<Sheet>, held: &Arc<Sheet>) {
        let Some(twins) = self.twins.as_deref_mut() else { return };
        for (section, other) in read.sections.iter().zip(&held.sections) {
            twins.sections.insert(Arc::as_ptr(section).addr(), Arc::clone(other));
        }
        twins.sheets.insert(Arc::as_ptr(read).addr(), Arc::clone(held));
    }
}

/// Puts the allocations of `drawing` in the place of the equal ones of `read`, the model a file written from `drawing` reads as.
pub fn hold_once(read: &mut Document, drawing: &Document) {
    let mut walk = Walk { twins: None };
    // The version, the title, the comments and the validation are small, or hold what their equality does not look at (the name of their part), and the stand-ins are a cache.
    let Document {
        version: _,
        title: _,
        props,
        pages,
        masters,
        styles,
        themes,
        colors,
        fonts,
        sheet,
        passthrough: _,
        diacraft,
        ext,
        parts,
        vsdx,
        comments: _,
        validation: _,
        shape_data_sets,
        data_sets,
        stand_ins: _,
    } = read;
    share_list(pages, &drawing.pages, |page| page.id, &mut |page, held| walk.page(page, held));
    share_list(masters, &drawing.masters, |master| master.id, &mut |master, held| walk.master(master, held));
    share_list(styles, &drawing.styles, |style| style.id, &mut |style, held| walk.style(style, held));
    walk.sheet(sheet, &drawing.sheet);
    take(props, &drawing.props);
    take(themes, &drawing.themes);
    take(colors, &drawing.colors);
    take(fonts, &drawing.fonts);
    take(diacraft, &drawing.diacraft);
    take(ext, &drawing.ext);
    take(parts, &drawing.parts);
    take(vsdx, &drawing.vsdx);
    take(shape_data_sets, &drawing.shape_data_sets);
    take(data_sets, &drawing.data_sets);
}

/// Puts the shapes of `held` in the place of the equal ones of `read`, a page or a master of a file written from the drawing that holds `held`, and gives the sheets and sections it put in the place
/// of others.
#[must_use]
pub fn hold_shapes_once(read: &mut ShapeList, held: &ShapeList) -> Twins {
    let mut twins = Twins::default();
    Walk { twins: Some(&mut twins) }.shapes(read, held);
    twins
}

/// Puts `held` in the place of `read` when the two are equal: for a value behind a pointer, whose clone is one reference count, and whose equality looks at all of it.
fn take<T: Clone + PartialEq>(read: &mut T, held: &T) {
    if *read == *held {
        *read = held.clone();
    }
}

/// Shares each item of `read` with the item of `held` of the same `ID`: the one in the same place, and where another stands there (a shape was deleted, or came to the front) the first of
/// that `ID`. The list itself is the held one when every item is.
fn share_list<T>(read: &mut SharedVec<Arc<T>>, held: &SharedVec<Arc<T>>, id: impl Fn(&T) -> u32, each: &mut dyn FnMut(&mut Arc<T>, &Arc<T>)) {
    if read.is_same_list_as(held) {
        return;
    }
    let mut same = read.len() == held.len();
    let mut in_place = held.iter();
    let mut by_id: Option<HashMap<u32, &Arc<T>>> = None;
    for at in 0..read.len() {
        let Some(item) = read.get_mut(at) else { break };
        let wanted = id(item);
        let beside = in_place.next().filter(|other| id(other) == wanted);
        let other = beside.or_else(|| {
            // (Collected from the last to the first, so that of several of one `ID` the first stands.)
            by_id.get_or_insert_with(|| held.iter().rev().map(|other| (id(other), other)).collect()).get(&wanted).copied()
        });
        if let Some(other) = other
            && !Arc::ptr_eq(item, other)
        {
            each(item, other);
        }
        same &= beside.is_some_and(|other| Arc::ptr_eq(item, other));
    }
    if same {
        *read = held.clone();
    }
}

/// Whether two lists of shapes are one list, after [`share_list`] has made them one where they are equal.
fn same_shapes(read: &ShapeList, held: &ShapeList) -> bool {
    read.is_same_list_as(held) || (read.is_empty() && held.is_empty())
}

/// Whether two sheets are equal and written alike.
fn same_sheet(read: &Sheet, held: &Sheet) -> bool {
    read == held
        && written_alike(&read.cells, &held.cells, CellPlace::Sheet)
        && read.sections.iter().zip(&held.sections).all(|(a, b)| Arc::ptr_eq(a, b) || orders_alike(a, b))
}

/// Whether two sections are equal and written alike.
fn same_section(read: &Section, held: &Section) -> bool {
    read == held && orders_alike(read, held)
}

/// Whether the cells of two equal sections, and of each of their rows, are written in the same order.
fn orders_alike(read: &Section, held: &Section) -> bool {
    written_alike(&read.cells, &held.cells, CellPlace::Section)
        && read
            .rows
            .iter()
            .zip(held.rows.iter())
            .all(|(a, b)| Arc::ptr_eq(a, b) || written_alike(&a.cells, &b.cells, CellPlace::Row(read.name.as_str())))
}

/// Whether the cells of two equal places are written in the same order: they were read in the same one, or one of them was made here and the file it was written to has the order that a writer
/// gives such cells (a shape added since the file was read, which its baseline then holds as the file does).
fn written_alike(read: &Cells, held: &Cells, place: CellPlace<'_>) -> bool {
    read.same_read_order(held) || {
        let (a, b) = (read.written(place), held.written(place));
        a.len() == b.len() && a.iter().zip(&b).all(|((a, _), (b, _))| a == b)
    }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/sheetxml/src/model/one_copy/tests.rs"]
mod tests;
