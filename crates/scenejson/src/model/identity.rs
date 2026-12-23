//! What a shape keeps of the element it was made from: the element's identity, for a save back to a scene.
use super::{
    cells::{put, text},
    price::{ROW, SECTION},
};
use crate::{ImportError, scene::Element, setting::Setting, work::Budget};
use diacraft_doc::{Row, Section, Shape};
use std::sync::Arc;

/// The `User` row of the element's `id`, a text.
pub const KEPT_ID: &str = "excalidraw_id";
/// The `User` row of the element's `seed`, a whole number.
pub const KEPT_SEED: &str = "excalidraw_seed";

/// Add the rows of `e` to the shape made from it. An id the reader made up for an element that has none is not the element's, and is not kept.
pub(super) fn keep(shape: &mut Shape, e: &Element, b: &mut Budget<'_>) -> Result<(), ImportError> {
    let mut rows = Vec::new();
    if !e.renamed {
        b.model(ROW)?;
        let mut row = Row { name: Some(Arc::from(KEPT_ID)), ..Default::default() };
        text(&mut row.cells, "Value", &e.id, b)?;
        rows.push(Arc::new(row));
    }
    if let Setting::Number(seed) = e.seed
        && seed.is_finite()
        && seed.fract() == 0.
    {
        b.model(ROW)?;
        let mut row = Row { name: Some(Arc::from(KEPT_SEED)), ..Default::default() };
        put(&mut row.cells, "Value", seed, None, b)?;
        rows.push(Arc::new(row));
    }
    if rows.is_empty() {
        return Ok(());
    }
    let sheet = Arc::make_mut(&mut shape.sheet);
    match sheet.sections.iter_mut().find(|s| s.name.as_str() == "User") {
        Some(user) => Arc::make_mut(user).rows.extend(rows),
        None => {
            b.model(SECTION)?;
            let mut user = Section::new("User", None);
            user.rows.extend(rows);
            sheet.push_section(Arc::new(user));
        }
    }
    Ok(())
}
