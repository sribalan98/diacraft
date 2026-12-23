//! One compound selector (`path.a.b#c[x=y]`).

use diacraft_container::xml::El;

/// One compound selector (`path.a.b#c[x=y]`).
#[derive(Debug, Default)]
pub(super) struct Compound {
    pub(super) tag: Option<String>,
    pub(super) ids: Vec<String>,
    pub(super) classes: Vec<String>,
    pub(super) attrs: Vec<(String, Option<String>)>,
    /// `:root`: only the outermost element.
    pub(super) root: bool,
    /// An interaction state (`:hover`): nothing at rest has it.
    pub(super) never: bool,
}

impl Compound {
    pub(super) fn matches(&self, el: &El, is_root: bool) -> bool {
        !self.never
            && (!self.root || is_root)
            && self.tag.as_deref().is_none_or(|t| el.local() == t)
            && self.ids.iter().all(|id| el.attr("id") == Some(id.as_str()))
            && (self.classes.is_empty() || el.attr("class").is_some_and(|c| self.classes.iter().all(|k| c.split_ascii_whitespace().any(|x| x == k))))
            && self.attrs.iter().all(|(name, value)| el.attr(name).is_some_and(|x| value.as_deref().is_none_or(|v| x == v)))
    }

    /// What one test of this compound against `el` costs: its parts, each a look through the element's attributes or its classes.
    pub(super) fn cost(&self, el: &El) -> u64 {
        let parts = self.classes.len() + self.attrs.len() + self.ids.len();
        let looked = 1 + el.attrs.len() / 16 + el.attr("class").map_or(0, str::len) / 64;
        1 + (parts as u64).saturating_mul(looked as u64)
    }
}
