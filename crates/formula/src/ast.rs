//! The tree of a parsed formula.
//!
//! The tree is what the text says and no more. It holds names as written (the case of a cell name matters,
//! and a function name is matched without regard to case by whoever evaluates it), numbers as
//! written (`2.54 cm` is 2.54 and the unit `CM`, not the stored 1), and an operator as an operator: `a + b` is [`Expr::Binary`]
//! and `_ADD(a, b)` is a call, though both mean the same. Parentheses leave no node, only
//! the shape they give. Nothing here is evaluated, and no name is looked up.

mod binary_op;
mod call;
mod expr;
mod implicit_measure;
mod number;
mod segment;
mod unary_op;

pub use binary_op::BinaryOp;
pub use call::Call;
pub use expr::{CellRef, Expr, push_qualifier_args};
pub use implicit_measure::ImplicitMeasure;
pub use number::Number;
pub use segment::{Index, Segment};
pub use unary_op::UnaryOp;

use std::sync::Arc;

/// The function spelling of `%`.
pub const PERCENT_FUNCTION: &str = "_PCT";

/// One part of a sheet qualifier, before a `!`.
#[derive(Clone, Debug, PartialEq)]
pub enum Qualifier {
    /// A name: `Door`, `Door.7`, `Sheet.12`, `'Left-Door'`, `ThePage`, `TheDoc`, `Pages[Site-2]`, `Styles`.
    Path(Vec<Segment>),
    /// A call that returns a sheet: `LISTSHEETREF(2)!Width`.
    Call {
        /// The name as written.
        name: Arc<str>,
        /// The argument slots, as in [`Call::args`].
        args: Vec<Option<Expr>>,
    },
}
