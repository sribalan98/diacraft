//! The data graphic of the shapes made from rows dropped on the page, and of the shapes rows are linked to when no shape of the row shows one and no
//! design was applied on the page ( `docs/commands/data.md` "Linking rows to shapes").
//!
//! The shapes of a data set share one data graphic of the drawing, called after it (`Data - <data set>`), of two items: the icon set Flags on the
//! last shown column of text, at Right and Top, a flag for each of the column's first five values in the order of the rows (red, orange, yellow,
//! green, blue), and a Progress bar of the last shown column of numbers or money at the default position, from 0 to the column's greatest value
//! rounded up to a whole number (to 100 when no value is above 0). A data set with neither column gives its shapes no data graphic.

use diacraft_doc::MAX_NAME_CHARS;
use diacraft_doc::data_sets::{Column, ColumnType, DataSet};

use crate::draw::data_graphic::data_fields::usable;
use crate::draw::data_graphic::definition::{
    self, Definition, Horizontal, Item, ItemType, MAX_VALUE_CHARS, Operand, OperandKind, Operator, Position, RULES, Rule, Vertical,
};
use crate::draw::data_graphic::look::distinct;

/// The icon set of the first column of text.
const FLAGS: &str = "Flags";
/// The detail of a Progress bar that says where it ends.
const BAR_END: &str = "Maximum Value";
/// What the name of the data graphic puts before the data set's.
const NAME_START: &str = "Data - ";
/// The room the name leaves for a number after it (" 2").
const NUMBER_CHARS: usize = 12;

/// The data graphic of the shapes made from rows of `set`; `None` when no column of it has an item. The drawing may hold it already (`definition::find_or_put`).
pub(super) fn graphic_of(set: &DataSet) -> Option<Definition> {
    let shown: Vec<&Column> = set.columns_in_window().into_iter().filter(|c| c.visible && usable(&c.display_name)).collect();
    let number = shown.iter().rev().find(|c| matches!(c.kind, ColumnType::Number | ColumnType::Currency));
    let text = shown.iter().rev().find(|c| c.kind == ColumnType::String);
    let mut made = Definition::new(&name_of(set.name()));
    made.items.extend(text.map(|column| flags(set, column)));
    made.items.extend(number.map(|column| bar(set, column)));
    (!made.items.is_empty()).then_some(made)
}

/// The field of `column` on a shape linked to a row, as an item names it: by its label, the column's name.
fn field(column: &Column) -> String {
    format!("{{{}}}", column.display_name)
}

fn name_of(set: &str) -> String {
    let set: String = set.chars().map(|c| if definition::is_unwritable(c) { ' ' } else { c }).collect();
    let name: String = format!("{NAME_START}{}", set.trim()).chars().take(MAX_NAME_CHARS.saturating_sub(NUMBER_CHARS)).collect();
    name.trim_end().to_owned()
}

/// The values of `column`, in the order of the rows, without the blank ones.
fn values<'a>(set: &'a DataSet, column: &Column) -> impl Iterator<Item = &'a str> + use<'a> {
    let at = set.columns().iter().position(|c| c.identity == column.identity);
    set.rows().iter().filter_map(move |row| at.and_then(|at| row.values.get(at)).and_then(|v| v.as_deref()))
}

/// A Progress bar of `column`, from 0 to its greatest value rounded up to a whole number.
fn bar(set: &DataSet, column: &Column) -> Item {
    let mut item = Item::new(ItemType::DataBar, &field(column));
    let numbers = values(set, column).filter_map(|value| diacraft_calc::parse_decimal(value.trim())).filter(|n| n.is_finite());
    let end = numbers.fold(0.0_f64, f64::max).ceil();
    if end > 0.0
        && let Some((_, held)) = item.details.iter_mut().find(|(name, _)| name == BAR_END)
    {
        *held = end.to_string();
    }
    item
}

/// Flags on `column`, at Right and Top: a rule for each of the first values it has, the others not used.
fn flags(set: &DataSet, column: &Column) -> Item {
    let mut item = Item::new(ItemType::IconSet, &field(column));
    FLAGS.clone_into(&mut item.style);
    item.use_default_position = false;
    item.position = Position { horizontal: Horizontal::Right, vertical: Vertical::Top };
    item.details = definition::default_details(ItemType::IconSet, FLAGS).into_iter().map(|(n, v)| (n.to_owned(), v.to_owned())).collect();
    let compared = |value: &&str| value.chars().count() <= MAX_VALUE_CHARS && !value.chars().any(definition::is_unwritable);
    item.rules = distinct(values(set, column).filter(compared).map(str::to_owned))
        .into_iter()
        .map(|text| Rule { operator: Operator::Equals, first: Some(Operand { kind: OperandKind::Value, text }), second: None })
        .chain(std::iter::repeat_with(|| Rule { operator: Operator::NotUsed, first: None, second: None }))
        .take(RULES)
        .collect();
    item
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/draw/data/data_linking/dropped/tests.rs"]
mod tests;
