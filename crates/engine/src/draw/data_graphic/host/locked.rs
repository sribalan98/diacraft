//! What a command that draws, takes off or deletes data graphics asks first: that none of the shapes it writes is on a locked layer, and
//! that none of the shapes it deletes is locked against deletion.

use std::collections::HashSet;

use diacraft_doc::Document;

use super::places_of;
use crate::draw::data_graphic::page;
use crate::draw::shapes::{delete_shapes, subtree_ids};
use crate::draw::{Problem, layers, protect};

/// `hosts`, when neither one of them nor a part of the data graphic it holds is on a locked layer of page `page_id`. A part on the layer of data graphics is drawn again
/// and taken off though that layer is locked.
pub(super) fn unlocked_hosts<I: AsRef<[u32]>>(doc: &Document, page_id: u32, hosts: I) -> Result<I, Problem> {
    if layers::has_locked_layer(doc, page_id) {
        layers::refuse_locked(doc, page_id, hosts.as_ref())?;
        let mut parts = Vec::new();
        for at in places_of(doc, page_id, hosts.as_ref())? {
            let members = doc.shape(&at).into_iter().flat_map(|host| host.children.iter().filter(|c| page::is_member(doc, c)));
            parts.extend(members.flat_map(|member| subtree_ids(member)));
        }
        if let Some((id, layer)) = layers::locked_besides(doc, page_id, &parts, 1, page::find_data_layer(doc, page_id)?)?.pop() {
            return Err(Problem::bad(layers::locked_words(id, &layer)));
        }
    }
    Ok(hosts)
}

/// Refuses a drawing that would delete a shape locked against deletion: a member of `going`, which goes, or a part of a member of `stay`, which keeps its `ID` and is
/// written again with new parts. `hosts` are the shapes drawn.
pub(super) fn refuse_deleting_parts(doc: &Document, page_id: u32, hosts: &[u32], stay: &HashSet<u32>, going: &[u32]) -> Result<(), Problem> {
    let mut deleted = going.to_vec();
    for at in places_of(doc, page_id, hosts)? {
        let staying = doc.shape(&at).into_iter().flat_map(|host| host.children.iter().filter(|c| !c.del && stay.contains(&c.id)));
        deleted.extend(staying.flat_map(|member| member.children.iter().filter(|part| !part.del).map(|part| part.id)));
    }
    protect::refuse_deleting_locked(doc, page_id, &deleted)
}

/// Refuses when one of the design graphics `graphics`, or a part of one, is on a locked layer or is locked against deletion: a command that takes graphics away asks
/// before its first write.
pub(in crate::draw) fn refuse_locked_going(doc: &Document, page_id: u32, graphics: &[u32]) -> Result<(), Problem> {
    layers::refuse_locked(doc, page_id, graphics)?;
    layers::refuse_locked_in_group(doc, page_id, graphics, "deleted")?;
    protect::refuse_deleting_locked(doc, page_id, graphics)
}

/// Deletes the design graphics `graphics` of page `page_id`, refused when one is on a locked layer or locked against deletion.
pub(in crate::draw) fn delete_graphics(doc: &mut Document, page_id: u32, graphics: &[u32]) -> Result<(), Problem> {
    refuse_locked_going(doc, page_id, graphics)?;
    delete_shapes(doc, page_id, graphics).map(|_| ())
}
