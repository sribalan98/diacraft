//! The custom theme colour commands: making, editing, copying and deleting a drawing's own sets of theme colours.

use diacraft_color::Rgba;
use serde_json::{Value, json};

use super::{COLOUR_KEYS, outcome_json, themed_pages};
use crate::Session;
use crate::cmd::{optional_text, required_text};
use crate::error::{Result, bad, shown};
use crate::theme::{self, CUSTOM_PREFIX, Choice, CustomSet, SetEdit, parsed};

/// The `colors` object of a command: each key one of [`COLOUR_KEYS`] and each value `#RRGGBB`. `None` where it is left out.
fn colours_given(p: &Value, cmd: &str) -> Result<Option<[Option<Rgba>; 9]>> {
    let object = match p.get("colors") {
        None | Some(Value::Null) => return Ok(None),
        Some(Value::Object(object)) => object,
        Some(_) => return Err(bad(cmd, "`colors` must be an object of colours")),
    };
    let mut out = [None; 9];
    for (key, value) in object {
        let slot = COLOUR_KEYS.iter().position(|k| k == key).and_then(|at| out.get_mut(at));
        let Some(slot) = slot else {
            return Err(bad(cmd, format!("`colors` has no colour `{}`: it has accent1 to accent6, dark, light and background", shown(key))));
        };
        *slot = Some(value.as_str().and_then(parsed).ok_or_else(|| bad(cmd, format!("the colour `{}` must be text as #RRGGBB", shown(key))))?);
    }
    Ok(Some(out))
}

/// The custom set a command's `name` names.
fn custom_named(s: &Session, p: &Value, cmd: &str) -> Result<CustomSet> {
    let name = required_text(p, "name", cmd)?;
    s.document()
        .and_then(|d| theme::find_custom_set(d, name))
        .ok_or_else(|| bad(cmd, format!("the drawing has no theme colors called `{}` (see theme.list)", shown(name))))
}

/// Makes a set of theme colours of the drawing's own and gives it to pages → `{name, id, scope, pages, changed_pages, shapes_linked, cells_rewritten, theme_added, style_added,
/// locked}`, as `theme.color_set` answers. A page with no theme is refused, and with scope `all` the pages that have none are left out.
pub(super) fn colors_new(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "theme.colors_new";
    let name = required_text(p, "name", ID)?.to_owned();
    theme::check_set_name(&name).map_err(|why| bad(ID, why))?;
    let given = colours_given(p, ID)?.ok_or_else(|| bad(ID, "give `colors`"))?;
    let missing = || bad(ID, "`colors` takes all nine: accent1 to accent6, dark, light and background");
    let [dark, light, a1, a2, a3, a4, a5, a6, background] = given;
    let colours = diacraft_vsdx::CustomColours {
        dark: dark.ok_or_else(missing)?,
        light: light.ok_or_else(missing)?,
        accents: [
            a1.ok_or_else(missing)?,
            a2.ok_or_else(missing)?,
            a3.ok_or_else(missing)?,
            a4.ok_or_else(missing)?,
            a5.ok_or_else(missing)?,
            a6.ok_or_else(missing)?,
        ],
        background: background.ok_or_else(missing)?,
    };
    let (pages, scope) = themed_pages(s, p, ID, "no page has a theme: apply one first")?;
    let base = if crate::odgfile::is_odg(s.source()) { theme::Base::FilesDefault } else { theme::Base::Root };
    s.edit_if("New Theme Colors", |doc| {
        let master = theme::add_set(doc, &name, &colours).map_err(|e| e.into_engine(ID))?;
        let applied = theme::apply(doc, &pages, Choice::Custom(master), base).map_err(|e| e.into_engine(ID))?;
        let mut out = outcome_json(scope, &applied);
        out.insert("name".to_owned(), json!(name));
        out.insert("id".to_owned(), json!(format!("{CUSTOM_PREFIX}{name}")));
        Ok((Value::Object(out), true))
    })
}

/// Changes a custom set's colours or name, and the pages that use it follow → `{name, id, changed_pages}`. An edit that says what the set holds is no undo step.
pub(super) fn colors_edit(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "theme.colors_edit";
    let set = custom_named(s, p, ID)?;
    let colours = colours_given(p, ID)?;
    let name = optional_text(p, "new_name", ID)?.map(str::to_owned);
    if let Some(name) = &name {
        theme::check_set_name(name).map_err(|why| bad(ID, why))?;
    }
    if colours.is_none() && name.is_none() {
        return Err(bad(ID, "give `colors`, `new_name` or both"));
    }
    let edit = SetEdit { colours: colours.unwrap_or_default(), name };
    s.edit_if("Edit Theme Colors", |doc| {
        let done = theme::edit_set(doc, &set, &edit).map_err(|e| e.into_engine(ID))?;
        let out = json!({ "name": done.name, "id": format!("{CUSTOM_PREFIX}{}", done.name), "changed_pages": done.pages });
        Ok((out, done.changed))
    })
}

/// Copies a custom set → `{name, id}` of the copy. No page changes.
pub(super) fn colors_duplicate(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "theme.colors_duplicate";
    let set = custom_named(s, p, ID)?;
    s.edit_if("Duplicate Theme Colors", |doc| {
        let name = theme::duplicate_set(doc, &set).map_err(|e| e.into_engine(ID))?;
        Ok((json!({ "name": name, "id": format!("{CUSTOM_PREFIX}{name}") }), true))
    })
}

/// Takes a custom set out of the drawing → `{name}`. Refused while anything uses it.
pub(super) fn colors_delete(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "theme.colors_delete";
    let set = custom_named(s, p, ID)?;
    s.edit_if("Delete Theme Colors", |doc| {
        theme::delete_set(doc, &set).map_err(|e| e.into_engine(ID))?;
        Ok((json!({ "name": set.name }), true))
    })
}
