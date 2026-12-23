//! A rule's expressions, parsed once and worked out on many sheets.
//!
//! The check of a diagram works the filter and the test of each rule out on each target: thousands of sheets for one text. [`evaluate_text`](crate::evaluate_text) makes an evaluator, with
//! its lookups, for every call; here one [`Evaluation`] keeps its lookups (the ties of a shape, the glue of a page) from one target to the next, and an [`Expression`] is parsed once. **An
//! evaluation is a validation evaluation** ([`EvalOptions::validation`](crate::EvalOptions::validation) is set): the validation functions work, and nothing is written (a `SETF` is inert, and the
//! document is only borrowed). Its budget is the one it is made with, and [`Evaluation::exhausted`] says when it has run out: the caller counts the target it stopped on as failed and goes no
//! further with the rule.

mod evaluation;
mod met_name;
mod met_names;

pub use evaluation::Evaluation;

use std::cell::Cell;
use std::sync::Arc;

use diacraft_formula::{Expr, Formula, Qualifier};

use self::met_names::MetNames;
use crate::eval::calls::registry::lookup;

/// The functions that act (the reference's page lists them as ones a rule may call and should not): a validation evaluation does nothing for each, and the call is TRUE. `SETF` and
/// `SETATREF` are not here: the evaluator has them, and a validation evaluation never writes what they ask (`SetfMode::Inert`).
const ACTION_FUNCTIONS: [&str; 8] = ["CALLTHIS", "DOCMD", "GOTOPAGE", "HYPERLINK", "OPENFILE", "PLAYSOUND", "RUNADDON", "RUNADDONWARGS"];

/// An expression, parsed. A text that does not parse is an expression too: it keeps its parse error, and working it out gives an error value, as a text that cannot be worked
/// out does.
#[derive(Clone, Debug)]
pub struct Expression {
    formula: Arc<Formula>,
}

impl Expression {
    /// Parses `text`.
    #[must_use]
    pub fn parse(text: &str) -> Expression {
        Expression { formula: Arc::new(diacraft_formula::parse(text)) }
    }

    /// The name of every function the expression calls, as written, in the order met, each name once (without regard to letter case). A text that does not parse calls none.
    #[must_use]
    pub fn function_names(&self) -> Vec<Arc<str>> {
        self.names_met(&Cell::new(0))
    }

    /// [`Self::function_names`], counting in `compared` how many times one name is held against another.
    fn names_met(&self, compared: &Cell<usize>) -> Vec<Arc<str>> {
        let Ok(root) = &self.formula.ast else { return Vec::new() };
        let mut names = MetNames::new(compared);
        let mut stack: Vec<&Expr> = vec![root];
        while let Some(e) = stack.pop() {
            match e {
                Expr::Call(c) => {
                    names.add(&c.name);
                    for q in &c.qualifiers {
                        if let Qualifier::Call { name, args } = q {
                            names.add(name);
                            stack.extend(args.iter().rev().flatten());
                        }
                    }
                    stack.extend(c.args.iter().rev().flatten());
                }
                Expr::Unary(_, x) | Expr::Percent(x) => stack.push(x),
                Expr::Binary(_, a, b) => {
                    stack.push(b);
                    stack.push(a);
                }
                _ => {}
            }
        }
        names.into_names()
    }
}

/// Whether the evaluator has the function called `name` (in any letter case): what a rule needs of each function it calls, to be run by DiaCraft at all.
#[must_use]
pub fn knows_function(name: &str) -> bool {
    lookup(name).is_some()
}

/// Whether `name` is a function that acts, which a validation evaluation does nothing for (see `ACTION_FUNCTIONS`).
#[must_use]
pub fn is_action_function(name: &str) -> bool {
    ACTION_FUNCTIONS.iter().any(|f| f.eq_ignore_ascii_case(name))
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/calc/src/eval/dry_runs/expressions/tests.rs"]
mod tests;
