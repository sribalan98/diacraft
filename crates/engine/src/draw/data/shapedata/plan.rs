//! What the fields of the shape are as the call begins, and what it has used of them.

use std::collections::{HashMap, HashSet};

use crate::draw::Problem;

use super::{
    CALENDAR_WORDS, Field, FieldSpec, Final, Kind, LANG_WORDS, Listed, MAX_ITEMS, MAX_TEXT_CHARS, MAX_VALUE_CHARS, Stored, calendar_name, coerce,
    is_unset_date, items_of, q,
};

/// The longest a row's name is, in characters.
pub const MAX_NAME_CHARS: usize = 128;

/// The longest a language tag a field is given is, in characters (ours).
pub const MAX_LANG_CHARS: usize = 64;

/// What the fields of the shape are as the call begins, and what it has used of them.
pub(super) struct Plan<'a> {
    pub(super) current: &'a Listed,
    pub(super) by_row: HashMap<&'a str, &'a Field>,
    /// The names of the rows (lower case) that are taken, the shape's own and those the call makes.
    pub(super) taken: HashSet<String>,
    /// The rows the list names.
    pub(super) seen: HashSet<String>,
    /// Whether the list is the shape's whole list.
    pub(super) whole: bool,
    pub(super) notes: Vec<String>,
}

impl Plan<'_> {
    /// The row a field names, which the shape must have, once, and which is not renamed.
    fn existing(&mut self, spec: &FieldSpec, row: &str, n: usize) -> Result<Field, Problem> {
        let found = self.by_row.get(row).copied().ok_or_else(|| {
            let have: Vec<&str> = self.current.fields.iter().take(20).map(|f| f.row.as_str()).collect();
            Problem::bad(format!(
                "field {n}: the shape has no shape data row named {} (it has {})",
                q(row),
                if have.is_empty() { "none".to_owned() } else { have.join(", ") }
            ))
        })?;
        if !self.seen.insert(row.to_owned()) {
            return Err(Problem::bad(format!("field {n}: the row {} is named twice", q(row))));
        }
        if let Some(name) = spec.name.as_deref().filter(|name| *name != row) {
            return Err(Problem::bad(format!(
                "field {n}: a field is not renamed (formulas read it as Prop.{row}): the name {} is not given to it; change its label instead",
                q(name)
            )));
        }
        Ok(found.clone())
    }

    /// The name of a new row.
    fn new_name(&mut self, spec: &FieldSpec, n: usize) -> Result<String, Problem> {
        let name = match &spec.name {
            Some(name) => {
                if !writable(name) {
                    return Err(Problem::bad(format!(
                        "field {n}: the name {} is not a name a formula can use (letters, digits and underscores, not starting with a digit)",
                        q(name)
                    )));
                }
                if self.taken.contains(&name.to_lowercase()) {
                    return Err(Problem::bad(format!("field {n}: the name {} is already used by another field", q(name))));
                }
                name.clone()
            }
            None => new_field_name(spec.label.as_deref().unwrap_or_default(), &self.taken),
        };
        self.taken.insert(name.to_lowercase());
        Ok(name)
    }

    /// A field the list makes: blank, a string.
    pub(super) fn made(&mut self, spec: &FieldSpec, n: usize) -> Result<Field, Problem> {
        let name = self.new_name(spec, n)?;
        let label = spec.label.as_deref().map(str::trim).filter(|l| !l.is_empty()).map_or_else(|| name.clone(), str::to_owned);
        Ok(Field {
            row: name,
            label,
            kind: Kind::String,
            known: true,
            type_code: Some(0),
            format: String::new(),
            value: String::new(),
            unit: Some("STR".to_owned()),
            formula: None,
            shown: String::new(),
            prompt: String::new(),
            sort_key: String::new(),
            invisible: false,
            ask: false,
            lang_id: None,
            calendar: None,
            items: Vec::new(),
        })
    }

    /// The field as the list has it: the row it names, or a new one, and the cells it gives.
    pub(super) fn field(&mut self, spec: &FieldSpec, n: usize) -> Result<Final, Problem> {
        let said = |p: Problem| Problem { message: format!("field {n}: {}", p.message), ..p };
        check_spec_texts(spec).map_err(said)?;
        let (mut field, is_new) = match &spec.row {
            Some(row) => (self.existing(spec, row, n)?, false),
            None => (self.made(spec, n)?, true),
        };
        let was_kind = field.kind;
        give_cells(&mut field, spec, is_new);
        if field.kind.is_list() && field.format.split(';').filter(|i| !i.is_empty()).count() > MAX_ITEMS {
            return Err(Problem::bad(format!("field {n}: a list holds at most {MAX_ITEMS} items")));
        }
        field.items = if field.kind.is_list() { items_of(&field.format) } else { Vec::new() };
        let value = self.value(&field, spec, is_new, was_kind, n)?;
        join_list(&mut field, value.as_ref(), n)?;
        Ok(Final { field, is_new, value, given: spec.value.is_some() })
    }

    /// The value a field is to be written: the one given, else the one it has read again as a new type.
    pub(super) fn value(&mut self, field: &Field, spec: &FieldSpec, is_new: bool, was_kind: Kind, n: usize) -> Result<Option<Stored>, Problem> {
        if let Some(text) = &spec.value {
            let stored = coerce(field.kind, text, field.unit.as_deref(), &field.value, &field.items).map_err(|m| {
                if self.whole {
                    Problem::bad(format!("field {n} ({}): {m}", q(&field.row)))
                } else {
                    Problem::bad(format!("the value of {}: {m}", q(&field.row)))
                }
            })?;
            return Ok(Some(stored));
        }
        // A field with no value, or a date never set, has no value of the new type either.
        let none = field.value.is_empty() || is_unset_date(was_kind, &field.value, field.unit.as_deref());
        if is_new || (field.kind != was_kind && none) {
            return Ok(Some(Stored::clear(field.kind)));
        }
        if field.kind == was_kind {
            return Ok(None);
        }
        match coerce(field.kind, &field.value, field.unit.as_deref(), &field.value, &field.items) {
            Ok(stored) => Ok(Some(stored)),
            Err(_) => {
                self.notes.push(format!(
                    "the value {} of {} does not read as a {}: it is kept as it was",
                    q(&field.value),
                    q(&field.row),
                    field.kind.label().to_lowercase()
                ));
                Ok(None)
            }
        }
    }
}

/// Whether `text` is a language tag as a `LangID` cell holds one (`en-US`, a culture name of RFC 4646): parts of ASCII letters and digits apart at hyphens, the first 2 to 8
/// letters and each other 1 to 8 letters or digits, at most [`MAX_LANG_CHARS`] in all (ours: the shape of a tag, not the registry of its parts).
pub fn is_language_tag(text: &str) -> bool {
    if text.len() > MAX_LANG_CHARS {
        return false;
    }
    let mut parts = text.split('-');
    let first = parts.next().unwrap_or_default();
    (2..=8).contains(&first.len())
        && first.bytes().all(|b| b.is_ascii_alphabetic())
        && parts.all(|p| (1..=8).contains(&p.len()) && p.bytes().all(|b| b.is_ascii_alphanumeric()))
}

/// Whether `c` may not be in a label, a name, a prompt, a format or a sort key: the controls, and the invisible and direction marks that make a text read as another.
pub(crate) fn is_hidden(c: char) -> bool {
    c.is_control() || matches!(c, '\u{200b}'..='\u{200f}' | '\u{2028}' | '\u{2029}' | '\u{202a}'..='\u{202e}' | '\u{2066}'..='\u{2069}' | '\u{feff}')
}

fn check_text(what: &str, text: &str, most: usize, lines: bool) -> Result<(), Problem> {
    if text.chars().take(most + 1).count() > most {
        return Err(Problem::bad(format!("`{what}` must be at most {most} characters")));
    }
    if text.chars().any(|c| is_hidden(c) && !(lines && matches!(c, '\n' | '\t'))) {
        return Err(Problem::bad(format!("`{what}` must not hold control characters or invisible marks")));
    }
    Ok(())
}

/// Whether `name` is a name a formula can write after `Prop.`: letters, digits and `_`, not starting with a digit.
pub(crate) fn writable(name: &str) -> bool {
    !name.is_empty() && name.chars().all(|c| c.is_alphanumeric() || c == '_') && !name.starts_with(|c: char| c.is_ascii_digit())
}

/// A row name made of a label.
pub(crate) fn name_of(label: &str) -> String {
    let mut out = String::new();
    let mut gap = false;
    for c in label.trim().chars() {
        if c.is_alphanumeric() || c == '_' {
            if gap && !out.is_empty() {
                out.push('_');
            }
            gap = false;
            out.push(c);
        } else {
            gap = true;
        }
    }
    if out.starts_with(|c: char| c.is_ascii_digit()) {
        out.insert(0, '_');
    }
    out.chars().take(MAX_NAME_CHARS).collect()
}

/// The name `shapedata.define` gives a field of the label `label` that is given no name, among the names `taken` (lower case). The Define Shape Data dialog shows it for a new field.
pub fn new_field_name(label: &str, taken: &HashSet<String>) -> String {
    let base = name_of(label);
    if base.is_empty() { free_name_numbered("Property", taken) } else { free_name(&base, taken) }
}

/// The first of `base`, `base_2`, `base_3`... that `taken` (lower case) does not hold.
pub(crate) fn free_name(base: &str, taken: &HashSet<String>) -> String {
    if !taken.contains(&base.to_lowercase()) {
        return base.to_owned();
    }
    let room = MAX_NAME_CHARS.saturating_sub(12);
    let base: String = base.chars().take(room).collect();
    let mut n = 2u64;
    loop {
        let name = format!("{base}_{n}");
        if !taken.contains(&name.to_lowercase()) {
            return name;
        }
        n += 1;
    }
}

/// The first of `Base1`, `Base2`... that `taken` (lower case) does not hold.
fn free_name_numbered(base: &str, taken: &HashSet<String>) -> String {
    let mut k = 1u64;
    loop {
        let name = format!("{base}{k}");
        if !taken.contains(&name.to_lowercase()) {
            return name;
        }
        k += 1;
    }
}

/// The texts a field is given are checked before anything is built.
fn check_spec_texts(spec: &FieldSpec) -> Result<(), Problem> {
    for (what, text, most, lines) in [
        ("label", &spec.label, MAX_TEXT_CHARS, false),
        ("name", &spec.name, MAX_NAME_CHARS, false),
        ("format", &spec.format, MAX_VALUE_CHARS, false),
        ("value", &spec.value, MAX_VALUE_CHARS, true),
        ("prompt", &spec.prompt, MAX_TEXT_CHARS, true),
        ("sort_key", &spec.sort_key, MAX_TEXT_CHARS, false),
    ] {
        if let Some(text) = text {
            check_text(what, text, most, lines)?;
        }
    }
    if let Some(tag) = spec.lang_id.as_deref().filter(|t| !is_language_tag(t)) {
        return Err(Problem::bad(format!("{} {LANG_WORDS}", q(tag))));
    }
    if let Some(n) = spec.calendar.filter(|n| calendar_name(*n).is_none()) {
        return Err(Problem::bad(format!("the calendar {n} is not one of the calendars: {CALENDAR_WORDS}")));
    }
    Ok(())
}

/// The cells a field is given in a list, over the field as it was.
fn give_cells(field: &mut Field, spec: &FieldSpec, is_new: bool) {
    if !is_new && let Some(label) = &spec.label {
        field.label = label.trim().to_owned();
    }
    if let Some(kind) = spec.kind {
        field.kind = kind;
        field.known = true;
        field.type_code = Some(i64::from(kind.code()));
    }
    if let Some(format) = &spec.format {
        field.format.clone_from(format);
    }
    if let Some(prompt) = &spec.prompt {
        field.prompt.clone_from(prompt);
    }
    if let Some(sort_key) = &spec.sort_key {
        field.sort_key.clone_from(sort_key);
    }
    field.invisible = spec.invisible.unwrap_or(field.invisible);
    field.ask = spec.ask.unwrap_or(field.ask);
    if let Some(tag) = &spec.lang_id {
        field.lang_id = Some(tag.clone());
    }
    field.calendar = spec.calendar.or(field.calendar);
}

/// A variable list takes a new value into its items, at the end.
fn join_list(field: &mut Field, value: Option<&Stored>, n: usize) -> Result<(), Problem> {
    let Some(stored) = value.filter(|s| field.kind == Kind::VariableList && !s.v.is_empty() && !field.items.contains(&s.v)) else {
        return Ok(());
    };
    if field.items.len() >= MAX_ITEMS {
        return Err(Problem::bad(format!("field {n}: a list holds at most {MAX_ITEMS} items")));
    }
    field.items.push(stored.v.clone());
    // The value joins the end of the `Format` as it stands: rewriting it from the items would drop its empty entries, which a master's list may hold (a Status with an empty
    // choice first).
    field.format = if field.format.is_empty() { stored.v.clone() } else { format!("{};{}", field.format, stored.v) };
    check_text("format", &field.format, MAX_VALUE_CHARS, false).map_err(|p| Problem { message: format!("field {n}: {}", p.message), ..p })
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/draw/data/shapedata/plan/tests.rs"]
mod tests;
