//! `shape.actions` and `shape.run_action`: the items of a shape's shortcut menu, which are the rows of its `Actions` section, and the choice of one. The rules are
//! (`draw/behavior/actions.rs`): an item runs the behaviour its built-in master declares for the row, or a formula that sets cells or calls an application command DiaCraft has a command for.
//! Listing the items works no formula out, and no code of a file is run. A dialog is named in the answer and never opened by a command.

use serde_json::{Value, json};

use crate::Session;
use crate::cmd::params::{optional_whole, page_for};
use crate::cmd::{CommandSpec, arrange, has_document, required_text, required_u32};
use crate::draw::actions::{self, Behaviour, Dialog, Effect, Item, RowBehaviour};
use crate::error::{Result, failed};
use crate::undo_label;

pub(in crate::cmd) fn specs() -> Vec<CommandSpec> {
    vec![
        cmd!(
            query "shape.actions",
            "Shape Actions",
            [],
            None,
            "id: whole number, the shape; page: whole number, optional, the id of the page (default: the first page with the shape). Answers {page, id, items}: the items of the shape's shortcut menu in the order it shows them, those of its own \
             Actions rows and its master's. Each is {row, label, menu, access_key, access_at, enabled, checked, begins_group, at_bottom, effect, why, children}. Its row is the name of the row (what shape.run_action takes), label the text the menu \
             shows and menu the cell's text with its marks, which the label lacks. A leading % puts an item at the bottom, a _ first or after it puts a separator above, and an & before a letter makes it the access key. Its access_key is that \
             letter and access_at its place in the label from 0 (null for none). Its children are the items of the item's submenu, each as an item of the menu is and with none of its own: an item that has some opens them, runs nothing itself and \
             has the effect null. Its checked and begins_group (a separator goes above) are as the row says. Its effect is what the item does when DiaCraft can run it: set_cells for a formula whose SETF calls write cells, shape_data, \
             flip_horizontal, flip_vertical, bring_forward, bring_to_front, send_backward or send_to_back. It may also be an effect the built-in master of the shape declares for the row (restore_default_size, choose, toggle, step, ask_shape_data, \
             line_ends or a stencil's own word), else null. Its why is the words that say why it cannot be chosen (null when it can). It is a disabled or read-only row, a call of an add-on, a macro or a function DiaCraft does not run, a formula \
             that sets nothing, or an item with no formula, whose effect is unknown. No formula is worked out to list the items. Invisible rows and rows with no text are left out, and a shape with more than 256 Actions rows is refused in words",
            has_document,
            list
        ),
        cmd!(
            "shape.run_action",
            "Run Shape Action",
            [],
            None,
            "id: whole number, the shape; row: text, the name of a row shape.actions lists, in any letter case; page: whole number, optional, the id of the page (default: the first page with the shape). Chooses the item. A behaviour the shape's built-in \
             master declares for the row runs while the row holds no formula or the master's own. It writes cells of this shape alone, all or nothing and one undo step, and answers changed (false for a choice already made, which is no step). Or it writes \
             nothing and answers opens with the dialog's word (ask_shape_data with rows, line_ends, or a stencil's own), which a window opens and a program does not. Otherwise a formula that calls SETF runs (effect set_cells). It is worked out once on \
             the shape, and the cells its SETF calls name are then written in the order the calls were reached, whatever GUARD or a Protection lock says. What reads them is worked out, all in one undo step named Shape Action. A cell that is not there and \
             a shape on a locked layer are left as they are and counted in notes, and the item is refused when nothing it asks for can be done. At most 64 writes are made, the others counted in setf_dropped. A formula that is the one call DOCMD(n) of an \
             application command DiaCraft has a command for runs too (1045 to 1048 the order of the shapes, 1057 and 1058 the flips, 1312 the Shape Data window). Beside SETF calls it runs after their writes in the same step. A flip or a change of order \
             is one undo step, as that command is, and the Shape Data item writes nothing and answers opens shape_data, which a window opens and a program does not. No code of a file is run: an item that calls an add-on or a macro anywhere in its formula \
             is refused. Answers {page, id, row, effect} (with opens, changed, notes in words, or the command's own answer under result). An item that cannot be chosen, and one that opens a submenu, is refused in words and changes nothing",
            has_document,
            run
        ),
        cmd!(
            "shape.restore_default_size",
            "Set to Default Size",
            [],
            None,
            "id: whole number, the shape; page: whole number, optional, the id of the page (default: the first page with the shape). \
             Sets Width and Height back to the User.DefaultWidth and User.DefaultHeight of the shape (a constant times its DropOnPageScale), the pin kept, for a shape whose built-in master declares this effect, whether or not its menu shows the row. \
             It is refused in words, with nothing changed, where the row is disabled, read only or holds a formula of its own. So is a call on a locked layer, against a size lock or GUARD, and for a default size that is missing or not more than 0. \
             Answers {page, id, effect, changed} (notes: in words, the containers on locked layers that were not fitted). A shape at its default size is no undo step. Opens nothing",
            has_document,
            restore
        ),
    ]
}

/// The page the shape is on: the one named, else the first with the shape.
fn target(s: &Session, p: &Value, cmd: &str) -> Result<(u32, u32)> {
    let id = required_u32(p, "id", cmd)?;
    let named = optional_whole(p, "page", cmd)?;
    let doc = s.document_or(cmd)?;
    Ok((page_for(doc, named, &[id], cmd)?, id))
}

fn item_json(item: &Item) -> Value {
    json!({
        "row": item.row,
        "label": item.label,
        "menu": item.menu,
        "access_key": item.access.map(|access| access.key),
        "access_at": item.access.map(|access| access.at),
        "enabled": item.enabled(),
        "checked": item.checked,
        "begins_group": item.begins_group,
        "at_bottom": item.at_bottom,
        "effect": item.word().filter(|_| item.enabled()),
        "why": item.why.map(actions::Reason::words),
        "children": item.submenu.iter().map(item_json).collect::<Vec<_>>(),
    })
}

/// → `{page, id, items}`.
fn list(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "shape.actions";
    let (page, id) = target(s, p, ID)?;
    let doc = s.document_or(ID)?;
    let items = actions::menu(doc, page, id).map_err(|problem| problem.into_engine(ID))?;
    Ok(json!({ "page": page, "id": id, "items": items.iter().map(item_json).collect::<Vec<_>>() }))
}

/// → `{page, id, row, effect, opens}` for the Shape Data item, `{page, id, row, effect, changed, notes}` for one that sets cells, else `{page, id, row, effect, result}`.
fn run(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "shape.run_action";
    let (page, id) = target(s, p, ID)?;
    let row = required_text(p, "row", ID)?;
    let doc = s.document_or(ID)?;
    let item = actions::item(doc, page, id, row).map_err(|problem| problem.into_engine(ID))?;
    if let Some(why) = item.why {
        return Err(failed(ID, format!("`{}` cannot be chosen: {}", crate::error::shown(&item.label), why.words())));
    }
    if !item.submenu.is_empty() {
        return Err(failed(ID, format!("`{}` opens a submenu and does nothing itself: choose one of its items", crate::error::shown(&item.label))));
    }
    if item.own.is_some() {
        return run_own(s, page, id, &item);
    }
    let effect = item.effect.ok_or_else(|| failed(ID, "the item has no command DiaCraft runs"))?;
    if effect == Effect::SetCells {
        return set_cells(s, page, id, &item);
    }
    let mut answer = json!({ "page": page, "id": id, "row": item.row, "effect": effect.word() });
    let result = perform(s, effect, page, id)?;
    if let Some(map) = answer.as_object_mut() {
        match result {
            Some(result) => map.insert("result".to_owned(), result),
            None => map.insert("opens".to_owned(), json!(effect.word())),
        };
    }
    Ok(answer)
}

/// Runs the command of `effect` on the shape. → its answer, none for a window to open, which a command does not do.
fn perform(s: &mut Session, effect: Effect, page: u32, id: u32) -> Result<Option<Value>> {
    let flip = |s: &mut Session, axis: &str| arrange::flip(s, &json!({ "ids": [id], "axis": axis, "page": page })).map(Some);
    let order = |s: &mut Session, to: &str| arrange::order(s, &json!({ "ids": [id], "to": to, "page": page })).map(Some);
    match effect {
        Effect::ShapeData | Effect::SetCells => Ok(None),
        Effect::FlipVertical => flip(s, "vertical"),
        Effect::FlipHorizontal => flip(s, "horizontal"),
        Effect::BringForward => order(s, "forward"),
        Effect::BringToFront => order(s, "front"),
        Effect::SendBackward => order(s, "backward"),
        Effect::SendToBack => order(s, "back"),
    }
}

/// Sets the cells the formula of `item` asks for and runs the commands it asks for beside them, as one undo step: none where nothing changes.
fn set_cells(s: &mut Session, page: u32, id: u32, item: &Item) -> Result<Value> {
    const ID: &str = "shape.run_action";
    let options = crate::cmd::sheet::options_of(s);
    let revision = s.revision();
    let steps = |s: &mut Session| -> Result<(Vec<String>, Option<&'static str>)> {
        let ran = s.edit_if(undo_label::SHAPE_ACTION, |doc| {
            let ran = actions::set_cells::run(doc, (page, id), &item.row, &options).map_err(|problem| problem.into_engine(ID))?;
            Ok((ran, true))
        })?;
        let mut opens = None;
        for effect in &ran.commands {
            if perform(s, *effect, page, id)?.is_none() {
                opens = Some(effect.word());
            }
        }
        Ok((ran.notes, opens))
    };
    let (notes, opens) = if s.in_group() { steps(s)? } else { s.grouped(undo_label::SHAPE_ACTION, steps)? };
    let mut answer =
        json!({ "page": page, "id": id, "row": item.row, "effect": Effect::SetCells.word(), "changed": s.revision() != revision, "notes": notes });
    if let (Some(map), Some(word)) = (answer.as_object_mut(), opens) {
        map.insert("opens".to_owned(), json!(word));
    }
    Ok(answer)
}

/// Runs the behaviour a built-in master declares for the row of `item`.
fn run_own(s: &mut Session, page: u32, id: u32, item: &Item) -> Result<Value> {
    const ID: &str = "shape.run_action";
    let doc = s.document_or(ID)?;
    let rows = actions::declared_rows_of(doc, page, id);
    let declared = actions::row_of(&rows, &item.row).ok_or_else(|| failed(ID, "the item has no command DiaCraft runs"))?;
    let behaviour = declared.behaviour;
    let mut answer = json!({ "page": page, "id": id, "row": item.row, "effect": behaviour.word() });
    let label = match behaviour {
        Behaviour::Open(dialog) => {
            if let Some(map) = answer.as_object_mut() {
                map.insert("opens".to_owned(), json!(dialog.word()));
                if let Dialog::ShapeData(rows) = dialog {
                    map.insert("rows".to_owned(), json!(rows));
                }
            }
            return Ok(answer);
        }
        Behaviour::RestoreDefaultSize => "Set to Default Size",
        Behaviour::Choose { .. } | Behaviour::Toggle { .. } | Behaviour::Step { .. } | Behaviour::Run(_) | Behaviour::Make(_) => {
            undo_label::SHAPE_ACTION
        }
    };
    apply_effect(s, ID, label, (page, id), (declared.row, behaviour, &rows), answer)
}

/// Makes the writes of a declared behaviour as one undo step, none where nothing changes, and says in `changed` which it was.
fn apply_effect(
    s: &mut Session,
    command: &str,
    label: &str,
    (page, id): (u32, u32),
    (row, behaviour, rows): (&str, Behaviour, &[RowBehaviour]),
    mut answer: Value,
) -> Result<Value> {
    let revision = s.revision();
    // Any shape the effect makes takes an `ID` above every one the session has given on the page and the file it saved from holds (`Session::id_floor`).
    let above = s.id_floor(page);
    let mut answer = s.edit_if(label, |doc| {
        let passed = actions::apply::run(doc, (page, id), row, behaviour, rows, above).map_err(|problem| problem.into_engine(command))?;
        crate::cmd::container::note_locked(doc, page, &passed, &mut answer).map_err(|problem| problem.into_engine(command))?;
        Ok((answer, true))
    })?;
    // The `ID`s it gave are noted as given.
    if matches!(behaviour, Behaviour::Make(_))
        && let Some((highest, _)) = s.page_stats(page)
    {
        s.note_id(page, highest);
    }
    if let Some(map) = answer.as_object_mut() {
        map.insert("changed".to_owned(), json!(s.revision() != revision));
    }
    Ok(answer)
}

/// `shape.restore_default_size`: the effect of a Set to Default Size row, asked for directly.
fn restore(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "shape.restore_default_size";
    let (page, id) = target(s, p, ID)?;
    let doc = s.document_or(ID)?;
    let (row, rows) = actions::restoring_row(doc, page, id).map_err(|problem| problem.into_engine(ID))?;
    let answer = json!({ "page": page, "id": id, "effect": Behaviour::RestoreDefaultSize.word() });
    apply_effect(s, ID, "Set to Default Size", (page, id), (row, Behaviour::RestoreDefaultSize, &rows), answer)
}
