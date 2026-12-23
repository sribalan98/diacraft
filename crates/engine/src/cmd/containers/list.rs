//! Lists: the query `list.info` and the commands `list.insert` and `list.reorder`, as the reference app's list members are read, inserted and reordered.
//! The rules are in `draw/container/items.rs` and `docs/commands/containers.md` ("Lists"). Lengths are paper inches, as every command's are.

use serde_json::{Value, json};

use crate::Session;
use crate::cmd::params::{required_ids, target_page};
use crate::cmd::{CommandSpec, has_document, required_u32};
use crate::draw::container::{insert_items, list_info, reorder_items};
use crate::error::{Result, bad};

pub(in crate::cmd) fn specs() -> Vec<CommandSpec> {
    vec![
        cmd!(
            query "list.info",
            "List Properties",
            ["Classifier List"],
            None,
            "id: whole number, the shape that is a list (typed List by its User.msvStructureType); page: whole number, optional, the id of the page (default: the first page with the \
             shape). Answers {page, id, kind, direction, alignment, spacing, margin, header, items, laid}. Its kind is classifier, lanes, phases or other, and direction and alignment are \
             the numbers of the list's own cells (direction 0 left to right, 1 right to left, 2 top to bottom, 3 bottom to top). The lengths are paper inches, header is User.HdrHgt (null \
             where the list has none), items are the shapes the list holds in its order, and laid says whether DiaCraft lays the list out. A shape that is no list is refused in words",
            has_document,
            info
        ),
        cmd!(
            "list.insert",
            "Insert List Item",
            ["Classifier List"],
            None,
            "list: whole number, the classifier list; ids: array of whole numbers, the shapes of the page's own list to put in it, in the \
             order they go; at: whole number, optional. The place of the first of them, counted from 1. Left out, or past the end, it is \
             the end, and below 1 it is 1; page: whole number, optional, the id of the page (default: the first page with the list). A \
             shape already in the list is passed over. A shape the list does not take is refused in words (its categories, DoNotContain, a \
             list, a callout, a connector, a PinX or PinY held by BOUND, GUARD or SETATREF, an item of a locked list). So is a list under \
             Lock Container or on a locked layer. The list is laid out in the same step. Answers {page, list, inserted, items}",
            has_document,
            insert
        ),
        cmd!(
            "list.reorder",
            "Reorder List Item",
            ["Classifier List"],
            None,
            "list: whole number, the list; ids: array of whole numbers, items of the list, which move together and keep the order \
             they have; at: whole number, the place of the first of them, counted from 1. A place past either end is the nearest \
             valid one; page: whole number, optional, the id of the page (default: the first page with the list). A shape that is no \
             item of the list and a list under Lock Container are refused in words. A classifier list and a list of lanes or phases \
             are laid out in the same step, any other list has its order changed and nothing moved. Answers {page, list, items}",
            has_document,
            reorder
        ),
    ]
}

/// The 1-based place `at` names: a whole number, and one below 1 is 1.
fn place_of(p: &Value, cmd: &str) -> Result<Option<usize>> {
    match p.get("at") {
        None | Some(Value::Null) => Ok(None),
        Some(v) => {
            let n = v.as_i64().ok_or_else(|| bad(cmd, "`at` must be a whole number"))?;
            Ok(Some(usize::try_from(n.max(1)).unwrap_or(usize::MAX)))
        }
    }
}

/// `list.info`.
fn info(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "list.info";
    let id = required_u32(p, "id", ID)?;
    let page = target_page(s, p, &[id], ID)?;
    let doc = s.document_or(ID)?;
    let found = list_info(doc, page, id).map_err(|problem| problem.into_engine(ID))?;
    let Some(i) = found else { return Err(bad(ID, format!("shape {id} is no list (its User.msvStructureType is not List)"))) };
    Ok(json!({
        "page": page,
        "id": id,
        "kind": i.kind.word(),
        "direction": i.direction,
        "alignment": i.alignment,
        "spacing": i.spacing,
        "margin": i.margin,
        "header": i.header,
        "items": i.items,
        "laid": i.laid,
    }))
}

/// `list.insert`.
fn insert(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "list.insert";
    let list = required_u32(p, "list", ID)?;
    let ids = required_ids(p, "ids", ID)?;
    let at = place_of(p, ID)?;
    let page = target_page(s, p, &[list], ID)?;
    s.edit_if("Insert List Item", |doc| {
        let inserted = insert_items(doc, page, list, &ids, at).map_err(|problem| problem.into_engine(ID))?;
        let items = list_info(doc, page, list).map_err(|problem| problem.into_engine(ID))?.map(|i| i.items).unwrap_or_default();
        let changed = !inserted.is_empty();
        Ok((json!({ "page": page, "list": list, "inserted": inserted, "items": items }), changed))
    })
}

/// `list.reorder`.
fn reorder(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "list.reorder";
    let list = required_u32(p, "list", ID)?;
    let ids = required_ids(p, "ids", ID)?;
    let at = place_of(p, ID)?.ok_or_else(|| bad(ID, "missing `at`: the place of the first of the items, counted from 1"))?;
    let page = target_page(s, p, &[list], ID)?;
    s.edit("Reorder List Item", |doc| {
        let items = reorder_items(doc, page, list, &ids, at).map_err(|problem| problem.into_engine(ID))?;
        Ok(json!({ "page": page, "list": list, "items": items }))
    })
}
