//! What a delete or a cut of the shapes named takes, and what the locks keep ([`deletable`](crate::draw::protect::deletable())).

use super::Passed;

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
}

impl Deletable {
    /// **Every shape that goes, exactly**: the ones named, the ones given up and the ones held. A delete takes these and nothing else, and a cut takes these off the page. Nobody
    /// asks the container module again what they hold: that would take a locked member along.
    pub fn taken(&self) -> Vec<u32> {
        self.named.iter().chain(&self.given_up).chain(&self.held).copied().collect()
    }
}
