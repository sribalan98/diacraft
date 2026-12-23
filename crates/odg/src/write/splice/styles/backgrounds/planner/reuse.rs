//! The page layout a page of the plan takes: the one it was read with, one of the same size, or a new one that keeps what no cell says of the old.

use diacraft_doc::{Page, RawAttrs, stamp_cells};

use super::{Planner, same_layout};
use crate::read::LayoutSize;
use crate::write::WriteError;
use crate::write::changes::compare::page_unit;
use crate::write::markup::scan::Fam;
use crate::write::splice::styles::backgrounds::NewLayout;
use crate::write::styling::stylemap::{CellVal, PAGE_CELLS, page_ops};

impl Planner<'_, '_> {
    /// The page layout of `size` for `page`: the one it was read with while its cells are as read, else one a master page keeps or the plan makes,
    /// else a new one. **A page whose layout holds a property no cell reads takes no layout that lacks it**, so it gets a new one that holds them.
    pub(super) fn layout_for(&mut self, size: &LayoutSize, page: &Page) -> Result<String, WriteError> {
        self.work.charge_steps(self.layouts.len())?;
        if let Some(own) = self.own_layout(size, page) {
            if !self.layouts.iter().any(|(_, name)| *name == own) {
                self.layouts.push((size.clone(), own.clone()));
            }
            return Ok(own);
        }
        let props = page.ext.get().map(|d| d.odf.layout_props.clone()).unwrap_or_default();
        if let Some((_, name)) = self.layouts.iter().find(|(s, name)| same_layout(s, size) && self.holds(name, &props)) {
            return Ok(name.clone());
        }
        let mut changes = Vec::new();
        for name in PAGE_CELLS {
            let Some(cell) = page.sheet.cell(name) else { continue };
            let value = CellVal::of_page(cell).map_err(WriteError::Unsupported)?;
            if name == "PrintPageOrientation" && !matches!(value.number, Some(1.0) | Some(2.0)) {
                continue;
            }
            changes.push((name, Some(value)));
        }
        let ops = page_ops(&changes).map_err(WriteError::Unsupported)?;
        let name = self.namer.next(Fam::Layout);
        let bytes = props.iter().fold(0usize, |sum, (key, value)| sum.saturating_add(key.len()).saturating_add(value.len()));
        self.work.charge_copy(bytes, self.limits)?;
        let unit = page_unit(page);
        self.out.layouts.push(NewLayout { name: name.clone(), ops, unit, held: props });
        self.layouts.push((size.clone(), name.clone()));
        Ok(name)
    }

    /// The layout `page` was read with, when the part holds it and the page's cells are the ones it was read from. A save that changes that layout's size
    /// for another page does not give it here.
    fn own_layout(&self, size: &LayoutSize, page: &Page) -> Option<String> {
        let held = &page.ext.get()?.odf;
        let own = held.layout.as_deref()?;
        if !self.i.part_layouts.contains_key(own) || held.stamp.as_ref() != Some(&stamp_cells(&page.sheet, &PAGE_CELLS)) {
            return None;
        }
        self.layouts.iter().all(|(s, name)| name != own || same_layout(s, size)).then(|| own.to_owned())
    }

    /// Whether the layout `name` holds the properties `props`: one the plan made holds the ones it was made with, and one of the part is taken only
    /// for a page that holds none.
    fn holds(&self, name: &str, props: &RawAttrs) -> bool {
        match self.out.layouts.iter().find(|made| made.name == name) {
            Some(made) => made.held == *props,
            None => props.is_empty(),
        }
    }
}
