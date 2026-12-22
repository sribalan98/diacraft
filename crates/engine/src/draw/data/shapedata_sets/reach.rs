//! A change to a shape data set's definitions, brought to the shapes the set was applied to.
//!
//! A shape or master that holds the set's marker itself gets, for each field the set had and has, the cells the change made to it, but the value, which the shape keeps unless it has none. A field the
//! set gained is added as Apply adds it. A field the set lost stays, and is the shape's own from then on. The shape's record of rows and its marker's `Prompt` follow. A shape that takes the marker
//! from its master follows the master.

use std::collections::{BTreeMap, HashMap, HashSet};

use diacraft_doc::{Document, ShapeDataSet, ShapeRef};

use super::rows::{Given, Held, Places, name_new, places};
use super::{Known, MAX_NOTES, ROWS_ROW, deleted_fields, given_by, has_value, kept, on_shape, spec_of, value_of, write_marker, write_user};
use crate::draw::Problem;
use crate::draw::shapedata::{Field, FieldSpec, MAX_FIELDS, apply_at, read_at};

/// What a change did to the fields of a set.
struct Change {
    /// The fields the set had and has, each as it was and as it is.
    pairs: Vec<(Given, Given)>,
    /// The fields the set has and did not have.
    gained: Vec<Given>,
}

impl Change {
    fn of(old: &ShapeDataSet, now: &ShapeDataSet) -> Change {
        let mut was: HashMap<String, Given> = given_by(old).into_iter().map(|g| (g.row.to_lowercase(), g)).collect();
        let (mut pairs, mut gained) = (Vec::new(), Vec::new());
        for is in given_by(now) {
            match was.remove(&is.row.to_lowercase()) {
                Some(before) => pairs.push((before, is)),
                None => gained.push(is),
            }
        }
        Change { pairs, gained }
    }
}

/// Brings each of `shapes`, which hold a marker of their own, in line with the set `now` that was `old`. The notes of values that did not read as a new type are added to `notes`.
pub(super) fn through(
    doc: &mut Document,
    old: &ShapeDataSet,
    now: &ShapeDataSet,
    shapes: &[ShapeRef],
    notes: &mut Vec<String>,
) -> Result<(), Problem> {
    let change = Change::of(old, now);
    let mut known = Known::default();
    for shape in shapes {
        bring(doc, shape, &now.name, &change, &mut known, notes)?;
    }
    Ok(())
}

fn say(notes: &mut Vec<String>, note: String) {
    if notes.len() < MAX_NOTES && !notes.contains(&note) {
        notes.push(note);
    }
}

fn changed<T: PartialEq>(before: Option<T>, now: Option<T>) -> Option<T> {
    if before == now { None } else { now }
}

/// What a field of the shape takes from the field the set had as `was` and has as `is`: the cells the change made, and the set's value when the shape's field has none.
fn rewritten(was: &Given, is: &Given, field: &Field, notes: &mut Vec<String>) -> FieldSpec {
    let (before, now) = (spec_of(was), spec_of(is));
    FieldSpec {
        row: Some(field.row.clone()),
        label: changed(before.label, now.label),
        kind: changed(before.kind, now.kind),
        format: changed(before.format, now.format),
        prompt: changed(before.prompt, now.prompt),
        sort_key: changed(before.sort_key, now.sort_key),
        invisible: changed(before.invisible, now.invisible),
        ask: changed(before.ask, now.ask),
        lang_id: changed(before.lang_id, now.lang_id),
        calendar: changed(before.calendar, now.calendar),
        value: if has_value(field) { None } else { value_of(&is.field, notes) },
        ..FieldSpec::default()
    }
}

/// The list of fields that makes the change on a shape whose fields are `current`: each field as it is but those the change reaches.
fn specs_for(
    change: &Change,
    current: &[Field],
    homes: &[Option<&Field>],
    added: &Places,
    new: Vec<(usize, String)>,
    notes: &mut Vec<String>,
) -> Vec<FieldSpec> {
    let mut specs: Vec<FieldSpec> = current.iter().map(kept).collect();
    let at: HashMap<&str, usize> = current.iter().enumerate().map(|(n, f)| (f.row.as_str(), n)).collect();
    // A field the shape has already, of the row name and the label a gained field has, is written over as Apply writes it.
    let mut over: Vec<(&String, &usize)> = added.over.iter().collect();
    over.sort_unstable_by_key(|(row, _)| at.get(row.as_str()).copied().unwrap_or(usize::MAX));
    for (row, n) in over {
        if let (Some(place), Some(given)) = (at.get(row.as_str()), change.gained.get(*n))
            && let (Some(slot), Some(field)) = (specs.get_mut(*place), current.get(*place))
        {
            *slot = FieldSpec { row: slot.row.clone(), ..spec_of(given) };
            if !has_value(field) {
                slot.value = value_of(&given.field, notes);
            }
        }
    }
    for ((was, is), home) in change.pairs.iter().zip(homes) {
        if let Some(field) = home
            && let Some(slot) = at.get(field.row.as_str()).and_then(|place| specs.get_mut(*place))
        {
            *slot = rewritten(was, is, field, notes);
        }
    }
    for (n, name) in new {
        if let Some(given) = change.gained.get(n) {
            specs.push(FieldSpec { name: Some(name), value: value_of(&given.field, notes), ..spec_of(given) });
        }
    }
    specs
}

/// Brings one shape in line: its fields, its record of rows and its marker.
fn bring(doc: &mut Document, shape: &ShapeRef, set: &str, change: &Change, known: &mut Known, notes: &mut Vec<String>) -> Result<(), Problem> {
    let (marker, mut record) = on_shape(doc, shape);
    known.learn(doc, &marker);
    let was = record.clone();
    let current = read_at(doc, shape)?;
    let held = Held::of(&current.fields);
    let homes: Vec<Option<&Field>> = change.pairs.iter().map(|(before, _)| held.home(&record, before)).collect();
    let staying: Vec<&Given> = known.fields(marker.iter().filter(|n| n.as_str() != set)).collect();
    let mut added = places(&held, &record, &change.gained, &staying);
    // A row the shape deleted takes no write, so its name is not free either.
    let mut taken: HashSet<String> =
        current.fields.iter().map(|f| f.row.to_lowercase()).chain(deleted_fields(doc, shape).iter().map(|n| n.to_lowercase())).collect();
    let new = name_new(&change.gained, &mut added.of, &mut taken);
    if current.fields.len().saturating_add(new.len()) > MAX_FIELDS {
        return Err(Problem::bad(format!("a shape holds at most {MAX_FIELDS} shape data fields, and this change would give it more")));
    }
    let specs = specs_for(change, &current.fields, &homes, &added, new, notes);
    for note in apply_at(doc, shape, &specs, true)?.notes {
        say(notes, note);
    }
    // The rows the set's fields are in now: the fields it had that the shape still holds, and those it gained. A field it lost is no longer recorded, so it is the shape's own.
    let mut rows: BTreeMap<String, String> = BTreeMap::new();
    for ((_, is), home) in change.pairs.iter().zip(&homes) {
        if let Some(field) = home {
            rows.insert(is.row.clone(), field.row.clone());
        }
    }
    for (given, row) in change.gained.iter().zip(&added.of) {
        if let Some(row) = row {
            rows.insert(given.row.clone(), row.clone());
        }
    }
    record.put(set, rows);
    record.keep(&marker, &taken);
    if record != was {
        write_user(doc, shape, ROWS_ROW, record.text().as_deref())?;
    }
    write_marker(doc, shape, &marker, known)
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/draw/data/shapedata_sets/reach/tests.rs"]
mod tests;
