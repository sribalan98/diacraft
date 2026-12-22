//! The words the page-edge drag shows for the size it would give the page: the two sides in the unit of Page Setup's Custom size boxes.

use diacraft_engine::lengths::short_name;
use diacraft_engine::stencil::Units;
use diacraft_units::Unit;

use crate::app::DiacraftApp;
use crate::dialogs::page_setup::custom_unit;

impl DiacraftApp {
    /// The label of a drag that would make the page on view `width` by `height` inches: in the unit the Custom size boxes read for that page (the page's measurement unit when
    /// it is a unit of paper, else inches or millimetres), inches when no page is on view.
    pub(super) fn page_resize_label(&mut self, width: f64, height: f64) -> String {
        let page = self.current_page();
        let metric = page.zip(self.session.document()).is_some_and(|(page, doc)| Units::of_page(doc, page) == Units::Metric);
        let measure = self.page_view().map_or(Unit::Inch, |setup| setup.units);
        words(width, height, custom_unit(measure, metric))
    }
}

/// `250.00 × 140.00 mm`: the sides, in inches, shown in `unit` to two places.
fn words(width: f64, height: f64, unit: Unit) -> String {
    format!("{:.2} × {:.2} {}", unit.from_internal(width), unit.from_internal(height), short_name(unit))
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/ui-egui/src/canvas/page_resize/label/tests.rs"]
mod tests;
