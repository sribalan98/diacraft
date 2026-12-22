//! The phases of applying a page's changes before and after its shapes are written.

use super::super::compare::PageDiff;
use super::{FacePlan, WORDS_POLY_GLUE};
use crate::index::PageShapes;
use crate::write::elements::frame::Editor;
use crate::write::markup::scan::{Kind, ScanPage};
use crate::write::{WriteError, elements, splice};

/// The figures of groups of the file that a save takes out or puts elsewhere go with the other elements taken out.
pub(super) fn planned_gone<'d>(scan: &ScanPage, diff: &'d PageDiff, held: &PageShapes) -> Result<(Vec<FacePlan<'d>>, Vec<bool>), WriteError> {
    let faces = super::face_plans(scan, diff)?;
    let gone = match &diff.regroup {
        Some(tree) => splice::shapes::regroup::gone(scan, diff, held, tree, &faces)?,
        None => {
            let mut gone = super::closure(scan, &diff.deleted)?;
            for plan in &faces {
                if let FacePlan::Out(face) = plan
                    && let Some(slot) = gone.get_mut(*face as usize)
                {
                    *slot = true;
                }
            }
            gone
        }
    };
    Ok((faces, gone))
}

/// **First**, before any shape is written (a segment whose end was glued anew has a geometry the outline may not be written from, and that is the lesser cause): an end of a segment the file holds as a polyline or a path cannot be glued anew: the element has no glue to write (its glue is DiaCraft's data, which an edit takes the end out of).
pub(super) fn refuse_poly_glue(scan: &ScanPage, diff: &PageDiff) -> Result<(), WriteError> {
    for edit in diff.glue.iter().filter(|e| e.to.is_some()) {
        if matches!(super::element(scan, edit.ord)?.kind, Kind::Polyline | Kind::Path) {
            return Err(WriteError::Unsupported(WORDS_POLY_GLUE));
        }
    }
    Ok(())
}

/// The new shapes an end of a connector of the file is glued to as to a connector, found before the connectors are written: the glue of such an end is carried in the connector's data.
pub(super) fn collect_onto_targets(ed: &mut Editor<'_, '_>, diff: &PageDiff) -> Result<(), WriteError> {
    ed.onto_targets.clear();
    if diff.shapes.iter().any(|c| c.tier2.as_ref().is_some_and(|t| !t.onto.is_empty())) {
        ed.onto_targets = ed.connector_targets(diff)?;
    }
    Ok(())
}

/// An end taken off its shape loses its attributes; an end glued to a shape is written with the new shapes' glue (`Editor::new_shapes`), which names the shapes and numbers their points.
pub(super) fn unglue_ends(ed: &mut Editor<'_, '_>, scan: &ScanPage, diff: &PageDiff) -> Result<(), WriteError> {
    for edit in diff.glue.iter().filter(|e| e.to.is_none()) {
        let (ord, start) = (edit.ord, edit.start);
        let shape = super::element(scan, ord)?;
        // A segment the file holds as a polyline has no glue in its element: DiaCraft's data carries it, and the edit of that took the end out (`Tier2Edit::unglued`). An end that no edit of
        // the shape's data took out would leave the glue in the file, and is refused in words.
        if matches!(shape.kind, Kind::Polyline | Kind::Path) {
            let taken = diff.shapes.iter().any(|c| c.ord == ord && c.tier2.as_ref().is_some_and(|t| t.unglued[usize::from(!start)]));
            if !taken {
                return Err(WriteError::Unsupported(WORDS_POLY_GLUE));
            }
            continue;
        }
        ed.unglue(shape, start)?;
    }
    Ok(())
}

/// A group of the file whose frame is not the box of its members is written as its members, and said, **but for one whose frame a package's document file keeps**,
/// which reads back as the session has it.
pub(super) fn note_unkept_group_frames(ed: &mut Editor<'_, '_>, diff: &PageDiff) {
    for &group in diff.unkept.iter().filter(|g| ed.flat || !diff.kept_frames.contains_key(g)) {
        let (glued, glued_total) = elements::groups::glued_to(&diff.glued_to_groups, group);
        ed.notes.push(crate::SaveNote::GroupFrameNotKept { page: diff.page_at, shape: group, glued, glued_total });
    }
}
