//! The sets one call applies.

use std::collections::{BTreeMap, HashSet};

use diacraft_doc::{Document, SectionKey, ShapeRef};

use crate::draw::Problem;
use crate::draw::shapedata::{
    self, Field, FieldSpec, MAX_FIELDS, MAX_TEXT_CHARS, MAX_VALUE_CHARS, apply_at, calendar_name, is_hidden, is_language_tag, items_of, read_at,
    reads_as, typed_value,
};

use super::rows::{Given, Held, Record, name_new, places};
use super::{Known, ROWS_ROW, homes, kept, on_shape, q, revive, take_rows, write_marker, write_user};

/// The sets one call applies.
pub(super) struct Applying {
    /// Their names, in the order the drawing lists them.
    pub(super) ticked: Vec<String>,
    /// Their fields, in that order.
    pub(super) given: Vec<Given>,
    pub(super) remove_existing: bool,
}

impl Applying {
    /// Gives the shape the fields. → whether it changed.
    pub(super) fn to_shape(&self, doc: &mut Document, target: &ShapeRef, known: &mut Known, notes: &mut Vec<String>) -> Result<bool, Problem> {
        let (marker, record) = on_shape(doc, target);
        known.learn(doc, &marker);
        // The fields of the shape's other sets, which stay.
        let staying: Vec<&Given> =
            if self.remove_existing { Vec::new() } else { known.fields(marker.iter().filter(|n| !self.ticked.contains(n))).collect() };
        let mut changed = self.bring_back(doc, target, &record, &staying)?;
        let mut current = read_at(doc, target)?;
        let held = Held::of(&current.fields);
        let mut places = places(&held, &record, &self.given, &staying);
        if self.remove_existing {
            let mut gone = homes(&held, &record, known.fields(marker.iter()));
            gone.retain(|row| !places.over.contains_key(row));
            if take_rows(doc, target, &gone)? {
                changed = true;
                current = read_at(doc, target)?;
            }
        }
        // A row deleted here takes no write, so its name is not free either.
        let mut taken: HashSet<String> =
            current.fields.iter().map(|f| f.row.to_lowercase()).chain(deleted_fields(doc, target).iter().map(|n| n.to_lowercase())).collect();
        let new = name_new(&self.given, &mut places.of, &mut taken);
        if current.fields.len().saturating_add(new.len()) > MAX_FIELDS {
            return Err(Problem::bad(format!("a shape holds at most {MAX_FIELDS} shape data fields, and these sets would give it more")));
        }
        let mut specs: Vec<FieldSpec> = Vec::with_capacity(current.fields.len().saturating_add(new.len()));
        for field in &current.fields {
            let mut spec = kept(field);
            if let Some(given) = places.over.get(&field.row).and_then(|n| self.given.get(*n)) {
                spec = FieldSpec { row: spec.row, ..spec_of(given) };
                if !has_value(field) {
                    spec.value = value_of(&given.field, notes);
                }
            }
            specs.push(spec);
        }
        for (n, name) in new {
            let Some(given) = self.given.get(n) else { continue };
            specs.push(FieldSpec { name: Some(name), value: value_of(&given.field, notes), ..spec_of(given) });
        }
        changed |= apply_at(doc, target, &specs, true)?.changed;
        let mut names = if self.remove_existing { Vec::new() } else { marker.clone() };
        names.extend(self.ticked.iter().filter(|n| self.remove_existing || !marker.contains(n)).cloned());
        changed |= names != marker;
        // The marker follows when the shape changed at all: its prompt says the labels of the fields the sets gave.
        if changed {
            write_marker(doc, target, &names, known)?;
        }
        // A shape nothing else changed on says by its rows' names and labels what a record would.
        if changed {
            let now = self.record(record.clone(), &names, &places.of, &taken);
            if now != record {
                write_user(doc, target, ROWS_ROW, now.text().as_deref())?;
            }
        }
        Ok(changed)
    }

    /// Brings back the rows the shape took from its master and lost again that the fields go to, since a deleted row takes no write. A row of a field's name that is no field of the set stays deleted.
    fn bring_back(&self, doc: &mut Document, target: &ShapeRef, record: &Record, staying: &[&Given]) -> Result<bool, Problem> {
        let mut names: HashSet<String> = self.given.iter().flat_map(|g| g.row_names(record)).collect();
        let deleted: HashSet<String> = deleted_fields(doc, target).iter().map(|n| n.to_lowercase()).collect();
        names.retain(|name| deleted.contains(name));
        if names.is_empty() {
            return Ok(false);
        }
        // Their labels are read in a copy that has them all.
        let mut copy = doc.clone();
        revive(&mut copy, target, "Property", |n| names.contains(&n.to_lowercase()))?;
        let there = read_at(&copy, target)?;
        let wanted: HashSet<String> =
            places(&Held::of(&there.fields), record, &self.given, staying).over.keys().map(|row| row.to_lowercase()).collect();
        revive(doc, target, "Property", |n| wanted.contains(&n.to_lowercase()))
    }

    /// The shape's record `record` with the rows the fields are in now: `names` are its sets, `of` the row of each field and `taken` the names of its rows, lower case.
    fn record(&self, mut record: Record, names: &[String], of: &[Option<String>], taken: &HashSet<String>) -> Record {
        record.keep(names, taken);
        for set in &self.ticked {
            let places: BTreeMap<String, String> = self
                .given
                .iter()
                .zip(of)
                .filter(|(given, _)| given.set == *set)
                .filter_map(|(given, row)| Some((given.row.clone(), row.clone()?)))
                .collect();
            record.put(set, places);
        }
        record
    }
}

/// A text of a set's cell as a shape's field holds it: no control characters or invisible marks (`lines` keeps line breaks and tabs), and cut at `most` characters.
pub(super) fn clean(text: &str, most: usize, lines: bool) -> String {
    text.chars().filter(|c| !is_hidden(*c) || lines && matches!(c, '\n' | '\t')).take(most).collect()
}

/// What a set's field gives a shape's, all but the row and the value.
pub(super) fn spec_of(given: &Given) -> FieldSpec {
    let field = &given.field;
    let items = field.format.split(';').filter(|i| !i.is_empty()).count();
    FieldSpec {
        label: Some(given.label.clone()),
        kind: field.known.then_some(field.kind),
        format: (!field.kind.is_list() || items <= shapedata::MAX_ITEMS).then(|| clean(&field.format, MAX_VALUE_CHARS, false)),
        prompt: Some(clean(&field.prompt, MAX_TEXT_CHARS, true)),
        sort_key: Some(clean(&field.sort_key, MAX_TEXT_CHARS, false)),
        invisible: Some(field.invisible),
        ask: Some(field.ask),
        lang_id: field.lang_id.clone().filter(|t| is_language_tag(t)),
        calendar: field.calendar.filter(|c| calendar_name(*c).is_some()),
        ..FieldSpec::default()
    }
}

/// The value a set's field gives a shape's, `None` when it has none or its type does not take it (which `notes` says).
pub(super) fn value_of(field: &Field, notes: &mut Vec<String>) -> Option<String> {
    let value = clean(&field.value, MAX_VALUE_CHARS, true);
    if value.is_empty() {
        return None;
    }
    let taken = reads_as(field.kind, &value, &items_of(&field.format));
    if !taken {
        let note = format!("the value {} of {} does not read as a {}: it was left out", q(&value), q(&field.row), field.kind.label().to_lowercase());
        if notes.len() < 20 && !notes.contains(&note) {
            notes.push(note);
        }
    }
    taken.then_some(value)
}

/// Whether a shape's field has a value: a text that is not empty, and not a date never set.
pub(super) fn has_value(field: &Field) -> bool {
    !typed_value(field.kind, &field.value, field.unit.as_deref()).is_empty()
}

/// The names of the rows of its master that the shape has marked deleted in its `Property` section.
pub(super) fn deleted_fields(doc: &Document, at: &ShapeRef) -> Vec<String> {
    doc.shape(at)
        .and_then(|s| s.sheet.section(&SectionKey::new("Property", None)))
        .map(|s| s.rows.iter().filter(|r| r.del).filter_map(|r| r.name.as_deref().map(str::to_owned)).take(shapedata::MAX_ROWS).collect())
        .unwrap_or_default()
}
