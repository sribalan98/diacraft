//! The shapes directly inside a group (`shape.members`), so that a program that opens a drawing it did not make can find them by id and ask again for each that is a group itself. It only reads.

use diacraft_doc::Document;

use super::is_group;
use crate::draw::Problem;
use crate::draw::scan::Named;
use crate::draw::select::MAX_SELECT_TYPE_SHAPES;

/// One shape directly inside a group.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Member {
    pub id: u32,
    /// Whether it is a group itself, whose members another call lists.
    pub group: bool,
}

/// The shapes directly inside the group `id` of page `page`, in its order (back to front), and how many were left unread because it holds more than
/// [`MAX_SELECT_TYPE_SHAPES`], the most a selection by type reads of a page. A deleted member is no member. A shape that is not on the page, and one that is no group,
/// are refused in words.
pub(crate) fn direct_members(doc: &Document, page: u32, id: u32) -> Result<(Vec<Member>, usize), Problem> {
    let at = Named::of(doc, page, [id])?.require(id)?;
    let Some(shape) = doc.shape(&at).filter(|shape| is_group(shape)) else { return Err(Problem::bad(format!("shape {id} is not a group"))) };
    let members = shape
        .children
        .iter()
        .take(MAX_SELECT_TYPE_SHAPES)
        .filter(|member| !member.del)
        .map(|member| Member { id: member.id, group: is_group(member) })
        .collect();
    Ok((members, shape.children.len().saturating_sub(MAX_SELECT_TYPE_SHAPES)))
}
