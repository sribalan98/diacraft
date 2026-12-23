//! The parameters and changes of `data.columns`, the Column Settings of a data set.

use std::sync::Arc;

use diacraft_doc::data_sets::ColumnType;
use diacraft_formula::currency_by_code;
use serde_json::{Value, json};

use super::{COLUMN_STEP, ColumnChange, changed_answer, data_set, no_set, refused};
use crate::Session;
use crate::cmd::params::{optional_bool, optional_whole};
use crate::cmd::{optional_text, required_text, required_u32};
use crate::data_units::{DURATION_UNITS, DataUnit, NUMBER_UNITS, unit_code, unit_codes};
use crate::draw::data_linking::guarded_note;
use crate::draw::shapedata;
use crate::error::{Result, bad};

/// The text of `key`, or the null that says there is none (a plain number, no language). `None` when the call does not give it.
fn nullable_text<'a>(p: &'a Value, key: &str, cmd: &str) -> Result<Option<Option<&'a str>>> {
    match p.get(key) {
        None => Ok(None),
        Some(Value::Null) => Ok(Some(None)),
        Some(Value::String(text)) => Ok(Some(Some(text))),
        Some(_) => Err(bad(cmd, format!("`{key}` must be text or null"))),
    }
}

/// The keys of the Types and Units dialog that the call gives. Whether the column's type reads them is [`check_for_type`]'s question.
fn type_unit_changes<'a>(p: &'a Value, changes: &mut Vec<ColumnChange<'a>>, cmd: &str) -> Result<()> {
    if let Some(unit) = nullable_text(p, "unit", cmd)? {
        changes.push(ColumnChange::Unit(unit));
    }
    if let Some(code) = optional_text(p, "currency", cmd)? {
        changes.push(ColumnChange::Currency(code));
    }
    if let Some(value) = p.get("calendar").filter(|v| !v.is_null()) {
        let calendar = value.as_u64().and_then(|n| u32::try_from(n).ok()).filter(|n| shapedata::calendar_name(*n).is_some());
        changes.push(ColumnChange::Calendar(calendar.ok_or_else(|| bad(cmd, format!("`calendar` must be {}", shapedata::CALENDAR_WORDS)))?));
    }
    if let Some(tag) = nullable_text(p, "lang_id", cmd)? {
        if tag.is_some_and(|t| !shapedata::is_language_tag(t)) {
            return Err(bad(cmd, "`lang_id` must be a language tag such as en-US, or null"));
        }
        changes.push(ColumnChange::Language(tag));
    }
    if let Some(on) = optional_bool(p, "hyperlink", cmd)? {
        changes.push(ColumnChange::Hyperlink(on));
    }
    Ok(())
}

/// Refuses a key of Types and Units that a column of type `kind` does not read, in words that name the types that do, and gives a unit and a currency code as the lists spell them.
fn check_for_type(changes: &mut [ColumnChange<'_>], kind: ColumnType, cmd: &str) -> Result<()> {
    use ColumnType as Type;
    for change in changes {
        let (key, read_by, words): (&str, &[Type], &str) = match change {
            ColumnChange::Unit(_) => ("unit", &[Type::Number, Type::Duration], "a number or a duration column"),
            ColumnChange::Currency(_) => ("currency", &[Type::Currency], "a currency column"),
            ColumnChange::Calendar(_) => ("calendar", &[Type::Date], "a date column"),
            ColumnChange::Language(_) => {
                ("lang_id", &[Type::String, Type::FixedList, Type::VariableList, Type::Date], "a string, fixed_list, variable_list or date column")
            }
            ColumnChange::Hyperlink(_) => ("hyperlink", &[Type::String], "a string column"),
            _ => continue,
        };
        if !read_by.contains(&kind) {
            return Err(bad(cmd, format!("`{key}` is read by {words}, and this column's type is {}", kind.word())));
        }
        match change {
            ColumnChange::Unit(unit @ Some(_)) => {
                let list: &[DataUnit] = if kind == Type::Duration { &DURATION_UNITS } else { &NUMBER_UNITS };
                let code = unit.and_then(|text| unit_code(list, text));
                let code = code.ok_or_else(|| bad(cmd, format!("`unit` of a {} column is one of {}, or null", kind.word(), unit_codes(list))))?;
                *unit = Some(code);
            }
            ColumnChange::Currency(code) => {
                let found = currency_by_code(&code.trim().to_ascii_uppercase());
                *code = found.ok_or_else(|| bad(cmd, "`currency` must be a currency code such as EUR"))?.code;
            }
            _ => {}
        }
    }
    Ok(())
}

fn column_changes<'a>(p: &'a Value, cmd: &str) -> Result<Vec<ColumnChange<'a>>> {
    let mut changes = Vec::new();
    if let Some(name) = optional_text(p, "display_name", cmd)? {
        changes.push(ColumnChange::DisplayName(name));
    }
    match optional_bool(p, "reset_name", cmd)? {
        Some(true) => changes.push(ColumnChange::ResetName),
        Some(false) => return Err(bad(cmd, "`reset_name` is true or left out")),
        None => {}
    }
    if let Some(visible) = optional_bool(p, "visible", cmd)? {
        changes.push(ColumnChange::Visible(visible));
    }
    if let Some(order) = optional_whole(p, "order", cmd)? {
        changes.push(ColumnChange::Order(usize::try_from(order).unwrap_or(usize::MAX)));
    }
    if let Some(width) = optional_whole(p, "width", cmd)? {
        changes.push(ColumnChange::Width(width));
    }
    if let Some(word) = optional_text(p, "type", cmd)? {
        let kind = ColumnType::from_word(word)
            .ok_or_else(|| bad(cmd, "`type` must be string, fixed_list, number, boolean, variable_list, date, duration or currency"))?;
        changes.push(ColumnChange::Type(kind));
    }
    type_unit_changes(p, &mut changes, cmd)?;
    if changes.is_empty() {
        return Err(bad(
            cmd,
            "give at least one of `display_name`, `reset_name`, `visible`, `order`, `width`, `type`, `unit`, `currency`, `calendar`, `lang_id` and `hyperlink`",
        ));
    }
    if changes.iter().any(|c| matches!(c, ColumnChange::DisplayName(_))) && changes.iter().any(|c| matches!(c, ColumnChange::ResetName)) {
        return Err(bad(cmd, "give `display_name` or `reset_name`, not both"));
    }
    Ok(changes)
}

pub(super) fn columns(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "data.columns";
    let id = required_u32(p, "set", ID)?;
    let column = required_text(p, "column", ID)?;
    // The window's Column Settings changes several things of a column in one call.
    let mut changes = column_changes(p, ID)?;
    // The fields of the linked shapes follow a column's change, in the same step.
    let (changed, left) = s.edit_if(COLUMN_STEP, |doc| {
        let before = data_set(&doc.data_sets, id, ID)?.column(column).cloned();
        // The keys of Types and Units are checked against the type the column will have, before anything changes.
        let asked = changes.iter().find_map(|c| match c {
            ColumnChange::Type(kind) => Some(*kind),
            _ => None,
        });
        if let Some(column) = &before {
            check_for_type(&mut changes, asked.unwrap_or(column.kind), ID)?;
        }
        let set = Arc::make_mut(&mut doc.data_sets).get_mut(id).ok_or_else(|| no_set(ID, id))?;
        let mut changed = false;
        for change in changes {
            let done = match change {
                ColumnChange::DisplayName(name) => set.rename_column(column, name),
                ColumnChange::ResetName => set.reset_column_name(column),
                ColumnChange::Visible(visible) => set.set_column_visible(column, visible),
                ColumnChange::Order(to) => set.move_column(column, to),
                ColumnChange::Width(width) => set.set_column_width(column, width),
                ColumnChange::Type(kind) => set.set_column_type(column, kind),
                ColumnChange::Unit(unit) => set.set_column_unit(column, unit),
                ColumnChange::Currency(code) => set.set_column_currency(column, Some(code)),
                ColumnChange::Calendar(calendar) => set.set_column_calendar(column, Some(calendar)),
                ColumnChange::Language(tag) => set.set_column_language(column, tag),
                ColumnChange::Hyperlink(on) => set.set_column_hyperlink(column, on),
            };
            changed |= done.map_err(|e| refused(ID, &e))?;
        }
        let left = match before {
            Some(before) if changed => crate::cmd::data_linking::follow_column_unlocked(doc, id, &before, ID)?,
            _ => 0,
        };
        Ok(((changed, left), changed))
    })?;
    let mut answer = changed_answer(s, id, changed, ID)?;
    if let Some(note) = guarded_note(left) {
        answer["notes"] = json!([note]);
    }
    Ok(answer)
}

// ------------------------------------------------------------------------------------------------------------ data.view
