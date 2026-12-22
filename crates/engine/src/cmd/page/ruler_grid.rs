//! Ruler & Grid: `page.ruler_grid_settings` and `page.ruler_grid`, the commands behind the dialog that View, Show's launcher opens.
//! The rules are in `draw/page/ruler_grid.rs` and `docs/commands/page.md`,
//! "Ruler & Grid".
//!
//! Every length is in **paper inches**, as in the other editing commands; the page's cells hold drawing inches and the commands turn them at their edge
//! (`draw::units_per_inch`). A page is named by `page`; left out, it is the first page that is not a background. The window's dialog sends `page.ruler_grid`
//! on OK; a program sends it with the values and no dialog opens.

use serde_json::{Value, json};

use crate::Session;
use crate::cmd::params::{optional_number, page_or_first};
use crate::cmd::{CommandSpec, has_document, optional_text};
use crate::draw::ruler_grid::{AxisChange, AxisSettings, GridKind, LengthField, RulerGrid, Subdivisions, ruler_grid, set_ruler_grid};
use crate::draw::units_per_inch;
use crate::error::{Result, bad};

pub(in crate::cmd) fn specs() -> Vec<CommandSpec> {
    vec![
        cmd!(
            query "page.ruler_grid_settings",
            "Ruler & Grid Settings",
            ["View", "Show"],
            None,
            "page: whole number, optional, the id of the page (default: the first page that is not a background)",
            has_document,
            settings
        ),
        cmd!(
            "page.ruler_grid",
            "Ruler & Grid",
            ["View", "Show"],
            None,
            "grid_x: text, optional, fine, normal, coarse or fixed, the horizontal Grid spacing (XGridDensity 8, 4, 2 or 0). With fine, \
             normal and coarse the lines change with the zoom, and fixed keeps them the Minimum spacing apart at every zoom; grid_y: \
             text, optional, the vertical Grid spacing (YGridDensity); min_spacing_x: number, optional, paper inches, 0 or more. It is \
             the horizontal Minimum spacing (XGridSpacing), the least gap between the lines along x, and for a fixed grid the gap, \
             which must then be more than 0; min_spacing_y: number, optional. The vertical Minimum spacing (YGridSpacing); \
             grid_origin_x: number, optional, paper inches from the page's left edge. It is the horizontal Grid origin (XGridOrigin), \
             where the grid starts along x; grid_origin_y: number, optional, paper inches up from the page's bottom edge, the vertical \
             Grid origin (YGridOrigin); subdivisions_x: text, optional, fine, normal or coarse. It sets the ticks of the top ruler \
             (XRulerDensity 32, 16 or 8); subdivisions_y: text, optional, the ticks of the left ruler (YRulerDensity); ruler_zero_x: \
             number, optional, paper inches from the page's left edge. It is where the top ruler reads 0 (XRulerOrigin); ruler_zero_y: \
             number, optional, paper inches up from the page's bottom edge, where the left ruler reads 0 (YRulerOrigin); page: whole \
             number, optional. The id of the page (default: the first page that is not a background). Give at least one value. A cell \
             that holds the value given already is left as it is, and the others are written as one undo step",
            has_document,
            set
        ),
    ]
}

/// The key of a length field on an axis, as a call names it.
fn length_key(vertical: bool, field: LengthField) -> String {
    let name = match field {
        LengthField::MinSpacing => "min_spacing",
        LengthField::GridOrigin => "grid_origin",
        LengthField::RulerZero => "ruler_zero",
    };
    format!("`{name}_{}`", if vertical { "y" } else { "x" })
}

/// One axis of the answer: the words and the cells' values, lengths in paper inches (`k` drawing inches to a paper inch).
fn axis_json(a: &AxisSettings, k: f64) -> Value {
    json!({
        "grid": a.grid.word(),
        "grid_density": a.grid_density,
        "min_spacing": a.min_spacing / k,
        "grid_origin": a.grid_origin / k,
        "subdivisions": a.subdivisions.word(),
        "ruler_density": a.ruler_density,
        "ruler_zero": a.ruler_zero / k,
    })
}

fn settings_json(page: u32, now: &RulerGrid, k: f64) -> Value {
    json!({
        "page": page,
        "unit": now.unit.code(),
        "units_per_inch": k,
        "x": axis_json(&now.x, k),
        "y": axis_json(&now.y, k),
    })
}

/// → `{page, unit, units_per_inch, x: {grid, grid_density, min_spacing, grid_origin, subdivisions, ruler_density, ruler_zero}, y: {...}}`: the dialog's fields as the
/// page reads its cells, lengths in paper inches; `unit` is the `U` code of the page's drawing unit, the unit the dialog shows lengths in.
fn settings(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "page.ruler_grid_settings";
    let page = page_or_first(s, p, ID)?;
    let doc = s.document_or(ID)?;
    let now = ruler_grid(doc, page).map_err(|e| e.into_engine(ID))?;
    Ok(settings_json(page, &now, units_per_inch(doc, page)))
}

/// A length `key` names, in paper inches, as drawing inches (`k` to a paper inch). Its range is checked with the rest of the call.
fn length(p: &Value, key: &str, k: f64) -> Result<Option<f64>> {
    Ok(optional_number(p, key, "page.ruler_grid")?.map(|v| v * k))
}

/// The change a call makes on one axis (`x` or `y`).
fn axis_change(p: &Value, axis: &str, k: f64) -> Result<AxisChange> {
    const ID: &str = "page.ruler_grid";
    let grid_key = format!("grid_{axis}");
    let grid = match optional_text(p, &grid_key, ID)? {
        None => None,
        Some(word) => Some(
            GridKind::from_word(word)
                .ok_or_else(|| bad(ID, format!("`{grid_key}` must be fine, normal, coarse or fixed, not `{}`", crate::shown(word, 32))))?,
        ),
    };
    let subdivisions_key = format!("subdivisions_{axis}");
    let subdivisions = match optional_text(p, &subdivisions_key, ID)? {
        None => None,
        Some(word) => Some(
            Subdivisions::from_word(word)
                .ok_or_else(|| bad(ID, format!("`{subdivisions_key}` must be fine, normal or coarse, not `{}`", crate::shown(word, 32))))?,
        ),
    };
    Ok(AxisChange {
        grid,
        min_spacing: length(p, &format!("min_spacing_{axis}"), k)?,
        grid_origin: length(p, &format!("grid_origin_{axis}"), k)?,
        subdivisions,
        ruler_zero: length(p, &format!("ruler_zero_{axis}"), k)?,
    })
}

/// Sets the fields given → the settings after, as `page.ruler_grid_settings`, and `written`: how many cells were written. A call that changes nothing is no undo step.
fn set(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "page.ruler_grid";
    let page = page_or_first(s, p, ID)?;
    let k = units_per_inch(s.document_or(ID)?, page);
    let (x, y) = (axis_change(p, "x", k)?, axis_change(p, "y", k)?);
    if x.is_empty() && y.is_empty() {
        return Err(bad(
            ID,
            "give at least one of grid_x, grid_y, min_spacing_x, min_spacing_y, grid_origin_x, grid_origin_y, subdivisions_x, subdivisions_y, ruler_zero_x and ruler_zero_y",
        ));
    }
    s.edit_if("Ruler & Grid", |doc| {
        let written = set_ruler_grid(doc, page, &x, &y, length_key).map_err(|e| e.into_engine(ID))?;
        let now = ruler_grid(doc, page).map_err(|e| e.into_engine(ID))?;
        let mut answer = settings_json(page, &now, k);
        if let Some(map) = answer.as_object_mut() {
            map.insert("written".to_owned(), json!(written));
        }
        Ok((answer, written > 0))
    })
}
