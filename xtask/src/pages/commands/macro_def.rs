//! A macro that a command table writes part of its text with.

/// The one rule of a `macro_rules!` macro. `params` is `None` for a shape this tool cannot expand: more than one rule, or a fragment other than `literal`.
#[derive(Debug)]
pub(super) struct MacroDef {
    pub(super) params: Option<Vec<String>>,
    pub(super) body: String,
}
