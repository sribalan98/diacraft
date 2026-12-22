//! `shape.rename` and `style.rename`: the name a person gives a shape or a style.

use std::sync::Arc;

use diacraft_doc::{Document, Shape, ShapeList};
use serde_json::{Value, json};

use crate::cmd::masters::set_raw;
use crate::cmd::params::{optional_whole, page_for};
use crate::cmd::{CommandSpec, has_document, required_text, required_u32};
use crate::draw::{self, Renames, checked_name, held_by_a_peer, reads_as_another, same_name};
use crate::error::{Result, bad, failed, shown};
use crate::{Session, undo_label};

pub(in crate::cmd) fn specs() -> Vec<CommandSpec> {
    vec![
        cmd!(
            "shape.rename",
            "Shape Name",
            ["Developer", "Shape Design"],
            None,
            "id: whole number, the shape to rename; page: whole number, optional, the id of the page (default: the first page that holds \
             the shape); name: text, the name it takes, trimmed, 1 to 255 characters with no control character. No other shape of the \
             same level (the page's top level or one group's members) holds it in any case, and it reads Sheet.<number> only with the \
             shape's own id. Name and NameU are written and marked as given by a person, and ID and text stay. A formula or link that \
             read the shape by its old name reads it by Sheet.<ID>, so no value changes. One undo step named Special Properties",
            has_document,
            rename_shape
        ),
        cmd!(
            "style.rename",
            "Rename Style",
            ["Developer", "Show/Hide"],
            None,
            "id: whole number, the id of the style sheet to rename; \
             name: text, the name it takes, trimmed, 1 to 255 characters with no control character, which no other style holds in any case. \
             A built-in style (No Style, Text Only, None, Normal, Guide, Theme, Connector) keeps its name. Name is written and NameU too where the two were equal and no formula reads the style by NameU. \
             Shapes hold a style by its ID, so none changes. One undo step named Rename Style",
            has_document,
            rename_style
        ),
    ]
}

/// Renames a shape → `{id, page, name, was}`.
fn rename_shape(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "shape.rename";
    let id = required_u32(p, "id", ID)?;
    let name = checked_name(required_text(p, "name", ID)?).map_err(|why| bad(ID, why))?.to_owned();
    if let Some(why) = reads_as_another(&name, id) {
        return Err(bad(ID, why));
    }
    let doc = s.document_or(ID)?;
    let page = page_for(doc, optional_whole(p, "page", ID)?, &[id], ID)?;
    s.edit_if(undo_label::SPECIAL_PROPERTIES, |doc| {
        let at = draw::require_shape_ref(doc, page, id).map_err(|e| e.into_engine(ID))?;
        if held_by_a_peer(doc, &at, &name) {
            return Err(bad(ID, format!("{} is the name of another shape.", shown(&name))));
        }
        let shape = doc.shape(&at).ok_or_else(|| failed(ID, "the shape is no longer there"))?;
        let was = shape.name.as_deref().or(shape.name_u.as_deref()).map(str::to_owned);
        let answer = json!({ "id": id, "page": page, "name": name, "was": was });
        if shape.name.as_deref() == Some(name.as_str()) && shape.name_u.as_deref() == Some(name.as_str()) {
            return Ok((answer, false));
        }
        let mut renames = Renames::default();
        let renaming = renames.plan(doc, page, &at, &name).map_err(|e| e.into_engine(ID))?;
        let was_drawn = doc.clone();
        let shape = draw::shape_mut(doc, page, &at.path).ok_or_else(|| failed(ID, "the shape is no longer there"))?;
        write_shape_name(shape, &name);
        renames.apply(doc, renaming).and_then(|()| renames.finish(doc, &was_drawn)).map_err(|e| e.into_engine(ID))?;
        Ok((answer, true))
    })
}

/// `Name` and `NameU` as a person gave them.
fn write_shape_name(shape: &mut Shape, name: &str) {
    let name: Arc<str> = Arc::from(name);
    shape.name = Some(Arc::clone(&name));
    shape.name_u = Some(name);
    set_raw(&mut shape.raw, "IsCustomName", "1");
    set_raw(&mut shape.raw, "IsCustomNameU", "1");
}

/// Renames a style sheet → `{id, name, was}`.
fn rename_style(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "style.rename";
    let id = required_u32(p, "id", ID)?;
    let name = checked_name(required_text(p, "name", ID)?).map_err(|why| bad(ID, why))?.to_owned();
    s.edit_if(undo_label::RENAME_STYLE, |doc| {
        let at = doc.styles.iter().position(|style| style.id == id).ok_or_else(|| bad(ID, format!("there is no style {id}")))?;
        let style = doc.styles.get(at).ok_or_else(|| failed(ID, "the style is no longer there"))?;
        if draw::is_built_in_style(style) {
            return Err(bad(ID, "A built-in style keeps its name."));
        }
        if doc.styles.iter().any(|other| other.id != id && (same_name(other.name.as_deref(), &name) || same_name(other.name_u.as_deref(), &name))) {
            return Err(bad(ID, format!("{} is the name of another style.", shown(&name))));
        }
        let was = style.name.as_deref().or(style.name_u.as_deref()).map(str::to_owned);
        let answer = json!({ "id": id, "name": name, "was": was });
        if style.name.as_deref() == Some(name.as_str()) {
            return Ok((answer, false));
        }
        // A formula reads a style by its `NameU`: that name stays where a formula reads it.
        let universal = style.name == style.name_u && style.name_u.as_deref().is_none_or(|held| !read_by_name(doc, held));
        let style = Arc::make_mut(doc.styles.get_mut(at).ok_or_else(|| failed(ID, "the style is no longer there"))?);
        style.name = Some(Arc::from(name.as_str()));
        set_raw(&mut style.raw, "IsCustomName", "1");
        if universal {
            style.name_u.clone_from(&style.name);
            set_raw(&mut style.raw, "IsCustomNameU", "1");
        }
        Ok((answer, true))
    })
}

/// Whether a formula anywhere in the drawing reads the style of the universal name `name` (`Styles!<name>!`).
fn read_by_name(doc: &Document, name: &str) -> bool {
    let sheet_reads = |sheet: &Arc<diacraft_doc::Sheet>| draw::reads_style(sheet, name);
    let shapes_read = |list: &ShapeList| {
        let mut stack: Vec<&ShapeList> = vec![list];
        while let Some(list) = stack.pop() {
            for shape in list.iter() {
                if sheet_reads(&shape.sheet) {
                    return true;
                }
                stack.push(&shape.children);
            }
        }
        false
    };
    sheet_reads(&doc.sheet)
        || doc.styles.iter().any(|style| sheet_reads(&style.sheet))
        || doc.pages.iter().any(|page| sheet_reads(&page.sheet) || shapes_read(&page.shapes))
        || doc.masters.iter().any(|master| sheet_reads(&master.sheet) || shapes_read(&master.shapes))
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/cmd/shape/rename/tests.rs"]
mod tests;
