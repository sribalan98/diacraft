//! Splitting a parent's children into items and trailers, and emitting the patched list.

use std::hash::Hash;

use diacraft_container::xml::{El, Node};

use super::{Items, PatchError, PatchFn, put_back};
use crate::sheet::ns::{Scope, Vocabulary};

/// One call of [`super::patch_list_with`]: its arguments and the children split into items and their trailers.
pub(super) struct ListPatch<'a, V: Vocabulary, T, K, E> {
    pub(super) parent: &'a mut El,
    pub(super) sc: &'a Scope<V>,
    pub(super) kind: &'a Items<'a, V, T, K>,
    pub(super) base: &'a [&'a T],
    pub(super) now: &'a [&'a T],
    pub(super) patch: &'a mut PatchFn<'a, V, T, E>,
    pub(super) make: &'a mut dyn FnMut(&T) -> Result<El, E>,
    /// The items, with no scope of theirs: each is entered when it is asked about and when it is patched, so that no item is open while another is.
    pub(super) items: Vec<Option<El>>,
    pub(super) trailers: Vec<Vec<Node>>,
}

impl<'a, V: Vocabulary, T: PartialEq, K: Hash + Eq, E: From<PatchError>> ListPatch<'a, V, T, K, E> {
    /// Splits the children of the parent into the modelled items and the trailers between them, and checks that the items are the ones of the baseline model.
    pub(super) fn split_items(&mut self) -> Result<(), E> {
        let children = std::mem::take(&mut self.parent.children);
        let mut items: Vec<Option<El>> = Vec::new();
        // trailers[k]: the nodes before item k (k = 0), or after item k - 1.
        let mut trailers: Vec<Vec<Node>> = vec![Vec::new()];
        for node in children {
            match node {
                Node::El(child) => {
                    if (self.kind.modelled)(&child, &self.sc.enter(&child)) {
                        items.push(Some(child));
                        trailers.push(Vec::new());
                    } else if let Some(last) = trailers.last_mut() {
                        last.push(Node::El(child));
                    }
                }
                other => {
                    if let Some(last) = trailers.last_mut() {
                        last.push(other);
                    }
                }
            }
        }
        self.items = items;
        self.trailers = trailers;
        if self.items.len() != self.base.len()
            || !self.items.iter().zip(self.base).all(|(item, b)| item.as_ref().is_some_and(|e| (self.kind.is_it)(e, b)))
        {
            // Nothing has been moved or changed: the children go back as they were found.
            self.put_back_on_failure(Vec::new(), Vec::new());
            return Err(PatchError::Mismatch("a part does not hold the items the model was read from").into());
        }
        Ok(())
    }

    /// Emits the items of `now`: matched items are patched in place, new ones are made, and each moves with its trailer.
    pub(super) fn emit_patched(&mut self, matched: &[Option<usize>], used: &[bool]) -> Result<(), E> {
        let n = self.base.len();
        // The chain of an item: the trailer after it, and the trailers after the items taken out right behind it. The start's chain is the same
        // for the nodes before the first item.
        let take_chain = |start: usize, trailers: &mut Vec<Vec<Node>>| -> Vec<Node> {
            let mut chain = trailers.get_mut(start).map(std::mem::take).unwrap_or_default();
            let mut k = start;
            while k < n && !used.get(k).copied().unwrap_or(true) {
                k += 1;
                if let Some(t) = trailers.get_mut(k) {
                    chain.append(t);
                }
            }
            chain
        };
        let mut lead = take_chain(0, &mut self.trailers);
        let mut lead_new: Vec<Node> = Vec::new();
        let mut out: Vec<Node> = Vec::with_capacity(self.now.len() + lead.len());
        let mut started = false;
        let mut pending: Vec<Node> = Vec::new();
        let mut failure: Option<E> = None;
        for (j, item) in self.now.iter().enumerate() {
            match matched.get(j).copied().flatten() {
                Some(i) => {
                    if !started {
                        started = true;
                        let at = (self.kind.first_at)(&lead).min(lead.len());
                        lead.splice(at..at, std::mem::take(&mut lead_new));
                        out.append(&mut lead);
                    }
                    out.append(&mut pending);
                    let (Some(b), Some(slot)) = (self.base.get(i), self.items.get_mut(i)) else {
                        failure = Some(PatchError::Mismatch("an item of the model has no element").into());
                        break;
                    };
                    let Some(mut e) = slot.take() else {
                        failure = Some(PatchError::Mismatch("an item of the model was matched twice").into());
                        break;
                    };
                    if !(std::ptr::eq(*b, *item) || **b == **item) {
                        let esc = self.sc.enter(&e);
                        if let Err(error) = (self.patch)(&mut e, &esc, b, item) {
                            out.push(Node::El(e));
                            failure = Some(error);
                            break;
                        }
                    }
                    out.push(Node::El(e));
                    pending = take_chain(i + 1, &mut self.trailers);
                }
                None => match (self.make)(item) {
                    Ok(made) => {
                        let made = Node::El(made);
                        if started { out.push(made) } else { lead_new.push(made) }
                    }
                    Err(error) => {
                        failure = Some(error);
                        break;
                    }
                },
            }
        }
        if let Some(error) = failure {
            // Every child goes back: what was moved to `out`, the start if it was not moved, the chain waiting to follow an item, and then the
            // items and trailers not reached, in the order they were found. The new items made (`lead_new`) were never in the tree.
            if !started {
                out.append(&mut lead);
            }
            self.put_back_on_failure(out, pending);
            return Err(error);
        }
        if !started {
            let at = (self.kind.first_at)(&lead).min(lead.len());
            lead.splice(at..at, lead_new);
            out.append(&mut lead);
        }
        out.append(&mut pending);
        // Whatever is left belongs to no item that is there: it is kept, last, and not dropped.
        for t in &mut self.trailers {
            out.append(t);
        }
        self.parent.children = out;
        Ok(())
    }

    /// Puts every child back in the parent after a failure: what is in `out` and `pending`, then the items and trailers not reached.
    fn put_back_on_failure(&mut self, mut out: Vec<Node>, pending: Vec<Node>) {
        out.extend(pending);
        put_back(&mut out, &mut self.items, &mut self.trailers);
        self.parent.children = out;
    }
}
