//! The pages or masters of the baseline and of the model, matched by `ID`, and the walk of them that patches their parts.

use crate::write::trees::par::Rewrite;
use crate::write::trees::patch;
use crate::write::{Plan, R, WriteError};

/// The items of one kind, pages or masters, as the baseline has them and as the model has them, matched by `ID`.
pub(super) struct Matched<'r, T> {
    /// The baseline's, in its order.
    pub(super) base: Vec<&'r T>,
    /// The model's, in its order.
    pub(super) now: Vec<&'r T>,
    /// For each of `now`, its place in `base`, when it had one.
    pub(super) places: Vec<Option<usize>>,
    /// For each of `base`, whether one of `now` matched it.
    pub(super) used: Vec<bool>,
    id: fn(&T) -> u32,
}

/// What the walk is told of one item that stays.
pub(super) enum Step<'r> {
    /// Nothing more to do.
    Same,
    /// Its part is patched.
    Patch(Rewrite<'r>),
    /// The index is rewritten.
    Index,
}

impl<'r, T> Matched<'r, T> {
    /// The items of `base` and `now` matched by `id`.
    pub(super) fn by_id(base: impl Iterator<Item = &'r T>, now: impl Iterator<Item = &'r T>, id: fn(&T) -> u32) -> Matched<'r, T> {
        let base: Vec<&'r T> = base.collect();
        let now: Vec<&'r T> = now.collect();
        let (places, used) = patch::match_items(&base, &now, &|item: &T| Some(id(item)));
        Matched { base, now, places, used, id }
    }

    /// Patches the parts of the items that stay, in the model's order: whether a row of the index changed, was added or was taken out, and the `ID` of each item taken out.
    ///
    /// `same_row` says whether two items are one row of the index, and `step` what one item asks for, given its place in the baseline and in the model. The parts to patch are found first and
    /// patched together (on threads when there are some): a refusal of `step` stops the walk and is held until the patches before it are made, since the first error of the items in their
    /// order is the one that is given.
    pub(super) fn patch(
        &self,
        plan: &mut Plan<'_>,
        same_row: fn(&T, &T) -> bool,
        mut step: impl FnMut(&mut Plan<'_>, usize, usize, &'r T, &'r T) -> R<Step<'r>>,
    ) -> R<(bool, Vec<u32>)> {
        let mut index_changed = false;
        let mut jobs: Vec<Rewrite<'r>> = Vec::new();
        let mut refused: Option<WriteError> = None;
        for (j, &new) in self.now.iter().enumerate() {
            let Some(i) = self.places.get(j).copied().flatten() else {
                index_changed = true;
                continue;
            };
            let Some(&old) = self.base.get(i) else { continue };
            index_changed |= !same_row(old, new);
            match step(plan, i, j, old, new) {
                Ok(Step::Same) => {}
                Ok(Step::Patch(job)) => jobs.push(job),
                Ok(Step::Index) => index_changed = true,
                Err(refusal) => {
                    refused = Some(refusal);
                    break;
                }
            }
        }
        plan.rewrite_all(jobs)?;
        if let Some(refusal) = refused {
            return Err(refusal);
        }
        let mut gone = Vec::new();
        for (i, was_used) in self.used.iter().enumerate() {
            if !was_used {
                index_changed = true;
                if let Some(&old) = self.base.get(i) {
                    gone.push((self.id)(old));
                }
            }
        }
        Ok((index_changed, gone))
    }
}
