//! What a cell's `F` attribute said.

use diacraft_formula::Formula;
use std::sync::Arc;

/// The marker `F` holds for an inherited formula.
pub const INHERIT_MARKER: &str = "Inh";

/// The marker `F` holds for no formula.
pub const NO_FORMULA_MARKER: &str = "No Formula";

/// What a cell's `F` attribute said.
#[derive(Clone, Debug, Default, PartialEq)]
pub enum FormulaSlot {
    /// No `F`: no formula here. With a `V` the cell is a local constant; the search for a formula ends at it.
    #[default]
    Absent,
    /// A formula of its own, whether or not it parses: its text is `source`, verbatim.
    Local(Arc<Formula>),
    /// `F="Inh"`: the formula is inherited. Nothing here ends the search.
    Inherit,
    /// `F="No Formula"`: no formula, deleted or blocked locally. The search ends at it (keeps the marker).
    NoFormula,
}

impl FormulaSlot {
    /// What an `F` attribute holds. The two markers are the exact words; anything else is a formula, parsed with what is left of
    /// `budget` nodes (`formula::parse_with_budget`: a document keeps a total of its own) and taken off it. The text is kept
    /// as given, and a formula that does not parse, or that the budget cannot afford, is kept just the same.
    pub fn read(f: &str, budget: &mut usize) -> FormulaSlot {
        match f {
            INHERIT_MARKER => FormulaSlot::Inherit,
            NO_FORMULA_MARKER => FormulaSlot::NoFormula,
            source => {
                let formula = diacraft_formula::parse_with_budget(source, *budget);
                *budget = budget.saturating_sub(formula.node_count());
                FormulaSlot::Local(Arc::new(formula))
            }
        }
    }

    /// The text `F` holds: the marker's words, or the formula's own text. `None` when there is no `F`.
    pub fn text(&self) -> Option<&str> {
        match self {
            FormulaSlot::Absent => None,
            FormulaSlot::Local(f) => Some(&f.source),
            FormulaSlot::Inherit => Some(INHERIT_MARKER),
            FormulaSlot::NoFormula => Some(NO_FORMULA_MARKER),
        }
    }
}
