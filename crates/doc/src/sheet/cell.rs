//! A cell: a formula and a cached value with a unit, as a file holds them.
//!
//! What a cell *owns*: a local formula, and a local value. A cell with `F="Inh"` owns no
//! formula, and a value it holds beside `Inh` is a cached result of evaluating the formula it inherits, on this sheet.
//! The model keeps that as the file did: [`FormulaSlot::Inherit`] and the value, with no copy of the source's formula
//! text anywhere. [`Cell::origin`] says which of the cases a cell is.

mod formula_slot;

pub use formula_slot::{FormulaSlot, INHERIT_MARKER, NO_FORMULA_MARKER};

use std::sync::Arc;

use diacraft_formula::Expr;

use crate::parts::package::{Ext, Kept};
use crate::sheet::raw::{Passthrough, RawAttrs};
use crate::sheet::value::Value;

/// The name of the cell whose element text is its value when the element has no `V`: the `Value` of a Shape Data, User-defined or
/// field row.
pub const TEXT_VALUE_CELL: &str = "Value";

/// What a cell owns.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Origin {
    /// A local formula, a `No Formula` marker, or no formula and a value of its own: the search ends here.
    Local,
    /// `F="Inh"` with a `V` of its own: the cached result of the inherited formula, evaluated on this sheet.
    InheritedWithCachedValue,
    /// `F="Inh"` with no `V` (943 cells directly under a shape in the census, 703 in rows): the source's value stands.
    Inherited,
}

/// The things a cell rarely has, kept out of the cell so that the many cells that have none stay small.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CellExtra {
    /// Text inside the element, beside or instead of `V`: `<Cell N="Copyright">Some text</Cell>`.
    pub text: Option<Arc<str>>,
    /// Elements, comments and processing instructions inside the cell: a `RefBy`, `<?NewValue V?>` (R12 of the preservation spec).
    pub passthrough: Passthrough,
    /// What the element holds that no field reads, tagged by format; see [`crate::package`]. It lives here, in the part of a cell that few have, so that
    /// the slot costs a cell nothing.
    pub ext: Ext<Kept>,
}

/// A cell. Cloning one copies a few reference counts.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Cell {
    /// `F`: see [`FormulaSlot`].
    pub formula: FormulaSlot,
    /// `V`, as text, if there is one. No `V` is a malformed cell with a default of its own.
    pub value: Option<Value>,
    /// `U`, verbatim: a unit the model knows (`IN`, `MM`, `DEG`) or any other text (`NURBS`, `POLYLINE`, `GUID`). Read it as
    /// a unit with [`diacraft_units::parse_unit`] when it is one.
    pub unit: Option<Arc<str>>,
    /// `E`, verbatim: the error of the last evaluation. `V` then holds the last good value.
    pub error: Option<Arc<str>>,
    /// Attributes the model has no field for, in file order.
    pub raw: RawAttrs,
    /// Text and child nodes, if any. **`Some` holds something**: the readers (`sheetxml`'s) make it only for a cell that has text or child nodes, and no
    /// command makes `Some(CellExtra::default())`. The derived equality would tell that from `None`, so a writer that builds one empty is wrong, and
    /// the reader's rule is pinned by a test (`integration-tests/crates/sheetxml/it/sheet/reading.rs`).
    pub extra: Option<Arc<CellExtra>>,
}

impl Cell {
    /// An empty cell: no formula, no value.
    pub fn new() -> Cell {
        Cell::default()
    }

    /// A cell from the four attributes a file gives it. `f` is parsed as [`FormulaSlot::read`] does, with `budget`. Nothing is
    /// normalised: `v`, `u` and `e` are kept as the strings they are.
    pub fn read(f: Option<&str>, v: Option<&str>, u: Option<&str>, e: Option<&str>, budget: &mut usize) -> Cell {
        Cell {
            formula: f.map_or(FormulaSlot::Absent, |f| FormulaSlot::read(f, budget)),
            value: v.map(Value::from_text),
            unit: u.map(Arc::from),
            error: e.map(Arc::from),
            raw: RawAttrs::new(),
            extra: None,
        }
    }

    /// A local constant: a value and no formula.
    pub fn constant(value: Value) -> Cell {
        Cell { value: Some(value), ..Cell::default() }
    }

    /// A constant number, rounded to nine places ([`Value::number9`]).
    pub fn number(n: f64) -> Cell {
        Cell::constant(Value::number9(n))
    }

    /// A constant length in inches, rounded to nine places and shown in inches.
    pub fn inches(inches: f64) -> Cell {
        Cell::number(inches).with_unit("IN")
    }

    /// A constant angle in radians, rounded to nine places and shown in degrees.
    pub fn angle(radians: f64) -> Cell {
        Cell::number(radians).with_unit("DEG")
    }

    /// A constant text, such as a colour or a name.
    pub fn text_constant(text: &str) -> Cell {
        Cell::constant(Value::from_text(text))
    }

    /// A local formula, parsed with the default limits of the parser, and its value.
    pub fn with_formula(source: &str, value: Option<Value>) -> Cell {
        let formula = diacraft_formula::parse(source);
        Cell { formula: FormulaSlot::Local(Arc::new(formula)), value, ..Cell::default() }
    }

    /// An inherited formula (`F="Inh"`) with the result it was last evaluated to on this sheet, if there is one.
    pub fn inherited(value: Option<Value>) -> Cell {
        Cell { formula: FormulaSlot::Inherit, value, ..Cell::default() }
    }

    /// The same cell with unit `u`.
    pub fn with_unit(mut self, u: &str) -> Cell {
        self.unit = Some(Arc::from(u));
        self
    }

    /// What the cell owns: see [`Origin`].
    pub fn origin(&self) -> Origin {
        match (&self.formula, &self.value) {
            (FormulaSlot::Inherit, Some(_)) => Origin::InheritedWithCachedValue,
            (FormulaSlot::Inherit, None) => Origin::Inherited,
            _ => Origin::Local,
        }
    }

    /// Whether the cell holds a formula of its own, which is what only a local cell can.
    pub fn owns_formula(&self) -> bool {
        matches!(self.formula, FormulaSlot::Local(_))
    }

    /// Whether the search for a formula ends at this cell: step 1. An expression, `No Formula` and no `F`
    /// end it; `Inh` does not. (reports one reader treating a cell with only a `U` as contributing
    /// nothing; the spec's rule is followed here, and this is the one place to change it.)
    pub fn ends_search(&self) -> bool {
        !matches!(self.formula, FormulaSlot::Inherit)
    }

    /// Whether the cell's formula is `GUARD(...)`: its outermost call is `GUARD`. A formula that does not
    /// parse, a marker and a plain value are not guarded.
    pub fn is_guarded(&self) -> bool {
        match &self.formula {
            FormulaSlot::Local(f) => matches!(&f.ast, Ok(Expr::Call(call)) if call.is("GUARD")),
            _ => false,
        }
    }

    /// The text inside the element, if any.
    pub fn text(&self) -> Option<&str> {
        self.extra.as_ref().and_then(|e| e.text.as_deref())
    }

    /// Whether the cell called `name` **holds its value as the text of its element**: it is a [`TEXT_VALUE_CELL`] and its value is the
    /// (non-empty) text inside it. A file writes such a cell with no `V` (`<Cell N="Value" F="Inh">Seats left</Cell>`), and a writer gives it none either (a writer does not add a `V` a cell
    /// had none of); the same cell with a `V` equal to its text reads and writes as this one, which is the same value.
    pub fn value_is_text(&self, name: &str) -> bool {
        name == TEXT_VALUE_CELL && matches!((&self.value, self.text()), (Some(value), Some(text)) if !text.is_empty() && value.text() == text)
    }

    /// The cell without the text inside its element: the element's other content stays, and an extra left holding nothing is none (a reader never makes an empty one).
    pub fn drop_text(&mut self) {
        let Some(extra) = self.extra.as_mut().filter(|extra| extra.text.is_some()) else {
            return;
        };
        let inside = Arc::make_mut(extra);
        inside.text = None;
        if *inside == CellExtra::default() {
            self.extra = None;
        }
    }
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/doc/src/sheet/cell/tests.rs"]
mod tests;
