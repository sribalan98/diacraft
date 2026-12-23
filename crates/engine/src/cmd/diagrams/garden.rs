//! `garden.repeat`: a plant and its spacing make a block of `rows` by `columns` plants, whose centres are one spacing apart across and down, in one undo step.
//! The answer is [`crate::draw::garden::Repeated`]; the block is placed by `draw::garden::repeat`, and the garden's rules then follow the edit.

use diacraft_doc::Owner;
use serde_json::Value;

use crate::Session;
use crate::cmd::params::optional_whole;
use crate::cmd::{CommandSpec, has_document, required_u32};
use crate::draw::fit_page;
use crate::draw::garden::{MAX_REPEAT_PLANTS, MAX_REPEAT_SIDE, repeat as repeat_plants};
use crate::error::{Result, bad, failed};

pub(in crate::cmd) fn specs() -> Vec<CommandSpec> {
    vec![cmd!(
        "garden.repeat",
        "Repeat Plants",
        [],
        None,
        "id: whole number, the shape of the plant, which has the word plant in its User.DiaCraftPart row and a Spacing; rows: whole number \
         from 1 to 50, the rows of the block. The plant's own row is the first and the others are below it; columns: whole number from 1 to \
         50, the columns of the block. The plant's own column is the first and the others are to its right, and rows times columns is at \
         most 400; page: whole number, optional, the id of the page of the plant (default: the first page with it). Places a block of \
         plants of the same variety, with the same data, whose centres are one spacing apart, as one undo step. It answers {page, block, \
         ids, rows, columns, spacing, message?}: block is the number of the block, ids are the copies in the order of the block. Refused in \
         words, with nothing changed: no plant at id, no Spacing, a count out of range, or a block past the page's shape limit",
        has_document,
        repeat
    )]
}

/// The count `key` gives: a whole number from 1 to [`MAX_REPEAT_SIDE`].
fn side(p: &Value, key: &str, cmd: &str) -> Result<u32> {
    let n = required_u32(p, key, cmd)?;
    if !(1..=MAX_REPEAT_SIDE).contains(&n) {
        return Err(bad(cmd, format!("`{key}` must be a whole number from 1 to {MAX_REPEAT_SIDE}")));
    }
    Ok(n)
}

fn repeat(s: &mut Session, p: &Value) -> Result<Value> {
    const ID: &str = "garden.repeat";
    let id = required_u32(p, "id", ID)?;
    let (rows, columns) = (side(p, "rows", ID)?, side(p, "columns", ID)?);
    if rows.saturating_mul(columns) > MAX_REPEAT_PLANTS {
        return Err(bad(
            ID,
            format!("a block holds at most {MAX_REPEAT_PLANTS} plants, and `rows` times `columns` is {}", rows.saturating_mul(columns)),
        ));
    }
    let named = optional_whole(p, "page", ID)?;
    let page = {
        let doc = s.document_or(ID)?;
        match named {
            Some(page) if doc.page(page).is_none() => return Err(bad(ID, format!("there is no page {page}"))),
            Some(page) => page,
            None => doc
                .pages
                .iter()
                .map(|p| p.id)
                .find(|page| doc.find_shape(Owner::Page(*page), id).is_some())
                .ok_or_else(|| failed(ID, format!("there is no plant at {id}")))?,
        }
    };
    let above = s.id_floor(page);
    let (done, highest) = s.edit("Repeat Plants", |doc| {
        let (done, highest) = repeat_plants(doc, page, id, rows, columns, above).map_err(|problem| problem.into_engine(ID))?;
        fit_page(doc, page, &done.ids).map_err(|problem| problem.into_engine(ID))?;
        Ok((done, highest))
    })?;
    s.note_id(page, highest);
    serde_json::to_value(done).map_err(|e| failed(ID, format!("the answer could not be written: {e}")))
}
