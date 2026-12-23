//! Where a property's value comes from: what is declared, else the presentation attribute.

use std::collections::HashMap;

use diacraft_container::xml::El;

/// Where a property's value comes from: what is declared, else the presentation attribute.
pub(in crate::read) struct Props<'a, 'd> {
    pub el: &'a El,
    pub declared: &'d HashMap<&'d str, &'d str>,
}

impl Props<'_, '_> {
    /// The value of the property, but not the keyword `inherit` and not an empty one.
    pub(super) fn get(&self, name: &str) -> Option<&str> {
        let value = self.declared.get(name).copied().or_else(|| self.el.attr(name))?;
        let value = value.trim();
        (!value.is_empty() && value != "inherit").then_some(value)
    }

    /// Whether a style sheet or the `style` attribute declares it, to a value other than `none`.
    pub(super) fn declares(&self, name: &str) -> bool {
        self.declared.get(name).is_some_and(|v| !v.trim().eq_ignore_ascii_case("none"))
    }

    /// Whether the value that applies is the keyword `inherit`.
    pub(super) fn inherits(&self, name: &str) -> bool {
        self.declared.get(name).copied().or_else(|| self.el.attr(name)).is_some_and(|v| v.trim() == "inherit")
    }
}
