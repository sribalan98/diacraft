//! What the walk that builds one side's canonical form is given: the children of the container, and the matched definitions a reference may name.

use std::collections::{HashMap, VecDeque};

use super::super::{CAttr, FreeNames, QName, Reference, Val};
use super::{Key, Slot, Tok, marker, resolve_attr};

/// What the walk that builds one side's canonical form is given: the children of the container, and the matched definitions a reference may name.
pub(in crate::canon) struct Naming<'a> {
    pub(super) children: VecDeque<Slot<'a>>,
    pub(super) classes: HashMap<Key<'a>, usize>,
    /// The bytes the qualified values of the first pass expanded to ([`super::MAX_QUALIFIED_BYTES`]): the walk goes on from there.
    pub(in crate::canon) qualified: u64,
    /// Whether an element the first pass built breaks a constraint of XML Namespaces 1.0 (the part is then bytes): the walk does not build those children again.
    pub(in crate::canon) breaks: bool,
}

impl<'a> Naming<'a> {
    /// What the attribute `attr` of the element `owner`, with the value `value`, reads as when it is a reference to a matched definition (the first of `refs` that asks for that
    /// attribute on that element decides), or none when it is not one.
    pub(in crate::canon) fn read(&self, refs: &[Reference], owner: QName<'_>, attr: QName<'a>, value: &'a str) -> Option<String> {
        let a = CAttr { name: attr, val: Val::Text(value), quiet: false };
        let tokens = resolve_attr(refs, owner, &a, "", &self.classes)?;
        Some(
            tokens
                .iter()
                .map(|t| match t {
                    Tok::Found(class) => marker(*class),
                    Tok::Raw(text) => (*text).to_owned(),
                })
                .collect::<Vec<String>>()
                .join(" "),
        )
    }

    /// The next child of the container, when `parent` is the container.
    pub(in crate::canon) fn next_child(&mut self, rules: &[FreeNames], parent: QName<'_>) -> Option<Slot<'a>> {
        let rule = rules.first()?;
        if parent.is(&rule.container) { self.children.pop_front() } else { None }
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/container/src/canon/names/naming/tests.rs"]
mod tests;
