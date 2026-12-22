//! The namespaces of a file's XML: which of them an element is in, whatever prefix the file gives it.
//!
//! Every prefix has its own stack of the declarations in scope, so a look-up is one step however many there are, and the declarations themselves are capped, for an element and for the file.

mod space;
mod survey;

use std::collections::HashMap;

use diacraft_container::xml::El;

pub(crate) use space::Space;
pub(crate) use survey::Survey;

/// The declarations in scope where a walk of the tree stands.
#[derive(Default)]
pub(crate) struct Names<'a> {
    /// What each prefix stands for, the innermost declaration last. The empty prefix is the default namespace.
    bound: HashMap<&'a str, Vec<&'a str>>,
    /// How many steps the look-ups and the declarations took.
    pub(crate) steps: u64,
}

impl<'a> Names<'a> {
    /// Takes the declarations of `el` into scope, until [`Names::leave`]. → how many it holds.
    pub(crate) fn enter(&mut self, el: &'a El) -> usize {
        let mut count = 0_usize;
        for (name, uri) in &el.attrs {
            if let Some(prefix) = declared(name) {
                self.bound.entry(prefix).or_default().push(uri);
                count = count.saturating_add(1);
            }
        }
        self.steps = self.steps.saturating_add(u64::try_from(count).unwrap_or(u64::MAX));
        count
    }

    /// Takes the declarations of `el` out of scope again.
    pub(crate) fn leave(&mut self, el: &'a El) {
        for prefix in el.attrs.iter().filter_map(|(name, _)| declared(name)) {
            if let Some(stack) = self.bound.get_mut(prefix) {
                stack.pop();
            }
        }
    }

    /// The namespace `prefix` stands for here.
    pub(crate) fn binding(&mut self, prefix: &str) -> Option<&'a str> {
        self.steps = self.steps.saturating_add(1);
        self.bound.get(prefix)?.last().copied()
    }

    /// The namespace of the element `el`, whose own declarations are in scope.
    pub(crate) fn space(&mut self, el: &El) -> Space {
        self.binding(el.prefix()).map_or(Space::Foreign, Space::of)
    }
}

/// The prefix an attribute declares, when it is a declaration.
fn declared(attribute: &str) -> Option<&str> {
    if attribute == "xmlns" { Some("") } else { attribute.strip_prefix("xmlns:") }
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/bpmn/src/names/tests.rs"]
mod tests;
