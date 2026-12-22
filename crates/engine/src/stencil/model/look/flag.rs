//! A number or a formula of a flag or a pattern cell of a master (`NoShow`, `NoLine`, a `LinePattern`): constant 0 or 1, or a formula of the shape's Shape Data, which the master's cells settle to the value it gives at the default Shape Data.

use diacraft_doc::Cell;

use crate::stencil::plain;

/// A number or a formula of a flag or a pattern cell of a master (`NoShow`, `NoLine`, a `LinePattern`): constant 0 or 1, or a formula of the shape's Shape Data, which the master's cells settle
/// to the value it gives at the default Shape Data.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Flag {
    Off,
    On,
    Formula(&'static str),
}

impl Flag {
    /// The cell: 0, 1, or the formula with no value yet (the master's build settles it).
    pub(crate) fn cell(&self) -> Cell {
        match self {
            Flag::Off => plain(0.0),
            Flag::On => plain(1.0),
            Flag::Formula(formula) => Cell::with_formula(formula, None),
        }
    }
}
