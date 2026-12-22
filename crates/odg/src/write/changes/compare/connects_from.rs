//! The connections of a page's model by the shape they are from, indexed when a shape first asks.

use crate::ext::payload::Glue;
use crate::read::Affine;
use crate::write::changes::compare::end_named;
use crate::write::elements::own::{self};
use crate::write::{WriteError, WriteWork};
use diacraft_doc::{Connect, Page, Shape};
use std::collections::HashMap;

/// The connections of a page's model by the shape they are from, indexed when a shape first asks.
#[derive(Default)]
pub(super) struct ConnectsFrom<'a>(Option<HashMap<u32, Vec<&'a Connect>>>);

impl<'a> ConnectsFrom<'a> {
    /// What the model glues each end of the 1-D shape `shape` to, with the places the ends are drawn at on the page through `outer`: what DiaCraft's data may carry of its glue is held to it.
    /// An end with no place is left out. The connections of the page are looked at once, and those of the shape counted.
    pub(super) fn glue_of(&mut self, page: &'a Page, shape: &Shape, outer: &Affine, work: &mut WriteWork) -> Result<Vec<Glue>, WriteError> {
        if self.0.is_none() {
            work.charge_steps(page.connects.len())?;
            let mut from: HashMap<u32, Vec<&Connect>> = HashMap::new();
            for c in page.connects.iter() {
                from.entry(c.from_sheet).or_default().push(c);
            }
            self.0 = Some(from);
        }
        let connects = self.0.as_ref().and_then(|from| from.get(&shape.id)).map_or(&[][..], Vec::as_slice);
        work.charge_steps(connects.len())?;
        let Some(ends) = own::ends(&shape.sheet, outer) else { return Ok(Vec::new()) };
        Ok(connects
            .iter()
            .filter_map(|c| {
                let begin = end_named(c.from_cell.as_deref())?;
                let at = own::place_micro(ends[usize::from(!begin)])?;
                let to_cell = c.to_cell.as_deref().unwrap_or_default().to_owned();
                Some(Glue { begin, to_sheet: c.to_sheet, to_part: c.to_part, from_part: c.from_part, to_cell, at })
            })
            .collect())
    }
}
