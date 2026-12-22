//! A call: `qualifier!NAME(args)`.

use std::sync::Arc;

use super::{Expr, Qualifier};

/// A call: `qualifier!NAME(args)`.
#[derive(Clone, Debug, PartialEq)]
pub struct Call {
    /// The sheet qualifiers before the name, outermost first (`Sheet.5!SHEETREF()` has one). Empty for most calls.
    pub qualifiers: Vec<Qualifier>,
    /// The name as written. Match it without regard to case; a name no one knows is still a call.
    pub name: Arc<str>,
    /// The argument slots in order. An empty slot is `None` and keeps its place: `F(1,,3)` has three slots. `F()` has
    /// none.
    pub args: Vec<Option<Expr>>,
}

impl Call {
    /// Whether the name is `name`, in any letter case.
    pub fn is(&self, name: &str) -> bool {
        self.name.eq_ignore_ascii_case(name)
    }
}
