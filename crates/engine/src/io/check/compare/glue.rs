//! The glue of a page or a master: which ends of its shapes are glued, and whether the file holds each connection.

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_doc::{Connect, Connects};
use diacraft_odg::EndGlue;

use super::super::class::Class;
use super::super::meter::Stop;
use super::{Compare, cut};

/// What the reader of a file makes of the formulas of a glued end.
#[derive(Clone, Copy)]
pub(super) enum GluedEnd {
    /// The formula of the glue, in the form of the reader, whatever the drawing says it with.
    InItsForm,
    /// The formula of the point that an element of an `.odg` glues the end to, and none for the whole of a shape: any other formula is the drawing's.
    OfPoint(EndGlue),
}

/// What makes two connections one: the two shapes, the cell of each and the part of each that is glued (`FromPart` and `ToPart`).
type ConnectKey = (u32, u32, Option<Arc<str>>, Option<Arc<str>>, Option<u32>, Option<u32>);

impl GluedEnd {
    /// Whether `formula` is the glue's own, which the file says by the connection.
    pub(super) fn makes(self, formula: &str) -> bool {
        match self {
            GluedEnd::InItsForm => true,
            GluedEnd::OfPoint(glue) => glue.gives(formula),
        }
    }
}

impl Compare<'_> {
    /// The glued ends of the shapes of a page: in an `.odg` by what its elements glue an end to, else from the page's connections.
    pub(super) fn glued_ends_of_page(&mut self, page: &diacraft_doc::Page) -> Result<(), Stop> {
        if !self.reads_odg() {
            return self.glued_ends(&page.connects);
        }
        let (ends, steps) = diacraft_odg::glued_ends(page);
        self.step(usize::try_from(steps).unwrap_or(usize::MAX))?;
        let ends = ends.iter().flat_map(|(id, ends)| ends.iter().zip([true, false]).map(|(glue, begin)| ((*id, begin), *glue)));
        self.glued = ends.filter_map(|(end, glue)| Some((end, GluedEnd::OfPoint(glue?)))).collect();
        Ok(())
    }

    /// The glued ends of the shapes of a page or a master, from its connections: a step for each. A master rides in an `.odg` as the drawing has it, so no formula of it is one a reader makes.
    pub(super) fn glued_ends(&mut self, connects: &Connects) -> Result<(), Stop> {
        self.step(connects.len())?;
        self.glued.clear();
        if self.reads_odg() {
            return Ok(());
        }
        for connect in connects.iter() {
            match connect.from_cell.as_deref() {
                Some(cell) if cell.starts_with("Begin") => {
                    self.glued.insert((connect.from_sheet, true), GluedEnd::InItsForm);
                }
                Some(cell) if cell.starts_with("End") => {
                    self.glued.insert((connect.from_sheet, false), GluedEnd::InItsForm);
                }
                _ => {}
            }
        }
        Ok(())
    }

    /// The connections of a page or a master: each of the drawing's is in the file's, **between the shapes paired with its own** (a file that numbers the shapes anew holds the same
    /// connections under other numbers, which [`Class::ShapeNumbers`] tells once for each shape; a connection is lost when it joins other shapes, other cells or other parts of them, or is
    /// not there). A part a connection does not say is the one its cell names ([`part_named`]).
    pub(super) fn connections(&mut self, before: &Connects, after: &Connects) -> Result<(), Stop> {
        self.step(before.len().saturating_add(after.len()))?;
        let key = |c: &Connect, from: u32, to: u32| {
            let from_part = c.from_part.or_else(|| part_named(c.from_cell.as_deref()));
            let to_part = c.to_part.or_else(|| part_named(c.to_cell.as_deref()));
            (from, to, c.from_cell.clone(), c.to_cell.clone(), from_part, to_part)
        };
        let mut have: HashMap<ConnectKey, usize> = HashMap::new();
        for connect in after.iter() {
            *have.entry(key(connect, connect.from_sheet, connect.to_sheet)).or_insert(0) += 1;
        }
        for wanted in before.iter() {
            let paired = |id: u32| self.paired_ids.get(&id).copied().unwrap_or(id);
            let mapped = key(wanted, paired(wanted.from_sheet), paired(wanted.to_sheet));
            match have.get_mut(&mapped) {
                Some(left) if *left > 0 => *left -= 1,
                _ => {
                    let (from, to, cell) = (wanted.from_sheet, wanted.to_sheet, wanted.from_cell.clone());
                    self.count(Class::Connections, 1, || {
                        format!("the end {:?} of the shape {from} glued to the shape {to}", cell.as_deref().map(cut))
                    });
                }
            }
        }
        Ok(())
    }
}

/// The part of a shape that a cell of a connection names, for a connection that says no part: an end of a connector by its cell (9 the begin, 12 the end), the whole shape by `PinX` (3) and
/// the connection point of a numbered row by `Connections.X1` and on (100 and the row).
fn part_named(cell: Option<&str>) -> Option<u32> {
    match cell? {
        "BeginX" | "BeginY" => Some(9),
        "EndX" | "EndY" => Some(12),
        "PinX" => Some(3),
        cell => cell.strip_prefix("Connections.X")?.parse::<u32>().ok()?.checked_add(99),
    }
}
