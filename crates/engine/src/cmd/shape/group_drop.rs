//! What the commands that place shapes do with a group the shapes were let go over (`into_group`). The rules are in `draw/group/group_drop.rs`.

use diacraft_doc::Document;
use serde_json::{Value, json};

use crate::draw::Problem;
use crate::draw::group_drop::{Joined, join};

/// Puts the shapes `ids` into the group `into`, if one is named, as a drop does. No group named is no join: a paste, a duplicate and a move of a program name none.
pub(in crate::cmd) fn join_dropped(doc: &mut Document, page: u32, into: Option<u32>, ids: &[u32]) -> Result<Joined, Problem> {
    match into {
        Some(group) => join(doc, page, group, ids),
        None => Ok(Joined::default()),
    }
}

/// Adds what a join did to the answer of the command: `group` and `joined` when shapes joined, and the words of why not in `notes`.
pub(in crate::cmd) fn note_joined(out: &mut Value, joined: &Joined) {
    if let (Some(group), Some(map)) = (joined.group, out.as_object_mut()) {
        map.insert("group".to_owned(), json!(group));
        map.insert("joined".to_owned(), json!(joined.ids));
    }
    crate::cmd::shape::add_notes(out, joined.notes.clone());
}
