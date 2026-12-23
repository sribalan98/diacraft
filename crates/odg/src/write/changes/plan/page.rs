//! The phases of applying a page's changes before and after its shapes are written.

use std::collections::HashMap;

use super::super::compare::{Flip, PageDiff};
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

/// The ends of connectors glued to a standard point of a shape whose flips changed, numbered again by the ids beside exactly one flip.
pub(super) fn renumber_ends(ed: &mut Editor<'_, '_>, scan: &ScanPage, diff: &PageDiff) -> Result<(), WriteError> {
    if diff.renumber.is_empty() {
        return Ok(());
    }
    let flips: HashMap<u32, &Flip> = diff.shapes.iter().filter_map(|s| s.flip.as_ref().map(|f| (s.ord, f))).collect();
    for end in &diff.renumber {
        let connector = super::element(scan, end.ord)?;
        // A segment the file holds as a polyline or a path has no glue in its element.
        if connector.kind != Kind::Connector {
            continue;
        }
        // A group named by its sides now, or by the fixed map where the file named it by its sides: the id is the one the compare worked out.
        if let Some(id) = end.id {
            ed.number_glue_end(connector, end.start, id)?;
            continue;
        }
        // A shape that numbers its own points (`diacraft:glue="own"`) keeps each under its number whatever flips.
        if ed.file_glue_own(scan, end.target)? {
            continue;
        }
        let Some(&&Flip { was, now, .. }) = flips.get(&end.target) else { continue };
        let target = super::element(scan, end.target)?;
        // A shape whose element says no flips of its own: its points are named by place.
        if let Some(placed) = ed.placed_glue(target, now)? {
            let before = ed.placed_glue(target, was)?.map(|p| p.id(end.row));
            if before != Some(placed.id(end.row)) {
                ed.number_glue_end(connector, end.start, placed.id(end.row))?;
            }
            continue;
        }
        // The points of a polygon, a polyline, a path or a regular polygon are numbered on the box of their outline, whatever they flip; a custom shape's, which a flip makes of one, beside
        // exactly one flip.
        let outline = matches!(target.kind, Kind::Polygon | Kind::Polyline | Kind::Path | Kind::RegularPolygon);
        let (before, after) = (!outline && was.0 != was.1, now.0 != now.1);
        if before != after {
            ed.number_glue_end(connector, end.start, elements::shapes::glue_id(end.row, after))?;
        }
    }
    Ok(())
}
