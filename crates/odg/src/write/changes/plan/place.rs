//! How a page's new shapes are placed among its elements.

use std::collections::HashMap;

use super::super::compare::{Anchor, PageDiff};
use crate::write::WriteError;
use crate::write::elements::frame::Editor;
use crate::write::elements::shapes::NewWrote;
use crate::write::markup::scan::ScanPage;

/// The members of a new group are the group's numbered children, in the order they are written in it: the numbering of the page goes into the group before it
/// goes on, and the group's members get the ordinals the reader will number them with.
pub(super) fn new_group_members(diff: &PageDiff, children: &mut [Vec<u32>], pseudo: usize) -> Result<(), WriteError> {
    for (k, n) in diff.new.iter().enumerate() {
        if let Some(group) = n.parent {
            let place = u32::try_from(pseudo + k).unwrap_or(u32::MAX);
            children.get_mut(pseudo + group).ok_or(WriteError::Mismatch("a new shape is a member of a group that is not made"))?.push(place);
        }
    }
    Ok(())
}

/// **The figure a new group draws itself is one more element of it**: numbered after the new shapes, its group's first child or its last, as it was written.
pub(super) fn new_group_faces(wrote: &[NewWrote], children: &mut Vec<Vec<u32>>, pseudo: usize) -> Result<(), WriteError> {
    let faces: Vec<(usize, bool)> = wrote.iter().enumerate().filter_map(|(k, w)| w.face.map(|behind| (k, behind))).collect();
    let extra = children.len();
    children.try_reserve(faces.len()).map_err(|_| WriteError::Limit { what: "memory for the plan of a page", max: faces.len() as u64 })?;
    children.resize_with(extra + faces.len(), Vec::new);
    for (f, (k, behind)) in faces.iter().enumerate() {
        let place = u32::try_from(extra + f).unwrap_or(u32::MAX);
        let list = children.get_mut(pseudo + k).ok_or(WriteError::Mismatch("a new group's own figure is not in a group that is made"))?;
        if *behind {
            list.insert(0, place);
        } else {
            list.push(place);
        }
    }
    Ok(())
}

/// Who follows whom: a shape of the file, an earlier new shape, or nothing.
pub(super) fn anchored_order(diff: &PageDiff, top: &[u32], pseudo: usize) -> Vec<u32> {
    let mut after_ord: HashMap<u32, Vec<usize>> = HashMap::new();
    let mut after_new: HashMap<usize, Vec<usize>> = HashMap::new();
    let mut first: Vec<usize> = Vec::new();
    for (k, n) in diff.new.iter().enumerate().filter(|(_, n)| n.parent.is_none()) {
        match n.after {
            Anchor::First => first.push(k),
            Anchor::Ord(o) => after_ord.entry(o).or_default().push(k),
            Anchor::New(j) => after_new.entry(j).or_default().push(k),
        }
    }
    let mut out: Vec<u32> = Vec::with_capacity(top.len() + diff.new.len());
    let emit = |starts: &[usize], out: &mut Vec<u32>| {
        // Depth first, a stack of the new shapes still to be put: those after one shape come before those after the next.
        let mut stack: Vec<usize> = starts.iter().rev().copied().collect();
        while let Some(k) = stack.pop() {
            out.push(u32::try_from(pseudo + k).unwrap_or(u32::MAX));
            if let Some(next) = after_new.get(&k) {
                stack.extend(next.iter().rev().copied());
            }
        }
    };
    emit(&first, &mut out);
    for &ord in top {
        out.push(ord);
        if let Some(list) = after_ord.get(&ord) {
            emit(list, &mut out);
        }
    }
    out
}

/// The elements go where their anchors say: each after the element of the shape it follows, or first on the page; those after one anchor keep the
/// order they were made in.
pub(super) fn anchors_at(scan: &ScanPage, diff: &PageDiff) -> Result<Vec<usize>, WriteError> {
    let mut at: Vec<usize> = Vec::with_capacity(diff.new.len());
    for n in &diff.new {
        // A member of a new group is put inside the group's element: no place of its own (and no text of its own, below).
        if n.parent.is_some() {
            at.push(scan.open.1);
            continue;
        }
        at.push(match n.after {
            // First on the page, after the children the schema puts before the shapes.
            Anchor::First => scan.first_place.unwrap_or(scan.open.1),
            Anchor::Ord(o) => scan.unit(super::element(scan, o)?).1,
            Anchor::New(k) => *at.get(k).ok_or(WriteError::Mismatch("a new shape follows one that is not made yet"))?,
        });
    }
    Ok(at)
}

/// A member of a new group has no text of its own here: its element is inside its group's.
pub(super) fn write_new_texts(
    ed: &mut Editor<'_, '_>,
    scan: &ScanPage,
    diff: &PageDiff,
    tail: &str,
    texts: Vec<String>,
    at: &[usize],
) -> Result<(), WriteError> {
    let tops = texts.into_iter().enumerate().filter(|(k, _)| diff.new.get(*k).is_some_and(|n| n.parent.is_none()));
    if scan.empty {
        // A page written as an empty element (`<draw:page .../>`) ends where its start tag does: its last two bytes, `/>`, are replaced by `>`, the new shapes in the order
        // they were made and the end tag, in one edit **inside** the element, so that it goes with the element when the page is put in another place (an edit at
        // the edge of a unit that moves stays where the unit was).
        let end = scan.open.1;
        let mut body = String::from(">");
        for (_, text) in tops {
            body.push_str(&text);
        }
        body.push_str(tail);
        body.push_str(&format!("</{}>", scan.qname));
        ed.splicer.replace(end.saturating_sub(2), end, body);
    } else {
        for (k, text) in tops {
            ed.splicer.insert(*at.get(k).ok_or(WriteError::Mismatch("a new shape has no place"))?, text);
        }
    }
    Ok(())
}
