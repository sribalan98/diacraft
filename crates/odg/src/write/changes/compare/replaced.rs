//! The shapes of the file that the save writes again as new ones: each goes, and the shape is written where it stood.

use std::collections::HashSet;

use diacraft_doc::Page;

use super::Nodes;
use crate::index::PageShapes;
use crate::limits::Limits;
use crate::write::elements::{own, picture_words};
use crate::write::{WriteError, WriteWork};

/// The groups of the model's page that the file holds as groups and of whose members the model keeps none: their members were all made again (the Planting Key's, when it shows
/// other parts). Such a group is written as a new group where it stood and the file's goes, so no element of the file is moved or edited. A group that keeps one member of the file's is not
/// one: a member added to it is still refused.
pub(super) fn groups(doc: &Page, base: &Page, held: &PageShapes, limits: &Limits, work: &mut WriteWork) -> Result<HashSet<u32>, WriteError> {
    let mut out = HashSet::new();
    let mut groups: Option<HashSet<u32>> = None;
    for shape in doc.shapes.iter().filter(|s| !s.children.is_empty() && held.ordinal(s.id).is_some()) {
        let mut pending: Vec<&diacraft_doc::Shape> = shape.children.iter().map(|c| &**c).collect();
        let mut all_new = true;
        while let Some(member) = pending.pop() {
            work.charge_compared(limits)?;
            if held.ordinal(member.id).is_some() {
                all_new = false;
                break;
            }
            pending.extend(member.children.iter().map(|c| &**c));
        }
        if all_new && groups.get_or_insert_with(|| base.shapes.iter().filter(|s| !s.children.is_empty()).map(|s| s.id).collect()).contains(&shape.id)
        {
            out.insert(shape.id);
        }
    }
    Ok(out)
}

/// Puts in `replaced` the shapes whose picture the model took away, gave another or gave first: a picture is a frame round its image and a shape without one is an outline, so no edit of
/// the one element makes the other. What the shape keeps of its element's markup the new one is given, or the note says it has no place there. **The words another program wrote in the image** would go
/// with it and nobody would know, so such a change is refused. An object frame is none of them. → Whether there is one.
pub(super) fn pictures(nodes: &Nodes<'_>, replaced: &mut HashSet<u32>) -> Result<bool, WriteError> {
    let before = replaced.len();
    for now in &nodes.doc {
        let Some(was) = nodes.by_ord.get(&now.ord).and_then(|at| nodes.base.get(*at)) else { continue };
        let shapes = [was.shape, now.shape];
        if shapes.iter().all(|shape| shape.foreign.is_none())
            || own::foreign_same(was.shape.foreign.as_deref(), now.shape.foreign.as_deref())
            || shapes.iter().any(|shape| !shape.children.is_empty() || picture_words::is_object_frame(shape))
        {
            continue;
        }
        if picture_words::holds_others_words(was.shape) {
            return Err(WriteError::Unsupported(picture_words::WORDS_TAKEN_WITH_PICTURE));
        }
        replaced.insert(now.id);
    }
    Ok(replaced.len() > before)
}
