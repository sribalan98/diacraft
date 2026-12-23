//! `shape.members`: the shapes directly inside a group, which no other query lists (`select.by_type` lists a page's top-level shapes only). The reading is in `draw/group/members/list.rs`, the rule in `docs/commands/shapes.md`.

use serde_json::{Value, json};

use crate::Session;
use crate::cmd::params::{optional_whole, page_for};
use crate::cmd::{CommandSpec, has_document, required_u32};
use crate::draw;
use crate::error::Result;

pub(in crate::cmd) fn specs() -> Vec<CommandSpec> {
    vec![cmd!(
        query "shape.members",
        "List Group Members",
        [],
        None,
        "id: whole number, the group shape; page: whole number, optional, the id of the page (default: the first page with \
         the shape). The answer is {page, id, members, count, unread?}: members is the shapes directly inside the group in \
         its order (back to front), each {id, group}. In each, group says the member is itself a group, whose members \
         another call with its id lists. At most 50,000 members are read, the number of top-level shapes select.by_type \
         reads, and unread says how many were left. A shape that is not a group is refused in words, and nothing is changed",
        has_document,
        list_members
    )]
}

/// The members of a group → `{page, id, members, count, unread?}`.
fn list_members(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "shape.members";
    let id = required_u32(p, "id", ID)?;
    let named = optional_whole(p, "page", ID)?;
    let doc = s.document_or(ID)?;
    let page = page_for(doc, named, &[id], ID)?;
    let (members, unread) = draw::direct_members(doc, page, id).map_err(|problem| problem.into_engine(ID))?;
    let count = members.len();
    let listed: Vec<Value> = members.iter().map(|member| json!({ "id": member.id, "group": member.group })).collect();
    let mut out = json!({ "page": page, "id": id, "members": listed, "count": count });
    if unread > 0
        && let Some(map) = out.as_object_mut()
    {
        map.insert("unread".to_owned(), json!(unread));
    }
    Ok(out)
}
