//! What a gallery tile gives a field: an item of one type and style ([`Look`]), and the colour rows a Color by Value item starts with.
//! [`data_fields::give`](super::data_fields::give) puts it on shapes; `data_graphic.field` with
//! `type` or `style` is its command.
//!
//! The rules are in `docs/commands/data.md`, "Data Graphic Fields and the gallery" (the starting rows are Edit Item's).
//! A shape whose item of the field has the tile's style already, and for Color by Value the tile's method, is left as it is, so
//! the same tile does not reset an item the person changed.

use super::colour::offered_fill;
use super::definition::{Assignment, ColoringMethod, Item, ItemType, Matches, default_details};
use crate::draw::Problem;
use crate::error::shown;

/// The four ranges a Color by Value item of numbers starts with: bottom and top.
const NEW_RANGES: [(&str, &str); 4] = [("75", "100"), ("50", "75"), ("25", "50"), ("0", "25")];
/// The most rows of values a new Color by Value item of a text field has.
pub const MAX_VALUE_ROWS: usize = 12;

/// The type and style of the item a tile gives.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Look {
    pub kind: ItemType,
    /// The style, as the style table names it; empty for Color by Value.
    pub style: String,
    /// The method of a Color by Value item; `None` lets the field say (numbers have ranges).
    pub coloring: Option<ColoringMethod>,
}

impl Look {
    /// The look the words of a call name: a `style` alone names its type, a `kind` alone takes the type's default style, and both must agree. `coloring` goes with Color by Value alone.
    pub fn parse(kind: Option<ItemType>, style: Option<&str>, coloring: Option<ColoringMethod>) -> Result<Look, Problem> {
        let look = Look::named(kind, style)?;
        if coloring.is_some() && look.kind != ItemType::ColorByValue {
            return Err(Problem::bad("`coloring_method` goes with the type color_by_value"));
        }
        Ok(Look { coloring, ..look })
    }

    fn named(kind: Option<ItemType>, style: Option<&str>) -> Result<Look, Problem> {
        let style = style.map(str::trim).filter(|s| !s.is_empty());
        let Some(style) = style else {
            let kind = kind.ok_or_else(|| Problem::bad("give `type`, `style` or both"))?;
            return Ok(Look { kind, style: kind.default_style().to_owned(), coloring: None });
        };
        let found = ItemType::ALL
            .into_iter()
            .find_map(|k| k.styles().iter().find(|s| s.eq_ignore_ascii_case(style)).map(|s| (k, (*s).to_owned())))
            .ok_or_else(|| Problem::bad(format!("there is no data graphic style `{}`", shown(style))))?;
        match kind {
            Some(kind) if kind != found.0 => Err(Problem::bad(format!("`{}` is not a style of the type {}", found.1, kind.word()))),
            _ => Ok(Look { kind: found.0, style: found.1, coloring: None }),
        }
    }

    /// The item the look gives the field labelled `label`: the style's details, and for Color by Value its starting colours (`number`: the shapes hold the field as numbers; `values`: the
    /// values they hold in it).
    pub fn item(&self, label: &str, number: bool, values: &[String]) -> Item {
        let mut item = Item::new(self.kind, &format!("{{{label}}}"));
        if self.kind == ItemType::ColorByValue {
            (item.coloring, item.assignments) =
                colours(self.coloring.unwrap_or(if number { ColoringMethod::Range } else { ColoringMethod::Unique }), values);
            return item;
        }
        if item.style != self.style {
            item.details = default_details(self.kind, &self.style).iter().map(|&(name, value)| (name.to_owned(), value.to_owned())).collect();
            item.style.clone_from(&self.style);
        }
        item
    }
}

/// The values of a field in the order a new Color by Value item lists its rows: ascending, the letter case not told apart.
fn ascending(values: &[String]) -> Vec<String> {
    let mut out = values.to_vec();
    out.sort_by(|a, b| a.to_lowercase().cmp(&b.to_lowercase()).then_with(|| a.cmp(b)));
    out
}

/// The method and rows a new Color by Value item starts with: four ranges with no fill, or a row for each value in ascending order with the generator's next colour
/// ([`offered_fill`]).
fn colours(method: ColoringMethod, values: &[String]) -> (ColoringMethod, Vec<Assignment>) {
    if method == ColoringMethod::Range {
        let rows = NEW_RANGES
            .iter()
            .map(|(from, to)| Assignment {
                matches: Matches::Range { from: (*from).to_owned(), to: (*to).to_owned() },
                fill: String::new(),
                text_color: None,
            })
            .collect();
        return (ColoringMethod::Range, rows);
    }
    let rows = ascending(values)
        .into_iter()
        .take(MAX_VALUE_ROWS)
        .enumerate()
        .map(|(n, value)| Assignment { matches: Matches::Value(value), fill: offered_fill(n.saturating_add(1)), text_color: None })
        .collect();
    (ColoringMethod::Unique, rows)
}

/// The distinct values of `values` that are not blank, in the order they come.
pub fn distinct(values: impl Iterator<Item = String>) -> Vec<String> {
    let mut seen = std::collections::HashSet::new();
    values.filter(|v| !v.trim().is_empty() && seen.insert(v.clone())).collect()
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/data_graphic/look/tests.rs"]
mod tests;
