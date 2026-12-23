//! What a link, a refresh and a column setting write to the Shape Data of the linked shapes (`docs/commands/data.md`,
//! "Linking rows to shapes").

use std::collections::{BTreeMap, BTreeSet, HashSet};
use std::sync::Arc;

use diacraft_doc::data_sets::{Column, DataSet};
use diacraft_doc::{Document, ShapeRef, SheetRef};

use super::{Target, data_set, data_set_mut, fields_of, held_by_others, kind_of, refused, rows_by_id, value_of};
use crate::draw::shapedata::{self, LinkWrite, NewField, SeenRow};
use crate::draw::sheet_follow::{RowRenames, follow_row_names};
use crate::draw::{Problem, require_shape_indexed, row_names};

/// What a refresh wrote on the linked shapes of one page.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Written {
    /// How many shapes took a value.
    pub updated: usize,
    /// How many values were left for a `GUARD`.
    pub left: usize,
}

/// A shape linked to a row of a data set, with the rows of its Shape Data.
struct Linked {
    page: u32,
    at: ShapeRef,
    shape: u32,
    rows: Vec<SeenRow>,
}

/// What an answer says of the values a link, a refresh or a column setting left for a `GUARD` (`docs/commands/data.md`, `data.link`): nothing when none were.
pub(crate) fn guarded_note(left: usize) -> Option<String> {
    match left {
        0 => None,
        1 => Some("1 guarded value is left".to_owned()),
        _ => Some(format!("{left} guarded values are left")),
    }
}

/// The shapes linked to a row of `set`, each once.
fn linked_shapes(doc: &Document, set: &DataSet) -> Result<Vec<Linked>, Problem> {
    let places: BTreeSet<(u32, u32)> = set.links().map(|link| (link.page, link.shape)).collect();
    let mut linked = Vec::with_capacity(places.len());
    for (page, shape) in places {
        let Ok(at) = require_shape_indexed(doc, page, shape) else { continue };
        let rows = shapedata::seen_rows(doc, &at)?;
        linked.push(Linked { page, at, shape, rows });
    }
    Ok(linked)
}

/// Gives a column of `set_id` another field name where the one it has is taken on a shape that needs a new row for it: the name with `_2`, `_3` and so on that no row of
/// those shapes or of any shape linked to the set, and no column of the set, has, ignoring case. The rows that hold the column's values on the shapes linked before take the new name
/// too, and every formula that names them follows, so that hiding, relabelling and refreshing the column find them.
fn free_field_names(doc: &mut Document, page: u32, set_id: u32, targets: &mut [Target], only: Option<&str>) -> Result<(), Problem> {
    let set = data_set(doc, set_id)?;
    let mut wanted: Vec<usize> = Vec::new();
    for target in targets.iter() {
        let held = held_by_others(&doc.data_sets, set_id, page, target.shape, &target.rows);
        let found = fields_of(&set, &target.rows, &held);
        for (at, (column, found)) in set.columns().iter().zip(found).enumerate() {
            let asked = column.visible && only.is_none_or(|identity| &*column.identity == identity);
            if asked && found.is_none() && !wanted.contains(&at) {
                let name = column.field_name.to_lowercase();
                if target.rows.iter().any(|r| r.name.to_lowercase() == name) {
                    wanted.push(at);
                }
            }
        }
    }
    if wanted.is_empty() {
        return Ok(());
    }
    let linked = linked_shapes(doc, &set)?;
    let mut taken: HashSet<String> = set.columns().iter().map(|c| c.field_name.to_lowercase()).collect();
    for target in targets.iter() {
        taken.extend(row_names::taken(doc, &target.at, "Property", target.rows.iter().map(|r| r.name.as_str())));
    }
    for shape in &linked {
        taken.extend(row_names::taken(doc, &shape.at, "Property", shape.rows.iter().map(|r| r.name.as_str())));
    }
    let mut renames = RowRenames::default();
    let mut renamed: Vec<ShapeRef> = Vec::new();
    for at in wanted {
        let Some(column) = set.columns().get(at) else { continue };
        let base: String = column.field_name.chars().take(shapedata::MAX_NAME_CHARS.saturating_sub(8)).collect();
        // As many numbers as there are names taken and one: one is free.
        let name = (2..=taken.len().saturating_add(2))
            .map(|n| format!("{base}_{n}"))
            .find(|name| !taken.contains(&name.to_lowercase()))
            .ok_or_else(|| Problem::failed("no field name is left for the data"))?;
        taken.insert(name.to_lowercase());
        let (old, new): (Arc<str>, Arc<str>) = (Arc::clone(&column.field_name), Arc::from(name.as_str()));
        for shape in &linked {
            let held = held_by_others(&doc.data_sets, set_id, shape.page, shape.shape, &shape.rows);
            if fields_of(&set, &shape.rows, &held).get(at).copied().flatten().is_some_and(|field| field.name == *old) {
                let names = renames.sheets.entry(SheetRef::Shape(shape.at.clone())).or_default();
                if names.is_empty() {
                    renamed.push(shape.at.clone());
                }
                names.push((Arc::clone(&old), Arc::clone(&new)));
            }
        }
        data_set_mut(doc, set_id)?.set_column_field_name(&column.identity, &name).map_err(refused)?;
    }
    if renamed.is_empty() {
        return Ok(());
    }
    // The formulas first: each reference is found where its row is.
    follow_row_names(doc, &renames)?;
    for at in &renamed {
        if let Some(names) = renames.sheets.get(&SheetRef::Shape(at.clone())) {
            shapedata::rename_rows(doc, at, names)?;
        }
    }
    for target in targets.iter_mut().filter(|target| renames.sheets.contains_key(&SheetRef::Shape(target.at.clone()))) {
        target.read_again(doc)?;
    }
    Ok(())
}

/// Brings back the row of a column's field that the shape has marked deleted, where the shape shows no field of the column: the master's field is back when a hidden column is shown again,
/// or a row is linked again, and takes the row's value.
fn bring_back(doc: &mut Document, page: u32, set: &DataSet, target: &mut Target, only: Option<&str>) -> Result<(), Problem> {
    let held = held_by_others(&doc.data_sets, set.id(), page, target.shape, &target.rows);
    let missing: HashSet<&str> = set
        .columns()
        .iter()
        .zip(fields_of(set, &target.rows, &held))
        .filter(|(column, found)| column.visible && only.is_none_or(|identity| &*column.identity == identity) && found.is_none())
        .map(|(column, _)| &*column.field_name)
        .collect();
    if !missing.is_empty() && row_names::revive(doc, &target.at, "Property", |name| missing.contains(name))? {
        target.read_again(doc)?;
    }
    Ok(())
}

/// Writes the fields of data set `set_id` to the shapes `(shape, row)` of page `page`, which are linked to those rows: for each shown column the field the shape has takes the row's
/// value and `DataLinked` 1, and a shape that has none gets one. A hidden column writes nothing. `only` limits it to one column, by identity. → how many
/// values were left for a `GUARD`.
pub(super) fn write_fields(doc: &mut Document, page: u32, set_id: u32, pairs: &[(u32, u32)], only: Option<&str>) -> Result<usize, Problem> {
    let mut targets = pairs.iter().map(|&(shape, row)| Target::read(doc, page, shape, row)).collect::<Result<Vec<_>, _>>()?;
    let asked = data_set(doc, set_id)?;
    for target in &mut targets {
        bring_back(doc, page, &asked, target, only)?;
    }
    free_field_names(doc, page, set_id, &mut targets, only)?;
    let set = data_set(doc, set_id)?;
    let data = rows_by_id(&set);
    let language = diacraft_doc::lang::document_language(doc, None).as_str().to_owned();
    let mut shapes = Vec::with_capacity(targets.len());
    for target in &targets {
        // A link is always to a row the set holds.
        let Some(&row) = data.get(&target.row) else { continue };
        let held = held_by_others(&doc.data_sets, set_id, page, target.shape, &target.rows);
        let mut writes = Vec::new();
        for (column, found) in set.columns().iter().zip(fields_of(&set, &target.rows, &held)) {
            if !column.visible || only.is_some_and(|identity| &*column.identity != identity) {
                continue;
            }
            let value = value_of(&set, row, column);
            let label = shapedata::held(&column.display_name);
            match found {
                Some(field) => {
                    writes.push(LinkWrite::Fill { row: field.name.clone(), value, formula: field.formula.clone() });
                    // A field linking made is kept in step with its column, and one the shape had keeps its own heading and type.
                    if field.name == *column.field_name {
                        if field.label != label {
                            writes.push(LinkWrite::Label { row: field.name.clone(), label });
                        }
                        if field.kind != kind_of(column) {
                            writes.push(LinkWrite::Type { row: field.name.clone(), kind: kind_of(column) });
                        }
                    }
                }
                None => writes.push(LinkWrite::Make(NewField {
                    row: column.field_name.to_string(),
                    label,
                    kind: kind_of(column),
                    value,
                    calendar: column.calendar.unwrap_or(0),
                })),
            }
        }
        shapes.push((target.at.clone(), writes));
    }
    Ok(shapedata::write_linked(doc, page, &shapes, &language)?.values)
}

/// Writes the values of the rows of data set `set_id` to the linked shapes `(shape, row)` of page `page`: each field the shape has of a shown column takes its row's value when the field
/// is linked (`DataLinked` 1) or the set overwrites what a person typed, and never where a `GUARD` holds it. A `SETATREF` field writes the cell it names. A refresh adds no field
/// and takes none away. **A shape on a locked layer is written like any other**: no message and no count says otherwise.
///
/// **Provisional:** what turns `DataLinked` off when a person types a value is not read. Project rule: typing does.
pub(crate) fn refresh_fields(doc: &mut Document, page: u32, set_id: u32, pairs: &[(u32, u32)]) -> Result<Written, Problem> {
    let set = data_set(doc, set_id)?;
    let overwrite = set.settings().overwrite;
    let data = rows_by_id(&set);
    let mut done = Written::default();
    let mut shapes = Vec::with_capacity(pairs.len());
    for &(shape, row) in pairs {
        let Ok(at) = require_shape_indexed(doc, page, shape) else { continue };
        let Some(&row) = data.get(&row) else { continue };
        let rows = shapedata::seen_rows(doc, &at)?;
        let held = held_by_others(&doc.data_sets, set_id, page, shape, &rows);
        let mut writes = Vec::new();
        for (column, found) in set.columns().iter().zip(fields_of(&set, &rows, &held)) {
            let Some(field) = found.filter(|f| column.visible && (overwrite || f.linked)) else { continue };
            if field.formula.as_deref().is_some_and(shapedata::guards) {
                done.left = done.left.saturating_add(1);
            } else {
                writes.push(LinkWrite::Fill { row: field.name.clone(), value: value_of(&set, row, column), formula: field.formula.clone() });
            }
        }
        if !writes.is_empty() {
            done.updated = done.updated.saturating_add(1);
            shapes.push((at, writes));
        }
    }
    let language = diacraft_doc::lang::document_language(doc, None).as_str().to_owned();
    let left = shapedata::write_linked(doc, page, &shapes, &language)?;
    done.updated = done.updated.saturating_sub(left.shapes);
    done.left = done.left.saturating_add(left.values);
    Ok(done)
}

/// Brings the linked shapes to a setting of a column, in the edit that made it: `before` is the column as it was. A new heading relabels the field on every linked shape; hiding
/// the column takes away the field linking made and leaves one the shape had; showing it again adds the fields back; a new type writes `Type` and, where the field is still linked, the
/// value read as the new type, and a new unit or currency rewrites that value too (a value takes its column's unit). → how many values were left for a `GUARD`.
pub(crate) fn follow_column(doc: &mut Document, set_id: u32, before: &Column) -> Result<usize, Problem> {
    let set = data_set(doc, set_id)?;
    let mut left = 0_usize;
    let Some(after) = set.column(&before.identity).cloned() else { return Ok(left) };
    let renamed = after.display_name != before.display_name;
    let retyped = after.kind != before.kind;
    let revalued = retyped || after.unit != before.unit || after.currency != before.currency;
    let hidden = before.visible && !after.visible;
    let shown = !before.visible && after.visible;
    if !(renamed || revalued || hidden || shown) || set.link_count() == 0 {
        return Ok(left);
    }
    let mut pages: BTreeMap<u32, Vec<(u32, u32)>> = BTreeMap::new();
    for link in set.links() {
        pages.entry(link.page).or_default().push((link.shape, link.row));
    }
    let data = rows_by_id(&set);
    for (page, pairs) in pages {
        let mut writes = Vec::new();
        for &(shape, row) in &pairs {
            let Ok(at) = require_shape_indexed(doc, page, shape) else { continue };
            let rows = shapedata::seen_rows(doc, &at)?;
            let held = held_by_others(&doc.data_sets, set_id, page, shape, &rows);
            // The field of the column as it was: the other columns' fields are theirs.
            let others: HashSet<&str> = set
                .columns()
                .iter()
                .zip(fields_of(&set, &rows, &held))
                .filter(|(c, _)| c.identity != before.identity)
                .filter_map(|(_, f)| f.map(|r| r.name.as_str()))
                .chain(held.iter().copied())
                .collect();
            let field = rows
                .iter()
                .find(|r| !others.contains(r.name.as_str()) && r.name == *before.field_name)
                .or_else(|| rows.iter().find(|r| !others.contains(r.name.as_str()) && r.label == *before.display_name));
            let Some(field) = field else { continue };
            if hidden && field.name == *before.field_name {
                shapedata::take_rows(doc, page, &at, &HashSet::from([field.name.clone()]))?;
                continue;
            }
            let mut wanted = Vec::new();
            if renamed {
                wanted.push(LinkWrite::Label { row: field.name.clone(), label: shapedata::held(&after.display_name) });
            }
            if revalued && after.visible {
                if retyped {
                    wanted.push(LinkWrite::Type { row: field.name.clone(), kind: kind_of(&after) });
                }
                if field.linked
                    && let Some(&data_row) = data.get(&row)
                {
                    wanted.push(LinkWrite::Fill { row: field.name.clone(), value: value_of(&set, data_row, &after), formula: field.formula.clone() });
                }
            }
            writes.push((at, wanted));
        }
        let language = diacraft_doc::lang::document_language(doc, None).as_str().to_owned();
        left = left.saturating_add(shapedata::write_linked(doc, page, &writes, &language)?.values);
        if shown {
            left = left.saturating_add(write_fields(doc, page, set_id, &pairs, Some(&after.identity))?);
        }
    }
    Ok(left)
}
