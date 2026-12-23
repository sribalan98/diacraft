//! The **look** of a sheet: everything of its own that a `THEMEVAL()` with no argument reads. Two sheets of one look have the same answer in the same cell, so an
//! answer can be kept for the look and not for the sheet (`look_answers.rs`).

use diacraft_doc::SheetRef;

use crate::eval::Evaluator;
use crate::theme::eval::CUSTOM_SCHEME;

/// The cells that pick a colour variant and a style variant, read as the scheme cells are.
const VARIANT_CELLS: [&str; 2] = ["VariationColorIndex", "VariationStyleIndex"];

/// The `Quick Style` cells a property or an entry is picked by.
const QUICK_CELLS: [&str; 10] = [
    "QuickStyleType",
    "QuickStyleFillColor",
    "QuickStyleLineColor",
    "QuickStyleFontColor",
    "QuickStyleShadowColor",
    "QuickStyleFillMatrix",
    "QuickStyleLineMatrix",
    "QuickStyleFontMatrix",
    "QuickStyleEffectsMatrix",
    "QuickStyleVariation",
];

/// The numbers of the cells above, as the bits they are held in, with the two things beside them that a call asks of its sheet. What else a call reads is the drawing's:
/// the theme parts, the root style and the masters of the custom colour sets.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(crate) struct Look {
    /// The five scheme cells, each its own number, its group's or its page's.
    schemes: [u64; 5],
    variants: [u64; 2],
    quick: [u64; 10],
    /// Whether the shape is one-dimensional: a connector's lists answer for it.
    one_dimensional: bool,
    /// The master of a custom colour set, where the colour scheme is one.
    custom: Option<u32>,
}

impl Evaluator<'_, '_> {
    /// The look of `sheet`: about 20 steps. It says nothing once the steps have run out on the way ([`Evaluator::exhausted`]).
    pub(crate) fn look_of(&mut self, sheet: &SheetRef) -> Look {
        let schemes = self.scheme_cells(sheet);
        Look {
            schemes: schemes.map(f64::to_bits),
            variants: VARIANT_CELLS.map(|cell| self.scheme_cell(sheet, cell).to_bits()),
            quick: QUICK_CELLS.map(|cell| self.theme_number(sheet, cell).to_bits()),
            one_dimensional: self.is_one_dimensional(sheet),
            custom: if schemes[1] == CUSTOM_SCHEME { self.custom_scheme_master(sheet) } else { None },
        }
    }
}
