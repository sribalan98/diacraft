//! A call as a function sees it: the call, the context its arguments are read in, and the context the call itself is read on, which a sheet qualifier before it sets.

use diacraft_formula::{Call, Expr};

use crate::eval::context::env::Env;

/// A call as a function sees it: the call, the context its arguments are read in, and the context the call itself is read on, which a
/// sheet qualifier before it sets.
pub(crate) struct Site<'a> {
    pub call: &'a Call,
    pub env: &'a Env,
    pub target: &'a Env,
}

impl Site<'_> {
    /// The number of argument slots, empty ones included.
    pub(crate) fn len(&self) -> usize {
        self.call.args.len()
    }

    /// The expression in slot `i`, or `None` for an empty slot or one past the end.
    pub(crate) fn arg(&self, i: usize) -> Option<&Expr> {
        self.call.args.get(i).and_then(Option::as_ref)
    }
}
