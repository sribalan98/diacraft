//! The attributes of one element, resolved, with a mark on each the reader took.

use crate::read::values::names::Attr;
use crate::read::values::names::Ns;
use std::collections::HashMap;

/// The attributes of one element, resolved, with a mark on each the reader took.
pub(crate) struct Attrs<'t> {
    pub(super) items: Vec<Attr<'t>>,
    pub(super) used: Vec<bool>,
    pub(super) map: Option<HashMap<(Ns, &'t str), usize>>,
}

impl<'t> Attrs<'t> {
    fn position(&self, ns: Ns, local: &str) -> Option<usize> {
        match &self.map {
            Some(map) => map.get(&(ns, local)).copied(),
            None => self.items.iter().position(|a| a.ns == ns && a.local == local),
        }
    }

    /// The value of the attribute `local` in `ns`, the first if the element has two, marked as taken.
    pub(crate) fn take(&mut self, ns: Ns, local: &str) -> Option<&'t str> {
        let at = self.position(ns, local)?;
        if let Some(used) = self.used.get_mut(at) {
            *used = true;
        }
        self.items.get(at).map(|a| a.value)
    }

    /// The value of the attribute `local` in `ns`, not marked.
    pub(crate) fn peek(&self, ns: Ns, local: &str) -> Option<&'t str> {
        self.position(ns, local).and_then(|at| self.items.get(at)).map(|a| a.value)
    }

    /// How many attributes, declarations left out.
    pub(crate) fn len(&self) -> usize {
        self.items.len()
    }

    /// Every attribute, in the order written.
    pub(crate) fn iter(&self) -> impl Iterator<Item = &Attr<'t>> {
        self.items.iter()
    }

    /// The attributes the reader did not take, in the order written.
    pub(crate) fn untaken(&self) -> impl Iterator<Item = &Attr<'t>> {
        self.items.iter().zip(&self.used).filter(|(_, used)| !**used).map(|(a, _)| a)
    }
}
