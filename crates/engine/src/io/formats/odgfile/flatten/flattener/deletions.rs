//! What a shape deletes of its master's outline and connection points, kept in its copy.

use super::MAX_ROWS;
use crate::io::formats::odgfile::flatten::Work;
use diacraft_doc::{Row, Rows, Shape, Sheet};
use std::collections::HashSet;
use std::sync::Arc;

/// Puts into `sheet`, whose `Geometry` and `Connection` sections are the ones `shape` resolves to, **the rows and the sections the shape deletes** (`Del`). The copy keeps the link to
/// its master, which rides in the file, so a deletion that the file does not say gives the master's row back when the file is read, and a connector is drawn with a segment it does not have. A deleted
/// row goes where its `IX` puts it among the rows, and a deleted section after the others. Each section and row looked at is a step.
pub(super) fn keep(shape: &Shape, sheet: &mut Sheet, work: &mut Work) -> Result<(), String> {
    // The first section of a name and an `IX` is the one that counts, as in a lookup.
    let mut seen: HashSet<(&str, Option<u32>)> = HashSet::new();
    for own in shape.sheet.sections.iter().filter(|s| matches!(s.name.as_str(), "Geometry" | "Connection")) {
        work.tick((own.rows.len() as u64).saturating_add(1))?;
        if !seen.insert((own.name.as_str(), own.ix)) {
            continue;
        }
        let deleted: Vec<&Arc<Row>> = own.rows.iter().filter(|row| row.del).collect();
        if !own.del && deleted.is_empty() {
            continue;
        }
        work.tick(sheet.sections.len() as u64)?;
        let place = sheet.sections.iter().position(|s| s.name == own.name && s.ix == own.ix);
        let Some(section) = place.and_then(|at| sheet.sections.get_mut(at)) else {
            sheet.sections.push(Arc::clone(own));
            continue;
        };
        work.tick((section.rows.len() as u64).saturating_add(deleted.len() as u64))?;
        if section.rows.len().saturating_add(deleted.len()) > MAX_ROWS {
            let name = own.name.as_str();
            return Err(format!(
                "a new shape has a {name} section of more than {MAX_ROWS} rows, the deleted ones among them, and an .odg save writes at most {MAX_ROWS}"
            ));
        }
        let rows = merged(&section.rows, deleted);
        Arc::make_mut(section).rows = rows;
    }
    Ok(())
}

/// `rows` with the rows `deleted` among them: each goes before the first row whose `IX` is above its own, and one that has none (a named row) after the others.
fn merged(rows: &Rows, mut deleted: Vec<&Arc<Row>>) -> Rows {
    deleted.sort_by_key(|row| row.ix.unwrap_or(u32::MAX));
    let mut waiting = deleted.into_iter().peekable();
    let mut out: Vec<Arc<Row>> = Vec::with_capacity(rows.len().saturating_add(waiting.len()));
    for row in rows.iter() {
        while let Some(gone) = waiting.next_if(|gone| matches!((gone.ix, row.ix), (Some(a), Some(b)) if a < b)) {
            out.push(Arc::clone(gone));
        }
        out.push(Arc::clone(row));
    }
    out.extend(waiting.map(Arc::clone));
    Rows::from(out)
}
