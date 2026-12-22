//! The parts of a VSDX object that go with it when Convert to Group makes its picture into shapes.
//!
//! The row of the object's page that names its part goes, and so does the part, with its own rows and its content-type override. A part stays while anything else
//! reaches it: another row of the drawing, or another object shape that names the same `r:id`, since a copy of a page shares the rows of the page it was copied
//! from. One Undo gives the drawing back whole, its parts included.

use std::collections::HashSet;
use std::sync::Arc;

use crate::across::hold::{each_shape, is_object_part, is_vsdx_object};
use diacraft_doc::{ContentTypeRow, Document, Owner, Rel, ShapeRef, SharedVec, VsdxHeld};
use diacraft_opc::name::resolve;

/// Where a converted object named its part: the part of its page, folded as a package compares names, and the `r:id` of its `Rel`, in lower case.
pub(super) struct Named {
    source: String,
    id: String,
}

/// What names the part of the object at `at`. `None` for a shape that is no VSDX object, has no `Rel`, or stands on a page that came from no package.
pub(super) fn named(doc: &Document, at: &ShapeRef) -> Option<Named> {
    let shape = doc.shape(at)?;
    if !is_vsdx_object(shape) {
        return None;
    }
    let id = shape.foreign.as_ref()?.rel_id.as_deref()?.to_ascii_lowercase();
    let Owner::Page(page) = at.owner else { return None };
    let source = fold(doc.page(page)?.part_name.as_deref()?);
    Some(Named { source, id })
}

/// The ids that an object shape still in the drawing names: the rows of those stay. `None` when the drawing is too large to walk, and then nothing goes.
fn still_named(doc: &Document, gone: &[Named]) -> Option<HashSet<String>> {
    let ids: HashSet<&str> = gone.iter().map(|n| n.id.as_str()).collect();
    let mut kept = HashSet::new();
    each_shape(doc, true, |shape| {
        if is_vsdx_object(shape)
            && let Some(id) = shape.foreign.as_ref().and_then(|f| f.rel_id.as_deref())
        {
            let id = id.to_ascii_lowercase();
            if ids.contains(id.as_str()) {
                kept.insert(id);
            }
        }
    })
    .ok()?;
    Some(kept)
}

/// A part's name as a package compares names: from the root, in ASCII lower case.
fn fold(name: &str) -> String {
    let folded = name.to_ascii_lowercase();
    if folded.starts_with('/') { folded } else { format!("/{folded}") }
}

/// The part a row inside the package reaches, folded.
fn reached(row: &Rel) -> Option<String> {
    (!row.external).then(|| resolve(&row.source, &row.target)).flatten().map(|name| fold(&name))
}

/// Takes out of the drawing the rows that the objects in `gone` named and the object parts that only those rows reached. The shapes of the objects must be gone already.
pub(super) fn drop_parts(doc: &mut Document, gone: &[Named]) {
    let Some(held) = doc.vsdx.clone() else { return };
    let Some(kept) = still_named(doc, gone) else { return };
    let keys: HashSet<(&str, &str)> = gone.iter().filter(|n| !kept.contains(&n.id)).map(|n| (n.source.as_str(), n.id.as_str())).collect();
    if keys.is_empty() {
        return;
    }
    let goes = |row: &Rel| !row.external && keys.contains(&(fold(&row.source).as_str(), row.id.to_ascii_lowercase().as_str()));
    let mut parts: HashSet<String> = held.rels.iter().filter(|row| goes(row)).filter_map(reached).collect();
    // A part that a row staying, or another part, reaches stays.
    for row in held.rels.iter().filter(|row| !goes(row)) {
        if let Some(name) = reached(row) {
            parts.remove(&name);
        }
    }
    let staying: Vec<_> = doc.parts.iter().filter(|p| !parts.contains(&fold(&p.name))).cloned().collect();
    for part in &staying {
        for row in part.rels.iter().filter(|row| !row.external) {
            if let Some(name) = resolve(&part.name, &row.target) {
                parts.remove(&fold(&name));
            }
        }
    }
    let removed: HashSet<String> = doc.parts.iter().filter(|p| is_object_part(p) && parts.contains(&fold(&p.name))).map(|p| fold(&p.name)).collect();
    let rels: Vec<Rel> = held.rels.iter().filter(|row| !goes(row) && !removed.contains(&fold(&row.source))).cloned().collect();
    let content_types: Vec<ContentTypeRow> = held
        .content_types
        .iter()
        .filter(|row| !matches!(row, ContentTypeRow::Override { part, .. } if removed.contains(&fold(part))))
        .cloned()
        .collect();
    doc.vsdx = Some(Arc::new(VsdxHeld { rels, content_types, ..VsdxHeld::clone(&held) }));
    if !removed.is_empty() {
        doc.parts = SharedVec::from_vec(doc.parts.iter().filter(|p| !removed.contains(&fold(&p.name))).cloned().collect());
    }
}
