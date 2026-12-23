//! Giving rows of a shape's `Property` section other names: what a column whose field takes another name does to the shapes linked before it did.

use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Document, Resolver, Row, RowKey, ShapeRef, SheetRef, cells_of};

use super::{MAX_ROWS, Problem, key, shape_at_mut, too_many_rows};
use crate::draw::sheet_copy::copied;

/// What a row reads, from the shape and its master: its type and its cells.
type RowRead = (Option<Arc<str>>, Vec<(CellName, Cell)>);

/// Gives each row `old` of `names` `(old, new)` of the shape at `at` the name `new`: a row the shape holds is renamed where it is, and one it takes from its master becomes a row of
/// its own under the new name, with every cell it reads, and the master's is deleted here. A row that is not there is passed over.
pub(crate) fn rename_rows(doc: &mut Document, at: &ShapeRef, names: &[(Arc<str>, Arc<str>)]) -> Result<(), Problem> {
    for (old, new) in names {
        rename_row(doc, at, old, new)?;
    }
    Ok(())
}

fn rename_row(doc: &mut Document, at: &ShapeRef, old: &str, new: &Arc<str>) -> Result<(), Problem> {
    let Some(read) = reading(doc, at, old)? else { return Ok(()) };
    let (place, own) = take_own(doc, at, old)?;
    // A row the master gives still reads under the old name.
    let inherited = reading(doc, at, old)?.is_some();
    let mut made = own.map_or_else(Row::default, |row| (*row).clone());
    if made.local_name.as_deref() == Some(old) {
        made.local_name = Some(Arc::clone(new));
    }
    made.name = Some(Arc::clone(new));
    if inherited {
        let (row_type, cells) = read;
        made.row_type = row_type;
        made.replace_cells(cells_of(cells));
    }
    let shape = shape_at_mut(doc, at).ok_or_else(|| Problem::failed("the shape went away"))?;
    let mut counted = shape.counted_sheet();
    let section = counted.section_mut(&key()).map_err(|e| Problem::failed(e.to_string()))?;
    section.insert_row(place.unwrap_or(usize::MAX), Arc::new(made));
    if inherited {
        counted.row_mut(&key(), &RowKey::name(old)).map_err(|e| Problem::failed(e.to_string()))?.del = true;
    }
    Ok(())
}

/// Takes the shape's own row `name` out of its section: → where it stood and the row, when it held one.
fn take_own(doc: &mut Document, at: &ShapeRef, name: &str) -> Result<(Option<usize>, Option<Arc<Row>>), Problem> {
    let shape = shape_at_mut(doc, at).ok_or_else(|| Problem::failed("the shape went away"))?;
    let mut counted = shape.counted_sheet();
    let section = counted.section_mut(&key()).map_err(|e| Problem::failed(e.to_string()))?;
    let place = section.rows.iter().position(|row| !row.del && row.name.as_deref() == Some(name));
    let own = place.and_then(|place| section.rows.get(place).cloned());
    if let Some(place) = place {
        section.remove_rows(&[place]);
    }
    Ok((place, own))
}

/// What the row `name` of the shape reads, from itself and its master: `None` when it has no such row.
fn reading(doc: &Document, at: &ShapeRef, name: &str) -> Result<Option<RowRead>, Problem> {
    let res = Resolver::new(doc);
    let rows = match res.effective_rows_within(&SheetRef::Shape(at.clone()), &key(), MAX_ROWS) {
        None => return Ok(None),
        Some(Err(n)) => return Err(too_many_rows(n)),
        Some(Ok(rows)) => rows,
    };
    let found = rows.into_iter().find(|row| matches!(&row.key, RowKey::Name(n) if &**n == name));
    Ok(found.map(|row| (row.row_type, row.cells.iter().filter_map(|(cell, found)| Some((cell.clone(), copied(found)?))).collect())))
}
