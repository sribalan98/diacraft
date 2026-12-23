//! The unit the tab shows lengths in.

use diacraft_engine::draw::length_unit;
use diacraft_units::Unit;

use crate::panes::measure::number_text;

use super::GROUPS;

/// The root style's values, in the order of the groups: 3/8, 1/8, 1/4 and 1/8 inch, or 7.5, 2.5, 5 and 2.5 mm.
const ROOT_INCHES: [f64; GROUPS] = [0.375, 0.125, 0.25, 0.125];

const ROOT_MILLIMETRES: [f64; GROUPS] = [7.5, 2.5, 5.0, 2.5];

/// The unit the tab shows lengths in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::dialogs::page_setup) enum Shown {
    Inches,
    Millimetres,
}

impl Shown {
    /// Millimetres where the page's scale is given in a metric unit on paper (a drawing in millimetres), inches otherwise.
    pub(super) fn of(paper_unit: &str) -> Shown {
        match length_unit(paper_unit).map(Unit::code) {
            Some("MM" | "CM" | "M" | "KM") => Shown::Millimetres,
            _ => Shown::Inches,
        }
    }

    pub(super) fn unit(self) -> Unit {
        match self {
            Shown::Inches => Unit::Inch,
            Shown::Millimetres => Unit::Millimetre,
        }
    }

    pub(in crate::dialogs::page_setup) fn word(self) -> &'static str {
        match self {
            Shown::Inches => "in",
            Shown::Millimetres => "mm",
        }
    }

    /// A length on paper, in inches, as a box shows it.
    pub(in crate::dialogs::page_setup) fn text(self, inches: f64) -> String {
        number_text(self.unit().from_internal(inches))
    }

    /// The root's value of group `group`, as a box shows it.
    pub(in crate::dialogs::page_setup) fn root(self, group: usize) -> String {
        let table = if self == Shown::Inches { &ROOT_INCHES } else { &ROOT_MILLIMETRES };
        number_text(table.get(group).copied().unwrap_or(0.0))
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/ui-egui/src/dialogs/page_setup/routing/shown/tests.rs"]
mod tests;
