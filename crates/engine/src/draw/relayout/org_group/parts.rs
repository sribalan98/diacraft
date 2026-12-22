//! The parts of a position: the shapes of its tree read in pre-order (each shape, then its members in their list's order), each with its part.

use super::MAX_MEMBERS;
use super::Member;
use super::Part;

/// The parts of a position: the shapes of its tree read in pre-order (each shape, then its members in their list's order), each with its part. A
/// single-form position has none.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Parts {
    /// The shapes read, in pre-order: a member deleted from its master (`Del`) is left out, with what it holds.
    pub members: Vec<Member>,
    /// How many direct members the group holds, those past [`MAX_MEMBERS`] counted.
    pub count: usize,
    /// Whether the tree holds more shapes than [`MAX_PART_SHAPES`](crate::draw::relayout::org_group::MAX_PART_SHAPES), or shapes deeper than [`MAX_PART_DEPTH`](crate::draw::relayout::org_group::MAX_PART_DEPTH) levels: those are drawing only.
    pub beyond: bool,
}

impl Parts {
    /// The member that is `part`: the one for `frame`, `name` and `title`, the first for `look`.
    pub fn of(&self, part: Part) -> Option<&Member> {
        self.members.iter().find(|m| m.part == part)
    }

    /// The picture frame, if the position has one.
    pub fn frame(&self) -> Option<&Member> {
        self.of(Part::Frame)
    }

    /// The member whose text is the name (Compact).
    pub fn name(&self) -> Option<&Member> {
        self.of(Part::Name)
    }

    /// The member whose text is the title (Compact).
    pub fn title(&self) -> Option<&Member> {
        self.of(Part::Title)
    }

    /// The members that are `look`s, in list order.
    pub fn looks(&self) -> impl Iterator<Item = &Member> {
        self.members.iter().filter(|m| m.part == Part::Look)
    }

    /// Whether the group holds more direct members than [`MAX_MEMBERS`], more shapes than [`MAX_PART_SHAPES`](crate::draw::relayout::org_group::MAX_PART_SHAPES) or shapes deeper than [`MAX_PART_DEPTH`](crate::draw::relayout::org_group::MAX_PART_DEPTH) levels: a style
    /// change refuses such a position.
    pub fn is_capped(&self) -> bool {
        self.count > MAX_MEMBERS || self.beyond
    }

    /// The direct members read.
    pub fn direct(&self) -> impl Iterator<Item = &Member> {
        self.members.iter().filter(|m| m.depth == 1)
    }
}
