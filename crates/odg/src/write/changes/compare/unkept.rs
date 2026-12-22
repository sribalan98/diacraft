//! The phases of finding the groups of a file whose frame is not the box of their members and that the save changed under.

use std::collections::HashMap;

use super::{Changes, Home, NewShape, Nodes};
use crate::index::PageShapes;
use crate::read::Affine;
use crate::write::elements::groups::{Span, extent, frame_is_box};
use crate::write::elements::own::{self, PageTurn};
use crate::write::{GroupFigures, WriteWork, elements};

/// Whether any shape of the model changed a pose, was deleted or moved to another list.
pub(super) fn has_change(nodes: &Nodes<'_>, changes: &Changes<'_>) -> bool {
    let n = nodes.doc.len();
    n != 0 && !(changes.deleted.is_empty() && !changes.moved && !changes.own.iter().any(|c| *c))
}

/// Marks the parents of the shapes the model deleted as changed under them.
pub(super) fn deleted_changes(nodes: &Nodes<'_>, deleted: &[u32], below: &mut [bool]) {
    // Something at or under a node changed: its own pose, or a shape the model took away from it.
    if deleted.is_empty() {
        return;
    }
    let doc_at: HashMap<u32, usize> = nodes.doc.iter().enumerate().map(|(i, node)| (node.ord, i)).collect();
    for ord in deleted {
        let parent = nodes.by_ord.get(ord).and_then(|b| nodes.base.get(*b)).and_then(|b| b.parent).and_then(|p| nodes.base.get(p)).map(|p| p.ord);
        if let Some(at) = parent.and_then(|o| doc_at.get(&o)).copied()
            && let Some(slot) = below.get_mut(at)
        {
            *slot = true;
        }
    }
}

/// Marks the groups that lost or gained a member, and counts the new shapes put into groups of the file.
pub(super) fn moved_changes(nodes: &Nodes<'_>, new: &[NewShape], (below, inside): (&mut [bool], &mut [Span]), work: &mut WriteWork) {
    let doc_at: HashMap<u32, usize> = nodes.doc.iter().enumerate().map(|(i, node)| (node.ord, i)).collect();
    // A group of the file that lost a member to another list, or gained one, changed under it.
    for node in &nodes.doc {
        let Some(was) = nodes.by_ord.get(&node.ord).and_then(|b| nodes.base.get(*b)) else { continue };
        if was.home == node.home {
            continue;
        }
        for home in [was.home, node.home] {
            if let Home::File(group) = home
                && let Some(slot) = doc_at.get(&group).and_then(|at| below.get_mut(*at))
            {
                *slot = true;
            }
        }
    }
    // A new shape in a group of the file counts in its box, and changed it.
    for new in new {
        let Some(at) = new.in_group.and_then(|group| doc_at.get(&group)).copied() else { continue };
        work.group_boxes = work.group_boxes.saturating_add(1);
        if let Some(slot) = inside.get_mut(at) {
            *slot = slot.join(elements::groups::span_of(&new.shape, &mut work.group_boxes));
        }
        if let Some(slot) = below.get_mut(at) {
            *slot = true;
        }
    }
}

/// Folds each member's span and change up to its parent, last to first.
pub(super) fn fold_to_parents(nodes: &Nodes<'_>, (changed_own, below): (&[bool], &mut [bool]), inside: &mut [Span], work: &mut WriteWork) {
    for (i, node) in nodes.doc.iter().enumerate().rev() {
        work.group_boxes = work.group_boxes.saturating_add(1);
        let Some(parent) = node.parent else { continue };
        let span = if node.shape.children.is_empty() {
            extent(node.shape).map_or(Span::Unreadable, Span::Box)
        } else {
            inside.get(i).copied().unwrap_or(Span::Empty).carried(own::local_to_parent(&node.shape.sheet))
        };
        if let Some(slot) = inside.get_mut(parent) {
            *slot = slot.join(span);
        }
        if (changed_own.get(i).copied().unwrap_or(false) || below.get(i).copied().unwrap_or(false))
            && let Some(slot) = below.get_mut(parent)
        {
            *slot = true;
        }
    }
}

/// The groups of the file that changed under something and whose frame is not the box of their members.
pub(super) fn collect(
    nodes: &Nodes<'_>,
    (page, file): (usize, &PageShapes),
    (figures, page_id): (&GroupFigures, u32),
    (changed_own, below, inside): (&[bool], &[bool], &[Span]),
    work: &mut WriteWork,
) -> Vec<u32> {
    let mut out = Vec::new();
    for (i, node) in nodes.doc.iter().enumerate() {
        if node.shape.children.is_empty() || !(changed_own.get(i).copied().unwrap_or(false) || below.get(i).copied().unwrap_or(false)) {
            continue;
        }
        // Even an untouched sibling's group-relative output can change when the box of its group changes.
        if file.marked_groups.contains(&node.ord) {
            work.member_positions = true;
            work.member_group_edits.insert((page, node.id));
        }
        // A one-dimensional group has ends and no frame to compare: it is no group the reader rebuilds.
        if node.shape.sheet.cell("BeginX").is_some() {
            continue;
        }
        let (Some(Span::Box(b)), Some(pose)) = (inside.get(i).copied(), own::pose_2d(&node.shape.sheet, &Affine::IDENTITY)) else { continue };
        // A group with a face keeps its frame all the same: the face is written on it, and the reader puts the group back on it. A turned or flipped
        // group whose turn has no place in the file is told too, whatever its frame is (the plan keeps the note off a group whose entry keeps its turn).
        if (!frame_is_box(&node.shape.sheet, pose.size, b) || !node.own_turn.is_some_and(PageTurn::is_upright))
            && elements::groups::face_of(node.shape, figures.get(&(page_id, node.id)).map(|f| &**f)).is_none()
        {
            out.push(node.id);
        }
    }
    out
}
