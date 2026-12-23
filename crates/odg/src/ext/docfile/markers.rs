//! The `marker` elements of the entries: the deleted-member markers of a page and of a group, written and read.

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_container::xml::{El, Node};
use diacraft_doc::{Page, Shape};

use super::super::body::{self, Sc};
use super::{Gate, Steps, WORDS_MEMORY, el, pictures_of};
use crate::delmarkers::Marker;
use crate::error::OdgError;
use crate::read::Reader;
use crate::write::WriteError;

/// The pages' own `marker` children, taken before the walk of the root's children (which borrows them for the masters).
pub(super) type PageMarkers = HashMap<usize, Vec<(u32, Arc<Shape>)>>;

/// The `marker` children of an entry (R28 item 4), in their order. The file's pictures are read (and charged) once, for the first entry that has a marker.
pub(super) fn read_markers(r: &mut Reader<'_>, root: &El, entry: &El, sc: &Sc) -> Result<Vec<(u32, Arc<Shape>)>, OdgError> {
    let mut out = Vec::new();
    for child in entry.elements() {
        let csc = sc.enter(child);
        if !csc.is(child, "marker") {
            continue;
        }
        let pictures = pictures_of(r, root)?;
        if let Some(found) = body::read_marker(r, child, &csc, &pictures)? {
            out.push(found);
        }
    }
    Ok(out)
}

/// Reads the markers of every `page` entry of the file, by the place of the entry among the root's children.
pub(super) fn read_page_markers(r: &mut Reader<'_>, root: &El) -> Result<PageMarkers, OdgError> {
    let sc = Sc::empty().enter(root);
    let mut out = PageMarkers::new();
    for (at, node) in root.children.iter().enumerate() {
        let Node::El(child) = node else { continue };
        let csc = sc.enter(child);
        if csc.is(child, "page") {
            let markers = read_markers(r, root, child, &csc)?;
            if !markers.is_empty() {
                out.insert(at, markers);
            }
        }
    }
    Ok(out)
}

/// Puts the markers of a page's entry back among the shapes of its top level (R28 item 4): charged for the list it walks.
pub(super) fn put_page_markers(r: &mut Reader<'_>, page: &mut Page, markers: Vec<(u32, Arc<Shape>)>) -> Result<(), OdgError> {
    let markers: Vec<(u32, Arc<Shape>)> = markers.into_iter().filter(|(_, marker)| crate::delmarkers::fits(marker, 0)).collect();
    if markers.is_empty() {
        return Ok(());
    }
    r.take_items(page.shapes.len())?;
    let mut shapes: Vec<Arc<Shape>> = page.shapes.iter().cloned().collect();
    crate::delmarkers::put_back(&mut shapes, markers);
    if shapes.len() > diacraft_doc::MAX_SHAPES_PER_PAGE {
        return Err(OdgError::TooComplex { what: "shapes in a page", max: diacraft_doc::MAX_SHAPES_PER_PAGE as u64 });
    }
    page.shapes = diacraft_doc::ShapeList::from_vec(shapes);
    Ok(())
}

/// The `marker` elements of `markers` (R28 item 3), in order: each says how many member shapes come before the marker and holds it whole, as the codec writes a shape. The steps and the memory of
/// the trees are taken before they are made; a walk past the room gives none, and the caller's check refuses the save.
pub(super) fn marker_els(markers: &[Marker], steps: &mut Steps, gate: &mut Gate<'_>) -> Result<Vec<Node>, WriteError> {
    if markers.is_empty() {
        return Ok(Vec::new());
    }
    let figures = crate::figures::of_shapes(markers.iter().map(|m| &m.shape));
    if !steps.take(figures.steps.max(markers.len() as u64)) {
        return Ok(Vec::new());
    }
    gate.take(body::tree_bytes(&figures, 0))?;
    let mut out = Vec::new();
    out.try_reserve_exact(markers.len()).map_err(|_| WriteError::Unsupported(WORDS_MEMORY))?;
    for marker in markers {
        let shape = body::shape_node(&marker.shape, &mut gate.blobs)?;
        out.push(Node::El(el("marker", vec![("at".to_owned(), marker.at.to_string())], vec![Node::El(shape)])));
    }
    Ok(out)
}
