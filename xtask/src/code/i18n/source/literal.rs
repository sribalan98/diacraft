//! A string literal.

use super::Call;

/// A string literal.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Literal {
    /// The text, with escapes read.
    pub text: String,
    /// The line it starts on, from 1.
    pub line: usize,
    /// The brackets around it, the innermost last.
    pub calls: Vec<Call>,
    /// The field it is the value of (`label` for `label: "…"`).
    pub field: Option<String>,
    /// The words of a `// i18n:` comment on the line above.
    pub note: Option<String>,
}

impl Literal {
    /// The innermost bracket.
    pub fn call(&self) -> Option<&Call> {
        self.calls.last()
    }

    /// The name of the innermost bracket (`""` for none).
    pub fn callee(&self) -> &str {
        self.call().and_then(|c| c.callee.as_deref()).unwrap_or_default()
    }
}
