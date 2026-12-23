//! A size the tester measured on a page.

use super::Extent;
use crate::stencil::meta::Units;

/// A size the tester measured on a page.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Measured {
    /// The master, by its id within the stencil.
    pub master: &'static str,
    pub units: Units,
    pub page: Page,
    /// The page's scale denominator as the source writes it: checked against the template's own page.
    pub denominator: f64,
    /// The instance's size in drawing units, in millimetres.
    pub extent: Extent,
    pub note: Note,
}

/// The page a measured drop was made on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Page {
    /// The tester's blank metric drawing at 1:1, with no template: the blank-page sizes of the per-stencil specs' M5.
    Blank,
    /// The page of a built-in template (its id) of the measured unit variant, its first page.
    Template(&'static str),
}

/// What a measured size says beyond itself.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Note {
    /// A drop the scale explains.
    Plain,
    /// A master that sizes itself from its data stopped at a least size of its data on a page beyond the range: DiaCraft's master does not copy that state.
    LeastSize,
    /// No scale explains the size (the US Telephone on the crime-scene page, the Power connection on the control-logic page): kept as the context's, and open.
    Unexplained,
}

impl Measured {
    /// A plain measurement.
    pub(crate) const fn at(master: &'static str, units: Units, page: Page, denominator: f64, extent: Extent) -> Measured {
        Measured { master, units, page, denominator, extent, note: Note::Plain }
    }

    /// The measurement with its note.
    pub(crate) const fn noted(self, note: Note) -> Measured {
        Measured { note, ..self }
    }
}
