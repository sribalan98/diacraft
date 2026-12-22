//! **Repeat Plants**: a plant and its spacing make a block of `rows` by `columns` plants whose centres are one spacing apart, the columns running to the right and the
//! rows down the page. The plant itself is the first, at its place. All of them get one new block number and their row and column; the data is the plant's own, copied with it.

use std::collections::BTreeSet;

use diacraft_doc::{Document, MAX_SHAPES_PER_PAGE, Owner, Shape, ShapeRef, SheetRef};

use super::parts::{self, Kind};
use super::{MAX_BLOCKS, Repeated, blocks};
use crate::draw::{PasteRoute, Placement, Problem, Reader, copy_shapes, page_stats, paste_shapes, require_shape};
use crate::schedule::parts::{Writes, number, user};

/// How many shapes the shape and all its members are.
fn shapes_in(shape: &Shape) -> usize {
    let mut count = 0_usize;
    let mut left = vec![shape];
    while let Some(next) = left.pop() {
        count = count.saturating_add(1);
        left.extend(next.children.iter().map(std::sync::Arc::as_ref));
    }
    count
}

/// Places the block of `rows` by `columns` plants from the plant `id` of `page`; new shapes take `ID`s above `above`. Answers what was done and the highest `ID` given.
pub(crate) fn repeat(doc: &mut Document, page: u32, id: u32, rows: u32, columns: u32, above: u32) -> Result<(Repeated, u32), Problem> {
    let no_plant = || Problem::failed(format!("there is no plant at {id}: Repeat Plants works on a plant of the page's top level"));
    let at = require_shape(doc, page, id).map_err(|_| no_plant())?;
    if at.path.len() != 1 {
        return Err(no_plant());
    }
    let sheet = SheetRef::Shape(ShapeRef { owner: Owner::Page(page), path: at.path.clone() });
    let found = parts::read(doc, page);
    let spacing = {
        let reader = Reader::new(doc);
        if parts::kind_of(&reader, &sheet) != Some(Kind::Plant) {
            return Err(no_plant());
        }
        let Some(plant) = found.plant(id) else { return Err(no_plant()) };
        let Some(spacing) = plant.spacing_inches() else {
            return Err(Problem::failed("the plant has no spacing: set Spacing in its Shape Data first"));
        };
        spacing
    };
    let used: BTreeSet<u32> = found.plants.iter().map(|p| p.block).filter(|n| *n != 0).collect();
    let block = (used.len() < MAX_BLOCKS)
        .then(|| blocks::free_number(&used))
        .flatten()
        .ok_or_else(|| Problem::failed("a page holds at most 1,024 blocks of plants"))?;
    let copies = usize::try_from(rows.saturating_mul(columns).saturating_sub(1)).map_err(|_| Problem::failed("too many plants"))?;
    let per = doc.shape(&at).map_or(1, |shape| shapes_in(shape));
    let (highest, count) = page_stats(doc, page).ok_or_else(|| Problem::bad(format!("there is no page {page}")))?;
    if per.saturating_mul(copies).saturating_add(count) > MAX_SHAPES_PER_PAGE {
        return Err(Problem::failed(format!("a page holds at most {MAX_SHAPES_PER_PAGE} shapes, and the block would take it past that")));
    }

    let clip = copy_shapes(doc, page, &[id])?;
    let mut above = above.max(highest);
    let mut ids = Vec::with_capacity(copies);
    let mut notes: Vec<String> = Vec::new();
    let mut places = Vec::with_capacity(copies.saturating_add(1));
    places.push((id, 0, 0));
    for row in 0..rows {
        for column in 0..columns {
            if row == 0 && column == 0 {
                continue;
            }
            let offset = Placement::Offset(f64::from(column) * spacing, -f64::from(row) * spacing);
            // A repeat is a duplicate of the plant.
            let pasted = paste_shapes(doc, page, &clip, offset, above, PasteRoute::Duplicate)?;
            above = above.max(pasted.highest);
            let copy = pasted.ids.first().copied().ok_or_else(|| Problem::failed("a plant could not be copied"))?;
            ids.push(copy);
            places.push((copy, row, column));
            for note in pasted.notes {
                if !notes.contains(&note) {
                    notes.push(note);
                }
            }
        }
    }
    let mut writes = Writes::default();
    for (plant, row, column) in places {
        writes.put(plant, user("Block"), number(f64::from(block)));
        writes.put(plant, user("BlockRow"), number(f64::from(row)));
        writes.put(plant, user("BlockColumn"), number(f64::from(column)));
    }
    writes.commit(doc, page)?;
    let message = (!notes.is_empty()).then(|| notes.join(" "));
    Ok((Repeated { page, block, ids, rows, columns, spacing, message }, above))
}
