//! The formulas of Color by Value: an IF for each assignment that can be met, in table order, cut into `User` rows where one formula would nest too deep.

use diacraft_formula::MAX_SOURCE_BYTES;

use super::{MORE_ROW, open_range_formula, shown, theme_of_rgb};
use crate::draw::data_graphic::definition::{Assignment, ColoringMethod, Item, ItemType, Matches};
use crate::draw::data_graphic::icon_rule::{self, Side};
use crate::draw::data_graphic::{host, icon_set, value_row};
use crate::draw::shapedata::Field;
use crate::formatting::{Paint, parse_paint};

/// The most IFs one formula holds. The parser takes a nesting of [`diacraft_formula::MAX_NESTING`] brackets and argument lists, and what stands inside the innermost IF nests a few
/// of its own.
const MAX_TESTS: usize = 64;

/// The formula of a cell, and the `User` rows it goes on in, each with its name and its formula.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct Chain {
    pub formula: String,
    pub more: Vec<(String, String)>,
}

/// The formula of `visDGCBVFill`: the fill of the assignment the value meets, and `old` where none is.
pub(super) fn fill_chain(items: &[Item], fields: &[Field], old: &str) -> Option<Chain> {
    chain(items, fields, old, &format!("{MORE_ROW}Fill"), fill_formula)
}

/// The formula of the text colour of the `Character` row `ix`: the text colour of the assignment the value meets among those that set one, and `old` where none is.
/// `None` where no assignment sets a text colour.
pub(super) fn text_chain(items: &[Item], fields: &[Field], old: &str, ix: u32) -> Option<Chain> {
    chain(items, fields, old, &format!("{MORE_ROW}Text{ix}Part"), |assignment, _| text_formula(assignment))
}

/// An IF for each assignment of each Color by Value item in table order, the first that is met giving `colour_of`'s colour, and `old` where none is. `None` where no assignment can be met on
/// the shape. The rows it goes on in are named `row` and their number, from 2.
fn chain(items: &[Item], fields: &[Field], old: &str, row: &str, colour_of: impl Fn(&Assignment, usize) -> Option<String>) -> Option<Chain> {
    let mut parts: Vec<(String, String)> = Vec::new();
    for (n, item) in items.iter().enumerate().filter(|(_, item)| item.kind == ItemType::ColorByValue) {
        let Some((f, basis)) = item_source(item, n + 1, fields) else { continue };
        for (place, assignment) in item.assignments.iter().enumerate() {
            let method_fits = matches!(
                (&assignment.matches, item.coloring),
                (Matches::Value(_), ColoringMethod::Unique) | (Matches::Range { .. }, ColoringMethod::Range)
            );
            let test = if method_fits { assignment_test(&f, &basis, &assignment.matches) } else { None };
            if let (Some(test), Some(colour)) = (test, colour_of(assignment, place)) {
                parts.push((test, colour));
            }
        }
    }
    (!parts.is_empty()).then(|| join(&parts, old, row))
}

/// The tests and colours of `parts` as IFs, [`MAX_TESTS`] to a formula: each formula goes on in the row after it, and the last ends in `old`. An `old` that would take the last one
/// past the longest a cell holds has a row of its own.
fn join(parts: &[(String, String)], old: &str, row: &str) -> Chain {
    let mut more = Vec::new();
    let mut otherwise = old.to_owned();
    if old.len() > MAX_SOURCE_BYTES / 2 {
        let name = format!("{row}{}", parts.len().div_ceil(MAX_TESTS) + 1);
        more.push((name.clone(), otherwise));
        otherwise = format!("User.{name}");
    }
    for (n, group) in parts.chunks(MAX_TESTS).enumerate().skip(1).rev() {
        let name = format!("{row}{}", n + 1);
        more.push((name.clone(), ifs(group, &otherwise)));
        otherwise = format!("User.{name}");
    }
    Chain { formula: ifs(parts.chunks(MAX_TESTS).next().unwrap_or_default(), &otherwise), more }
}

/// One IF inside another for each of `group`, and `otherwise` in the innermost.
fn ifs(group: &[(String, String)], otherwise: &str) -> String {
    let mut text = String::new();
    for (test, colour) in group {
        for piece in ["IF(", test, ",", colour, ","] {
            text.push_str(piece);
        }
    }
    text.push_str(otherwise);
    text.extend(std::iter::repeat_n(')', group.len()));
    text
}

/// What the value of item `n` (counted from 1) is read by on the shape: the formula that gives it, and what it is.
fn item_source(item: &Item, n: usize, fields: &[Field]) -> Option<(String, icon_set::Basis)> {
    match host::braced(&item.field) {
        Some(label) => {
            let field = host::field_named(fields, label)?;
            Some((format!("Prop.{}", field.row), icon_set::basis(Some(field))))
        }
        None => Some((format!("User.{}", value_row(n)), icon_set::basis(None))),
    }
}

/// The test that the value `f` meets an assignment (as a formula); `None` for one that can meet nothing.
fn assignment_test(f: &str, basis: &icon_set::Basis, matches: &Matches) -> Option<String> {
    let value = if basis.percent { format!("{f}*100") } else { f.to_owned() };
    match matches {
        Matches::Value(wanted) => {
            let text = format!("STRSAME({f},{})", icon_rule::words(wanted));
            let number = wanted.trim();
            Some(match (icon_rule::literal(number), basis.side) {
                (Some(_), Side::Number | Side::Date) => format!("{value}={number}"),
                (Some(_), Side::Dynamic) => format!("IF({},{value}={number},{text})", icon_rule::is_number(f)),
                _ => text,
            })
        }
        Matches::Range { from, to } => {
            let (from, to) = (from.trim(), to.trim());
            icon_rule::literal(from)?;
            icon_rule::literal(to)?;
            let ends = format!("AND({value}>={from},{value}<={to})");
            match basis.side {
                Side::Text => None,
                Side::Dynamic => Some(format!("AND({},{ends})", icon_rule::is_number(f))),
                Side::Number | Side::Date => Some(ends),
            }
        }
    }
}

/// The colour formula of an assignment's fill: its own colour, or for a range row with no fill the theme's fill mixed with white by its place; `None` for a unique-value row
/// with no fill and for a text that is no colour, which colour nothing.
pub(super) fn fill_formula(assignment: &Assignment, place: usize) -> Option<String> {
    if assignment.fill.is_empty() {
        return matches!(assignment.matches, Matches::Range { .. }).then(|| open_range_formula(place));
    }
    fill_colour(&assignment.fill)
}

/// The colour formula of an assignment's text colour; `None` for Use Default and for a text that is no colour.
pub(super) fn text_formula(assignment: &Assignment) -> Option<String> {
    fill_colour(assignment.text_color.as_deref()?)
}

/// The formula that gives the colour of an assignment's fill; `None` for a text that is no colour, which is passed over.
fn fill_colour(text: &str) -> Option<String> {
    match paint_of(text)? {
        Paint::Colour(rgb) => Some(rgb.formula()),
        Paint::Theme(pick) => Some(pick.formula()),
        Paint::Default | Paint::None => None,
    }
}

/// The paint the colour text of an assignment's fill names: a colour of the reference's form shows as [`shown`] says, any other is a command's colour.
fn paint_of(text: &str) -> Option<Paint> {
    match theme_of_rgb(text) {
        Some((r, g, b)) => Some(Paint::Colour(shown(r, g, b))),
        None => parse_paint(text, "fill", true).ok(),
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/draw/data_graphic/colour/chain/tests.rs"]
mod tests;
