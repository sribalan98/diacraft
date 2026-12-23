//! The answer to a resolution.

use super::{DefaultSpec, Located, Rebind, Source, Warnings};
use crate::sheet::cell::FormulaSlot;
use crate::sheet::sheet_ref::SheetRef;
use crate::sheet::value::ValueKind;

/// **The functions whose answer is the shape's and not the sheet's that holds the formula**: `THEMEVAL` reads the shape's scheme and Quick Style cells,
/// `DOCLASTSAVE` is the drawing's time in any cell and `CONTAINERSHEETREF` the
/// shape's own containers. A value a master or a style saved beside one is not the shape's
/// ([`Resolved::inherits_instance_cache`]), and nor is the value of a cell that reads such a cell ([`Resolved::inherits_formula_cache`], and `calc`'s
/// `Evaluator::needs_working_out`). `THEMEVAL` stands first.
///
/// **`SHAPETEXT` is not one of them** (on how an opened file reads a container): an
/// instance's cell that calls it keeps the value its file holds, its own row's or its master's cache, and is worked out on the instance when an edit changes the text.
pub const INSTANCE_ANSWERED_CALLS: [&str; 3] = ["THEMEVAL", "DOCLASTSAVE", "CONTAINERSHEETREF"];

/// The answer to a resolution. It says where things came from and leaves evaluating to `calc`.
#[derive(Clone, Debug, PartialEq)]
pub struct Resolved<'a> {
    /// Where the formula is: the first source with an expression, `No Formula` or a value and no `F`. A formula found
    /// here is evaluated on [`Resolved::on`], not on the sheet it was found on. `Source::Default` when none ends the search.
    pub formula: Located<'a>,
    /// Where the stored value stands: the nearest cell on the way to the formula that holds a `V`. A local cell with a `V`,
    /// `Inh` or not, has the last word until an evaluation.
    pub value: Located<'a>,
    /// The sheet the formula is evaluated on: the sheet asked, the inheritor.
    pub on: SheetRef,
    /// Set when the formula was found on the master: how `Sheet.N` in it is to be read ([`Resolver::rebind`](crate::sheet::resolve::Resolver::rebind)).
    pub rebind: Option<Rebind>,
    /// What the cell is when found nowhere, and the formula some cells read instead.
    pub default: DefaultSpec,
    /// Whether the catalogue lists the cell. When it does not (a cell of a batch not yet catalogued, or a name no batch knows), its class
    /// is a guess (`style-any`) and its default kind is a plain number: a text cell reads 0 and not the empty string, and a cell a later
    /// batch puts in a family would read its style. A caller that must not guess checks this.
    pub listed: bool,
    pub warnings: Warnings,
}

impl Resolved<'_> {
    /// Whether the cell has **a formula and no value saved anywhere on the way to it**: the formula, found by inheritance, is the one thing that says what the cell holds
    /// A cell with `F="Inh"` and no value finds the formula of the master or the style it inherits from; a cell with a value, `Themed`
    /// or not, a constant, and a cell found nowhere are no such cell. What a reader of cells does with one is worked out ([`Resolved::on`] is the sheet to run it on), where
    /// it reads a cell to draw or to show it, and not read it as holding the default of its kind.
    pub fn holds_unsaved_formula(&self) -> bool {
        self.value.cell.and_then(|c| c.value.as_ref()).is_none() && self.formula.cell.is_some_and(|c| matches!(c.formula, FormulaSlot::Local(_)))
    }

    /// Whether the value is **a cache of another sheet for a call that answers for this shape**: the shape holds no value of its own, the nearest one is a master's or a
    /// style's, and the formula found calls one of [`INSTANCE_ANSWERED_CALLS`]. Such a value is what the sheet that holds the formula came to, with its own theme cells,
    /// text and containers, and not what this shape does. The marker `Themed` is no cache: it is asked of the theme as it is read.
    pub fn inherits_instance_cache(&self) -> bool {
        self.inherits_formula_cache()
            && self.formula.cell.is_some_and(|c| matches!(&c.formula, FormulaSlot::Local(f) if f.calls_any(&INSTANCE_ANSWERED_CALLS)))
    }

    /// Whether the value is **a cache of another sheet for a formula**: the shape holds no value of its own, the nearest one is a master's or a style's and is no marker,
    /// and the formula found is a formula. Such a cell is worked out on the shape when the formula calls one of [`INSTANCE_ANSWERED_CALLS`]
    /// ([`Resolved::inherits_instance_cache`]) or reads a cell that is ([`Resolved::answers_for_the_shape`], and `calc`'s `Evaluator::needs_working_out` for the chain).
    /// This is the question that comes first and costs nothing: a cell that is no such cache is read as saved.
    pub fn inherits_formula_cache(&self) -> bool {
        matches!(self.on, SheetRef::Shape(_))
            && self.value.source != Source::Local
            && self.formula.cell.is_some_and(|c| matches!(c.formula, FormulaSlot::Local(_)))
            && self.value.cell.and_then(|c| c.value.as_ref()).is_some_and(|v| !v.is_themed())
    }

    /// Whether the value is **a cache of a call that answers for the shape, other than `THEMEVAL`**: the cells a chain of readers starts from.
    /// `THEMEVAL` answers only where the shape selects a theme ([`Resolved::cache_waits_for_a_theme`]) and starts no chain.
    pub fn answers_for_the_shape(&self) -> bool {
        self.inherits_instance_cache() && !self.cache_waits_for_a_theme()
    }

    /// Whether the cell holds **a value of its own** (the shape's, `Inh` or not): the last word on the cell until it is worked out, and the end of a chain of cells that follow
    /// a call that answers for the shape.
    pub fn holds_own_value(&self) -> bool {
        self.value.source == Source::Local && self.value.cell.is_some_and(|c| c.value.is_some())
    }

    /// Of an inherited cache ([`Resolved::inherits_instance_cache`]): whether `THEMEVAL` is the only one of the listed functions its formula calls, which answers for a
    /// shape only where the shape selects a theme (`calc`'s `Evaluator::evaluate_worked_out`).
    pub fn cache_waits_for_a_theme(&self) -> bool {
        self.formula.cell.is_some_and(|c| matches!(&c.formula, FormulaSlot::Local(f) if !f.calls_any(&INSTANCE_ANSWERED_CALLS[1..])))
    }

    /// **The first question of a reader of cells** that draws or shows them: whether the formula is worked out on [`Resolved::on`] in place of reading the saved value,
    /// because there is none anywhere ([`Resolved::holds_unsaved_formula`]) or because it is another sheet's ([`Resolved::inherits_instance_cache`]). A formula that then
    /// gives no value leaves an inherited cache as it was read, and a cell with no value to the reader's own rule ([`Resolver::root_standin`](crate::sheet::resolve::Resolver::root_standin)).
    ///
    /// **It is the first question and not the only one:** a cell whose cache another sheet saved is worked out as well when it reads, through any chain of such cells, a cell
    /// that calls a function that answers for the shape ([`Resolved::inherits_formula_cache`] says whether to ask; the question is `calc`'s `Evaluator::needs_working_out`,
    /// which needs the formulas' references and the `doc` crate has no evaluator). A reader asks that one.
    pub fn needs_working_out(&self) -> bool {
        self.holds_unsaved_formula() || self.inherits_instance_cache()
    }

    /// Whether the cell follows the theme: its value is the marker `Themed`, or it holds **a call of `THEMEVAL` and no value** (a file that leaves the value out beside the call
    /// is read as the same call with the marker beside it). A formula with no value that does not call it is a formula and no more, and so is a call with a value saved.
    pub fn reads_theme(&self) -> bool {
        match self.value.cell.and_then(|c| c.value.as_ref()) {
            Some(value) => value.is_themed(),
            None => self.formula.cell.is_some_and(|c| matches!(&c.formula, FormulaSlot::Local(f) if f.calls("THEMEVAL"))),
        }
    }

    /// The kind of value a cell with no `V` reads as: by its unit when the cell found has one, else the
    /// default of the cell's own type.
    pub fn kind_if_no_value(&self) -> ValueKind {
        self.formula.cell.and_then(|c| c.unit.as_deref()).and_then(ValueKind::from_unit).unwrap_or(self.default.kind)
    }
}
