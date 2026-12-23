//! The namespace bindings in force as a walk goes down a tree: each prefix (`""` for the default) to the URIs bound to it, the innermost last.

use super::{DRAW, STYLE, XLINK};
use crate::ns::OFFICE;
use diacraft_container::xml::El;
use std::collections::HashMap;

/// The namespace bindings in force as a walk goes down a tree: each prefix (`""` for the default) to the URIs bound to it, the innermost last.
#[derive(Default)]
pub(super) struct Scopes {
    bound: HashMap<String, Vec<String>>,
}

impl Scopes {
    /// Declares what `el` binds that matters (see [`is_told_by`]), and gives the prefixes it pushed, for [`Scopes::leave`].
    pub(super) fn enter(&mut self, el: &El) -> Vec<String> {
        let mut pushed = Vec::new();
        for (key, value) in &el.attrs {
            let prefix = if key == "xmlns" { Some("") } else { key.strip_prefix("xmlns:") };
            if let Some(prefix) = prefix
                && (is_told_by(value) || self.bound.contains_key(prefix))
            {
                self.bound.entry(prefix.to_owned()).or_default().push(value.clone());
                pushed.push(prefix.to_owned());
            }
        }
        pushed
    }

    /// Declares every binding of `el`, whatever the namespace (the manifest's walk, which tells a row by the manifest's namespace).
    pub(super) fn enter_all(&mut self, el: &El) {
        for (key, value) in &el.attrs {
            let prefix = if key == "xmlns" { Some("") } else { key.strip_prefix("xmlns:") };
            if let Some(prefix) = prefix {
                self.bound.entry(prefix.to_owned()).or_default().push(value.clone());
            }
        }
    }

    pub(super) fn leave(&mut self, pushed: Vec<String>) {
        for prefix in pushed {
            if let Some(stack) = self.bound.get_mut(&prefix) {
                stack.pop();
            }
        }
    }

    fn uri(&self, prefix: &str) -> &str {
        self.bound.get(prefix).and_then(|stack| stack.last()).map_or("", String::as_str)
    }

    /// The namespace URI (`""` for none) and local name of an element written `name`.
    pub(super) fn element<'n>(&self, name: &'n str) -> (&str, &'n str) {
        match name.split_once(':') {
            Some((prefix, local)) => (self.uri(prefix), local),
            None => (self.uri(""), name),
        }
    }

    /// The same for an attribute: one with no prefix is in no namespace.
    pub(super) fn attribute<'n>(&self, name: &'n str) -> (&str, &'n str) {
        match name.split_once(':') {
            Some((prefix, local)) => (self.uri(prefix), local),
            None => ("", name),
        }
    }
}

/// The namespaces the check tells names by (the office, style, drawing and link ones): a binding of a prefix to any other is of no use to it, and is not kept unless it
/// shadows a binding that is, so that a root of 100,000 declarations costs nothing to enter: the URI is borrowed to ask this, and only a kept binding is copied.
/// A name in another namespace reads as one in none, which no comparison here takes for any of these.
fn is_told_by(uri: &str) -> bool {
    matches!(uri, OFFICE | STYLE | DRAW | XLINK)
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/compare/canon/scopes/tests.rs"]
mod tests;
