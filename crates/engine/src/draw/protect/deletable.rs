//! What a delete or a cut of the shapes named takes, and what the locks keep ([`deletable`](crate::draw::protect::deletable())).

use std::collections::HashSet;

use diacraft_doc::Document;

use super::{Lock, Passed, Why, name_of};
use crate::draw::{Problem, layers};

/// What a delete or a cut of the shapes named takes, and what the locks keep ([`deletable`](crate::draw::protect::deletable())).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Deletable {
    /// The shapes named that go, in the order named.
    pub named: Vec<u32>,
    /// The shapes that go that were not named and that a container or a list that stays gave up, with what those hold: one kept by its own `LockDelete`, and
    /// a list that a locked item keeps.
    pub given_up: Vec<u32>,
    /// The shapes that go that were not named because a container or a list that goes holds them, at any depth, with the frames of `frames` and what they hold.
    pub held: Vec<u32>,
    /// The frames that a list of lanes selected takes with it (`frame_along`), also in `held`: a cut copies each with all it holds (`draw::cut_copy`), or
    /// the frame and the phases would be lost.
    pub frames: Vec<u32>,
    /// The shapes passed over: the ones named that the locks keep, and the shapes a container or a list holds that their own locks keep, whether or not anybody named them.
    pub passed: Vec<Passed>,
    /// The shapes to select after the delete or the cut: the one locked list item that stayed when a container round a classifier list went (`select_after`). Empty in every
    /// other case, where nothing is selected after beyond what the person had selected and the locks kept.
    pub select_after: Vec<u32>,
    /// Whether a shape that goes may have a callout: only then is the page asked which callouts stay.
    pub(crate) tied: bool,
}

impl Deletable {
    /// **Every shape that goes, exactly**: the ones named, the ones given up and the ones held. A delete takes these and nothing else, and a cut takes these off the page. Nobody
    /// asks the container module again what they hold: that would take a locked member along.
    pub fn taken(&self) -> Vec<u32> {
        self.named.iter().chain(&self.given_up).chain(&self.held).copied().collect()
    }
}

impl Deletable {
    /// The callouts that stay when the shapes this takes go, locked against deletion as they are, named with the shapes passed over. A move takes them along.
    fn with_staying_callouts(mut self, doc: &Document, page: u32, what: &str) -> Result<Deletable, Problem> {
        if what == "moved" || !self.tied {
            return Ok(self);
        }
        let listed: HashSet<u32> = self.passed.iter().map(|p| p.id).collect();
        for (id, at) in crate::draw::callouts::staying::staying(doc, page, &self.taken())? {
            if !listed.contains(&id) {
                self.passed.push(Passed { id, name: name_of(doc, &at, id), why: Why::Own(Lock::Delete) });
            }
        }
        Ok(self)
    }
}

/// [`deletable()`](crate::draw::protect::deletable()) as a delete or a cut asks it: a shape given up that is on a locked layer refuses in the words
/// (`what`: "deleted", "cut"), as it would for a container deleted that holds it.
pub(crate) fn deletable_for(doc: &Document, page: u32, ids: &[u32], what: &str) -> Result<Deletable, Problem> {
    let split = super::deletable(doc, page, ids)?.with_staying_callouts(doc, page, what)?;
    if !split.given_up.is_empty()
        && let Some((id, layer)) = layers::first_locked(doc, page, &split.given_up)?
    {
        return Err(Problem::bad(layers::follower_words(id, &layer, what)));
    }
    Ok(split)
}
