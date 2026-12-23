//! Where a shape newly linked to a row takes its data graphic from.

use std::collections::HashMap;

use diacraft_doc::Document;
use diacraft_doc::data_sets::DataSet;

use crate::draw::Problem;
use crate::draw::data_graphic;
use crate::draw::scan::Named;

use super::{Give, SeenRow};

/// The graphics the shapes of a page show, and which shapes are linked to which row of a data set: what a shape newly linked to a row takes its graphic from.
pub(super) struct Donors {
    /// The graphic of each shape of the page that shows one.
    shows: HashMap<u32, Give>,
    /// The shapes linked to each row of the set, as `(page, shape)`.
    by_row: HashMap<u32, Vec<(u32, u32)>>,
    /// Where each of the shapes in `shows` is: the order of the paths is the order of the shapes on the page.
    places: Named,
}

impl Donors {
    /// What `graphics`, the design graphics of page `page`, and the data graphics of the drawing on it show, and what `set` links.
    pub(super) fn read(doc: &Document, page: u32, set: &DataSet, graphics: &[data_graphic::Info]) -> Result<Donors, Problem> {
        let mut shows: HashMap<u32, Give> = HashMap::new();
        for g in graphics {
            let (Some(host), Some(design)) = (g.shape, data_graphic::design(&g.design)) else { continue };
            // The range a design that draws a number draws, in the field's unit, as `data_graphic.list` gives it.
            let range = g.min.zip(g.max).filter(|_| design.follows == Some(data_graphic::Follows::Number));
            shows.entry(host).or_insert(Give::Design { design, field: g.field.clone(), range });
        }
        for host in data_graphic::definition::hosts_on(doc, page, None)? {
            if !host.definition.is_empty() {
                shows.entry(host.shape).or_insert(Give::Definition(host.definition));
            }
        }
        let places = Named::of(doc, page, shows.keys().copied())?;
        Ok(Donors { shows, by_row: set.shapes_by_row(), places })
    }

    /// The graphic of the first shape of page `page`, in page order, that is linked to the row `shape` is linked to and shows a graphic that a shape with the rows `rows` can be given
    /// (**provisional**: only one such shape was observed; which of several it would take is not read). `None` where no such shape shows one.
    pub(super) fn graphic_for(&self, set: &DataSet, page: u32, shape: u32, rows: &[SeenRow]) -> Option<Give> {
        let row = set.row_of_shape(page, shape)?;
        let mut found: Vec<(&[u32], &Give)> = self
            .by_row
            .get(&row)?
            .iter()
            .filter(|&&(on, other)| on == page && other != shape)
            .filter_map(|&(_, other)| Some((self.places.get(other)?.path.as_slice(), self.shows.get(&other)?)))
            .collect();
        found.sort_by_key(|&(path, _)| path);
        found.into_iter().map(|(_, give)| give).find(|give| give.fits(rows)).cloned()
    }
}
