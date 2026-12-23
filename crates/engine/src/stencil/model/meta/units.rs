//! The units of a page, which choose between the two sizes a master has.

use diacraft_doc::{Document, Page};

/// The units of a page, which choose between the two sizes a master has.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Units {
    Us,
    Metric,
}

impl Units {
    /// The word a command answers: `us` or `metric`.
    pub fn word(self) -> &'static str {
        match self {
            Units::Us => "us",
            Units::Metric => "metric",
        }
    }

    /// The units of page `page` of `doc`. A page the drawing does not have is US.
    pub fn of_page(doc: &Document, page: u32) -> Units {
        doc.page(page).map_or(Units::Us, units_of)
    }

    /// The units of a drawing's own page, which a listing that names no page answers for: its first page that is not a background, else its first page; US with no drawing or no page.
    pub fn of_drawing(doc: Option<&Document>) -> Units {
        let page = doc.and_then(|d| d.pages.iter().find(|p| !p.background).or_else(|| d.pages.iter().next()));
        page.map_or(Units::Us, |p| units_of(p))
    }
}

/// The length unit a cell of the page's own sheet shows: `None` for one that shows none, or an implicit one (`DL`, `DP`, `DT`), which says nothing of the measure.
fn unit_of(page: &Page, cell: &str) -> Option<diacraft_units::Unit> {
    use diacraft_units::Unit;
    let text = page.sheet.cell(cell)?.unit.as_deref()?;
    diacraft_units::parse_unit(text)
        .filter(|u| u.measure() == diacraft_units::Measure::Length)
        .filter(|u| !matches!(u, Unit::DrawingDefault | Unit::PageDefault | Unit::TypeDefault))
}

fn units_of(page: &Page) -> Units {
    use diacraft_units::Unit;
    match unit_of(page, "DrawingScale").or_else(|| unit_of(page, "PageScale")) {
        Some(Unit::Millimetre | Unit::Centimetre | Unit::Metre | Unit::Kilometre) => Units::Metric,
        _ => Units::Us,
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/stencil/model/meta/units/tests.rs"]
mod tests;
