//! What the style sheets that a shape can stand on say otherwise than the root ([`StyleNames`]), found once for each style sheet.

use diacraft_doc::{Cell, CellClass, CellName, Family, FormulaSlot, Resolver, Sheet, SheetRef, Source, cell_info, section_class};
use std::collections::BTreeSet;

/// The sections of the stops of a gradient.
const GRADIENTS: [&str; 2] = ["FillGradient", "LineGradient"];

/// The cells of one family that a style sheet or those it is based on say otherwise than the root, and the rows of the gradients they hold.
#[derive(Debug, Default)]
pub(super) struct StyleNames {
    pub(super) cells: Vec<CellName>,
    pub(super) stops: Vec<(&'static str, u32)>,
}

impl StyleNames {
    /// What the style sheets of the shape `on` hold for the cells of `family`, a cell that says just what the root's does left out; and the cells looked at.
    pub(super) fn of(res: &Resolver<'_>, on: &SheetRef, family: Family) -> (StyleNames, u64) {
        let class = class_of(family);
        let layers = res.lookup_layers(on, class).unwrap_or_default();
        let sheets: Vec<&Sheet> =
            layers.into_iter().filter(|(source, _)| matches!(source, Source::Style { id, .. } if *id != 0)).map(|(_, sheet)| sheet).collect();
        let root = res.sheet(&SheetRef::Style(0));
        let (mut cells, mut stops): (BTreeSet<CellName>, BTreeSet<(&'static str, u32)>) = (BTreeSet::new(), BTreeSet::new());
        let (mut said, mut looked) = (BTreeSet::new(), 0_u64);
        for sheet in sheets {
            for (name, cell) in sheet.cells.iter() {
                looked = looked.saturating_add(1);
                // The nearest style sheet that holds the cell says it, but for one that leaves it to the next.
                if cell_info(None, name.as_str()).class != class || matches!(cell.formula, FormulaSlot::Inherit) || !said.insert(name.clone()) {
                    continue;
                }
                if !root.and_then(|root| root.cells.get(name)).is_some_and(|root| says_the_same(root, cell)) {
                    cells.insert(name.clone());
                }
            }
            for section in GRADIENTS.into_iter().filter(|section| section_class(section) == class) {
                for row in sheet.sections.iter().filter(|held| held.name.as_str() == section && !held.del).flat_map(|held| held.rows.iter()) {
                    looked = looked.saturating_add(1);
                    stops.extend(row.ix.map(|ix| (section, ix)));
                }
            }
        }
        (StyleNames { cells: cells.into_iter().collect(), stops: stops.into_iter().collect() }, looked)
    }
}

/// The class of the direct cells that a style sheet gives by the link of `family`.
fn class_of(family: Family) -> CellClass {
    match family {
        Family::Fill => CellClass::FillFamily,
        Family::Line => CellClass::LineFamily,
        Family::Text => CellClass::TextFamily,
    }
}

/// Whether two cells with no formula hold one value in one unit. (A formula can come to another value on another shape.)
fn says_the_same(a: &Cell, b: &Cell) -> bool {
    a.formula.text().is_none() && b.formula.text().is_none() && a.unit == b.unit && a.value.is_some() && a.value == b.value
}
