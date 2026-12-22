//! The Quick Shapes commands: `stencil.quick`, adding and removing masters, resetting a stencil and its icon.

use std::sync::Arc;

use serde_json::{Value, json};

use super::{listing_units, master_key, resize_builtin, resize_masters, stencil_for_use};
use crate::Session;
use crate::cmd::params::optional_whole;
use crate::cmd::{optional_text, required_text};
use crate::error::{Result, bad, failed, shown};
use crate::stencil::quick::{self, Held, View};
use crate::stencil::{self, IconError};

/// The answer of `stencil.quick` with the built-in masters of its groups and its offer sized for `units`.
fn sized_quick(mut answer: Value, units: stencil::Units) -> Value {
    resize_builtin(&mut answer, "stencils", units);
    resize_masters(answer.get_mut("offer").and_then(|o| o.get_mut("masters")), units);
    answer
}

/// Reads the stencil `p` names as `stencil` if it is a bundled one that is closed ([`stencil_for_use`]), so that its Quick Shapes can be set from a search result.
fn hold_named(s: &mut Session, p: &Value, cmd: &str) -> Result<()> {
    if let Some(id) = optional_text(p, "stencil", cmd)? {
        stencil_for_use(s, id, cmd)?;
    }
    Ok(())
}

/// The stencil `p` names as `stencil`, among the built-in stencils and the open files.
fn view_named<'a>(opened: &'a stencil::OpenedStencils, p: &Value, cmd: &str) -> Result<View<'a>> {
    let id = required_text(p, "stencil", cmd)?;
    View::find(opened, id).ok_or_else(|| bad(cmd, format!("no stencil `{}` (see stencil.list)", shown(id))))
}

/// The answer about one stencil's Quick Shapes: `{stencil, name, builtin, customized, masters}`.
fn group_json(view: &View<'_>, held: &Held) -> Value {
    let (items, customized) = view.group(held);
    let masters: Vec<Value> = items.into_iter().map(|i| i.json).collect();
    json!({ "stencil": view.id(), "name": view.name(), "builtin": view.is_builtin(), "customized": customized, "masters": masters })
}

/// The Quick Shapes of the stencils → `{stencils: [{stencil, name, builtin, customized, masters}], offer: {stencil, masters}, readable}`. With `stencil` it is that stencil's group (and its
/// `offer`: the first four masters of the group that the AutoConnect strip may offer, or the stencil's first four that it may where the group has none), and without it, or as `quick`, **the
/// Quick Shapes stencil**: the group of every open stencil in the order the window lists them, and the offer of the first four among them that the strip may offer. A strip may offer no
/// connector, no part of a structure and nothing of a stencil that does not feed it (`stencil/catalogue/quick.rs`), and where that leaves nothing, `offer` is the first open
/// stencil's that feeds it, and its `stencil` says which. `readable` is false when the drawing holds data that cannot be read, which then shows the stencils' own groups. Works without a
/// drawing (it shows the stencils' own).
pub(super) fn quick(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "stencil.quick";
    let read = Held::of(s.document());
    let readable = read.is_ok();
    let held = read.unwrap_or_default();
    let units = listing_units(s, p, ID)?;
    let opened = s.stencils();
    let which = optional_text(p, "stencil", ID)?.map(str::trim).filter(|t| !t.is_empty() && !t.eq_ignore_ascii_case("quick"));
    let Some(id) = which else {
        let views = View::open(opened);
        let stencils: Vec<Value> = views.iter().map(|v| group_json(v, &held)).collect();
        let gathered: Vec<Value> = quick::offer_gathered(opened, &held).into_iter().map(|(_, item)| item.json).collect();
        // No Quick Shape of an open stencil feeds the strip: the first open stencil that feeds it does.
        let (from, offered) = if gathered.is_empty() {
            quick::first_offer(opened, &held)
                .map_or(("quick".to_owned(), Vec::new()), |(id, items)| (id, items.into_iter().map(|i| i.json).collect()))
        } else {
            ("quick".to_owned(), gathered)
        };
        return Ok(sized_quick(json!({ "stencils": stencils, "offer": { "stencil": from, "masters": offered }, "readable": readable }), units));
    };
    let view = View::find(opened, id).ok_or_else(|| bad(ID, format!("no stencil `{}` (see stencil.list)", shown(id))))?;
    let (from, items) = quick::offer_from(opened, &view, &held);
    let offered: Vec<Value> = items.into_iter().map(|i| i.json).collect();
    Ok(sized_quick(json!({ "stencils": [group_json(&view, &held)], "offer": { "stencil": from, "masters": offered }, "readable": readable }), units))
}

/// What a command that changes a group answers: the group, and whether the drawing changed.
fn changed_group(view: &View<'_>, held: &Held, changed: bool) -> Value {
    let mut v = group_json(view, held);
    if let Some(map) = v.as_object_mut() {
        map.insert("changed".to_owned(), json!(changed));
    }
    v
}

/// Adds a master to the Quick Shapes of a stencil (`at`: its place; a master that is in them is moved there) → the group as `stencil.quick` has it, and `changed`. No undo step: the
/// choice is a setting of the drawing, kept in every format.
pub(super) fn add_quick(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "stencil.add_quick";
    hold_named(s, p, ID)?;
    let opened = s.stencils().clone();
    let view = view_named(&opened, p, ID)?;
    let key = master_key(p, ID)?;
    let at = optional_whole(p, "at", ID)?.map(|n| usize::try_from(n).unwrap_or(usize::MAX));
    let master =
        view.resolve(&key).ok_or_else(|| bad(ID, format!("no master `{}` in the stencil `{}` (see stencil.list)", shown(&key), shown(view.id()))))?;
    s.edit_view(ID, |doc| {
        let mut held = Held::of(Some(doc)).map_err(|e| failed(ID, e.words()))?;
        quick::add(&mut held, &view, &master, at).map_err(|e| failed(ID, e.words()))?;
        let changed = held.write(doc).map_err(|e| failed(ID, e.words()))?;
        Ok((changed_group(&view, &held, changed), changed))
    })
}

/// Takes a master out of the Quick Shapes of a stencil (below the divider again) → the group, and `changed` (false for a master that was not in it).
pub(super) fn remove_quick(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "stencil.remove_quick";
    hold_named(s, p, ID)?;
    let opened = s.stencils().clone();
    let view = view_named(&opened, p, ID)?;
    let key = master_key(p, ID)?;
    let master =
        view.resolve(&key).ok_or_else(|| bad(ID, format!("no master `{}` in the stencil `{}` (see stencil.list)", shown(&key), shown(view.id()))))?;
    s.edit_view(ID, |doc| {
        let mut held = Held::of(Some(doc)).map_err(|e| failed(ID, e.words()))?;
        quick::remove(&mut held, &view, &master).map_err(|e| failed(ID, e.words()))?;
        let changed = held.write(doc).map_err(|e| failed(ID, e.words()))?;
        Ok((changed_group(&view, &held, changed), changed))
    })
}

/// Reset Stencil: the stencil's Quick Shapes are its own again → the group, and `changed` (false when the drawing had not set them).
pub(super) fn reset_stencil(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "stencil.reset";
    let opened = s.stencils().clone();
    let view = view_named(&opened, p, ID)?;
    s.edit_view(ID, |doc| {
        let mut held = Held::of(Some(doc)).map_err(|e| failed(ID, e.words()))?;
        quick::reset(&mut held, &view);
        let changed = held.write(doc).map_err(|e| failed(ID, e.words()))?;
        Ok((changed_group(&view, &held, changed), changed))
    })
}

/// A master's icon → `{format, bytes, data}`: `format` is `ico`, `png`, `bmp`, `gif`, `jpeg`, `emf`, `wmf` or `unknown`, `bytes` the size of the picture
/// and `data` its base64 text. A master with no icon, one whose icon is not base64 or is larger than a quarter of a megabyte, and one that cannot be read from the
/// stencil's file are refused in words (`stencil.list` says which masters have one). A window in this process reads the bytes with `OpenedStencil::icon_bytes`.
pub(super) fn icon(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "stencil.icon";
    let sid = required_text(p, "stencil", ID)?;
    let key = master_key(p, ID)?;
    let stencil = if sid == stencil::document_stencil::ID {
        // The drawing's own masters, read now.
        Arc::new(stencil::document_stencil::opened(s.document_or(ID)?))
    } else {
        stencil_for_use(s, sid, ID)?.ok_or_else(|| bad(ID, format!("no stencil `{}` is open (see stencil.list)", shown(sid))))?
    };
    let entry = stencil.find(&key).ok_or_else(|| bad(ID, format!("no master `{}` in stencil `{}` (see stencil.list)", shown(&key), stencil.id())))?;
    let named = shown(&entry.name);
    match stencil.icon_bytes(entry) {
        Ok((format, bytes)) => {
            let data = stencil.icon_text(entry).unwrap_or_default();
            Ok(json!({ "format": format.word(), "bytes": bytes.len(), "data": data }))
        }
        Err(IconError::None) => Err(failed(ID, format!("master `{named}` has no icon"))),
        Err(IconError::Problem(problem)) => Err(failed(ID, format!("the icon of master `{named}` is {}", problem.words()))),
    }
}
