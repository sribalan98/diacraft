//! The phases of applying DiaCraft's document file over a model: the style IDs and the native snapshot, the pictures and page markers, the children in the order read, the back pages and the late items.

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_container::xml::{El, Node};
use diacraft_doc::{ColorEntry, Document};

use super::super::body::{self, Sc};
use super::super::payload;
use super::connects::{self, PageRows};
use super::markers::{PageMarkers, read_page_markers};
use super::{
    Native, NativePage, NativeStyle, PageIds, charge_overlay, delta_of, page_entry, pictures_of, put_older, put_style_identity, renumber_back_pages,
    section_order, sorted_copies,
};
use crate::error::OdgError;
use crate::ext::items;
use crate::read::Reader;
use crate::read::elements::shapes::element_cost;

/// The state the child loop of [`apply_to`](super::apply_to) reads into.
pub(super) struct State<'a> {
    pub(super) doc: &'a mut Document,
    pub(super) native: Native,
    pub(super) backs: Vec<(usize, usize)>,
    pub(super) page_markers: PageMarkers,
    pub(super) connects: PageRows,
    pub(super) page_at: Option<HashMap<String, Vec<usize>>>,
    pub(super) page_ids: PageIds,
    pub(super) masters: usize,
    pub(super) older_done: HashSet<usize>,
    pub(super) style_at: Option<HashMap<String, usize>>,
    pub(super) keep: bool,
    pub(super) pictures: Arc<body::Pictures>,
}

/// The `ID`s of the style sheets, before anything is read over them: from here on every number of the model is an `ID`, and what the markup alone gives (`native`) holds them.
/// `keep` is false for the document the writer reads a file over, which holds the `ID`s already.
/// The style sheets an entry put an earlier ODF version's forms back on: a second entry for one is let be.
pub(super) fn restore_style_ids(
    r: &mut Reader<'_>,
    doc: &mut Document,
    root: Option<&El>,
    keep: bool,
) -> Result<Option<HashMap<String, usize>>, OdgError> {
    match root {
        Some(root) => super::styleids::restore(r, doc, root, keep),
        None => Ok(None),
    }
}

/// What the document held before the file was put over it.
pub(super) fn native_snapshot(r: &Reader<'_>, doc: &Document) -> Native {
    Native {
        sheet: Arc::clone(&doc.sheet),
        pages: doc.pages.iter().map(|p| NativePage { id: p.id, name_u: p.name_u.clone(), sheet: Arc::clone(&p.sheet) }).collect(),
        styles: doc.styles.iter().map(|s| NativeStyle { name: s.name.clone(), name_u: s.name_u.clone(), sheet: Arc::clone(&s.sheet) }).collect(),
        new_page_layers: None,
        masters: r.master_pages.iter().map(|(name, &at)| (at, (name.clone(), None))).collect(),
        copies: sorted_copies(&r.master_copies),
    }
}

/// The pictures first, whatever their place among the children: a master names the one it shows by its number.
pub(super) fn read_pictures_and_markers(r: &mut Reader<'_>, root: &El) -> Result<(Arc<body::Pictures>, PageMarkers), OdgError> {
    let pictures = pictures_of(r, root)?;
    let page_markers = read_page_markers(r, root)?;
    Ok((pictures, page_markers))
}

/// The children are visited by `iter_mut`: a master is given the declaration of the namespace in place, when it is reached (`body::read_master`).
pub(super) fn read_children(r: &mut Reader<'_>, root: &mut El, state: &mut State<'_>) -> Result<(), OdgError> {
    let sc = Sc::empty().enter(root);
    for (place, node) in root.children.iter_mut().enumerate() {
        let Node::El(child) = node else { continue };
        let csc = sc.enter(child);
        // A blob was read, and charged, with the list of them.
        if csc.is(child, "blob") {
            continue;
        }
        r.saw_element();
        r.take_items(1 + child.attrs.len())?;
        if csc.is(child, "data") {
            data_arm(r, &mut *state.doc, child)?;
        } else if csc.is(child, "windows") {
            windows_arm(r, &mut *state.doc, child)?;
        } else if csc.is(child, "words") {
            words_arm(r, &mut *state.doc, child)?;
        } else if csc.is(child, "docsheet") {
            docsheet_arm(r, &mut *state.doc, child, &csc)?;
        } else if csc.is(child, "page") {
            page_arm(r, state, child, &csc, place)?;
        } else if csc.is(child, "style") {
            style_arm(r, state, child, &csc)?;
        } else if csc.is(child, "master") {
            master_arm(r, state, child)?;
        } else if csc.is(child, "theme") {
            super::theme_arm(r, &mut *state.doc, child)?;
        } else if csc.is(child, "colors") {
            colors_arm(r, &mut *state.doc, child)?;
        }
    }
    Ok(())
}

/// The document's own data, as it was kept.
fn data_arm(r: &mut Reader<'_>, doc: &mut Document, child: &El) -> Result<(), OdgError> {
    if let Some(inner) = child.elements().next() {
        // The nodes of the subtree, and the bytes of the names, values and texts in it, before it is copied.
        r.take_items(element_cost(inner))?;
        doc.diacraft = Some(Arc::new(diacraft_sheetxml::passthrough::raw_element(inner)));
    }
    Ok(())
}

/// The window settings: the windows part, whole, charged as `data` is before it is copied, and held where the model keeps it.
fn windows_arm(r: &mut Reader<'_>, doc: &mut Document, child: &El) -> Result<(), OdgError> {
    if let Some(inner) = child.elements().next() {
        r.take_items(element_cost(inner))?;
        let windows = Arc::new(diacraft_sheetxml::passthrough::raw_element(inner));
        Arc::make_mut(doc.vsdx.get_or_insert_with(Default::default)).windows = Some(windows);
    }
    Ok(())
}

/// The Snap & Glue words of `DocumentSettings` (the flags no item of LibreOffice holds): each is text, charged by its bytes before it is copied, and put
/// where the model keeps them (`Document::set_snap_words`). A word a later element names again replaces the earlier one.
fn words_arm(r: &mut Reader<'_>, doc: &mut Document, child: &El) -> Result<(), OdgError> {
    let mut words = doc.snap_words();
    for (name, slot) in
        [("glue", &mut words.glue), ("snap", &mut words.snap), ("extensions", &mut words.extensions), ("dynamic-grid", &mut words.dynamic_grid)]
    {
        if let Some(text) = child.attr(name) {
            r.take_bytes(text.len())?;
            *slot = Some(Arc::from(text));
        }
    }
    // The isometric angles: one attribute, the texts apart by blanks.
    if let Some(text) = child.attr("angles") {
        r.take_bytes(text.len())?;
        words.angles = text.split_whitespace().take(diacraft_doc::MAX_SNAP_ANGLES_READ).map(Arc::from).collect();
    }
    doc.set_snap_words(&words);
    Ok(())
}

/// The document sheet's entry.
fn docsheet_arm(r: &mut Reader<'_>, doc: &mut Document, child: &El, csc: &Sc) -> Result<(), OdgError> {
    let (cells, sections, gone) = delta_of(r, child, csc)?;
    let sheet = Arc::make_mut(&mut doc.sheet);
    charge_overlay(r, sheet, &sections, &gone)?;
    payload::overlay(sheet, cells, sections, &gone)?;
    Ok(())
}

/// One page's entry.
fn page_arm(r: &mut Reader<'_>, state: &mut State<'_>, child: &El, csc: &Sc, place: usize) -> Result<(), OdgError> {
    let markers = state.page_markers.remove(&place).unwrap_or_default();
    let ids = (&mut state.native, &mut state.backs, &mut state.page_ids);
    match page_entry(r, &mut *state.doc, child, csc, &mut state.page_at, ids, markers)? {
        Some(at) => connects::read(r, child, csc, at, &mut state.connects),
        None => Ok(()),
    }
}

/// One style sheet's entry: what the sheet holds that the file's common style of that name does not say, put over the sheet the reader
/// built from it. The styles are indexed by their names once, charged for what the index holds, before it is made; an entry names its style by the name the
/// file holds it by (the reader's `NameU`), and gives the `NameU` back when it is another. The root is none of them (it is the default styles').
fn style_arm(r: &mut Reader<'_>, state: &mut State<'_>, child: &El, csc: &Sc) -> Result<(), OdgError> {
    if state.style_at.is_none() {
        r.take_items(state.doc.styles.len())?;
        let mut by_name: HashMap<String, usize> = HashMap::new();
        for (at, s) in state.doc.styles.iter().enumerate().skip(1) {
            if let Some(name) = s.name_u.as_deref() {
                by_name.entry(name.to_owned()).or_insert(at);
            }
        }
        state.style_at = Some(by_name);
    }
    // The root is keyed by its place (`root="1"`, the model writer carries its sheet), any other style by the name the file holds it by.
    let at = if child.attr("root").is_some() {
        Some(0)
    } else {
        child.attr("name").and_then(|name| state.style_at.as_ref().and_then(|index| index.get(name))).copied()
    };
    let (cells, sections, gone) = delta_of(r, child, csc)?;
    match at.and_then(|at| state.doc.styles.get_mut(at)).map(Arc::make_mut) {
        Some(style) => {
            put_style_identity(r, style, child, &gone)?;
            put_older(r, style, child, csc, at.unwrap_or_default(), &mut state.older_done)?;
            let sheet = Arc::make_mut(&mut style.sheet);
            charge_overlay(r, sheet, &sections, &gone)?;
            payload::overlay(sheet, cells, sections, &gone)?;
            section_order::put(r, sheet, child.attr("order"))?;
        }
        None => r.warn("diacraft_style_unknown", || {
            "DiaCraft's document file holds data for a style sheet the drawing no longer has by that name".to_owned()
        }),
    }
    Ok(())
}

/// One master element.
fn master_arm(r: &mut Reader<'_>, state: &mut State<'_>, child: &mut El) -> Result<(), OdgError> {
    if state.masters >= diacraft_doc::MAX_MASTERS {
        return Err(OdgError::TooComplex { what: "masters", max: diacraft_doc::MAX_MASTERS as u64 });
    }
    if let Some(master) = body::read_master(r, child, &state.pictures)? {
        state.masters += 1;
        if state.keep {
            state.doc.masters.push(master);
        }
    }
    Ok(())
}

/// One colour table element.
fn colors_arm(r: &mut Reader<'_>, doc: &mut Document, child: &El) -> Result<(), OdgError> {
    let mut colors: Vec<ColorEntry> = Vec::new();
    for c in child.elements() {
        if let (Some(ix), Some(rgb)) = (c.attr("ix").and_then(diacraft_sheetxml::passthrough::canonical_u32), c.attr("rgb")) {
            if colors.len() >= diacraft_doc::MAX_COLOR_ENTRIES {
                return Err(OdgError::TooComplex { what: "colours", max: diacraft_doc::MAX_COLOR_ENTRIES as u64 });
            }
            r.take_items(2)?;
            r.take_bytes(rgb.len())?;
            colors.push(ColorEntry { ix, rgb: Arc::from(rgb) });
        }
    }
    doc.colors = Arc::new(colors);
    Ok(())
}

/// The background pages' own background pages, which a master page does not name: put on them once every page has its `ID`.
pub(super) fn apply_back_pages(
    r: &mut Reader<'_>,
    doc: &mut Document,
    native: &Native,
    page_ids: &mut PageIds,
    backs: &[(usize, usize)],
) -> Result<(), OdgError> {
    page_ids.apply(r, doc)?;
    renumber_back_pages(r, doc, native)?;
    for &(at, back) in backs {
        let Some(id) = doc.pages.get(back).map(|p| p.id) else { continue };
        if let Some(page) = doc.pages.get_mut(at).filter(|p| p.back_page != Some(id)) {
            Arc::make_mut(page).back_page = Some(id);
        }
    }
    Ok(())
}

/// The items of the pages' and the styles' VSDX data: judged against the pages and styles the entries above made. The document's and its parts' are read after its properties are.
pub(super) fn read_early_items(r: &mut Reader<'_>, doc: &mut Document, root: &El) -> Result<(), OdgError> {
    items::read_early(r, doc, root)
}
