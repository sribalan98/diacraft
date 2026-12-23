//! What a save says of the flips of a 2-D shape of the file whose frame it writes again (the bullet on flips): for a shape whose flips on the page changed, and for one turned or resized while flipped.

use crate::write::changes::compare::FrameChange;
use crate::write::changes::compare::PointsEdit;
use crate::write::{elements, elements::own::PageTurn};

/// What a save says of the flips of a 2-D shape of the file whose frame it writes again (the bullet on flips): for a shape whose flips on the page
/// changed, and for one turned or resized while flipped.
#[derive(Clone, Debug)]
pub(crate) struct Flip {
    /// The shape's flips on the page now, and those the file had (`FlipX`, `FlipY`; for a member of a group, the product of its own and those round it).
    pub now: (bool, bool),
    pub was: (bool, bool),
    /// The shape's turn on the page now, radians, its flips undone.
    pub turn: f64,
    /// The turn it had in the file (radians, its flips undone), and the size of its frame there (inches).
    pub was_turn: f64,
    pub was_size: (f64, f64),
    /// What the shape of the file kept as children: the solids of a 3-D scene, which its turn is fitted to (`write::elements::shapes::objects::scene_turn`).
    pub scene_children: diacraft_doc::Passthrough,
    /// The frame round the shape: what a read of the file gives is in its axes.
    pub outer: PageTurn,
    /// The turn of the shape's text (`TxtAngle`, degrees), `None` when it is no number.
    pub text_turn: Option<f64>,
    /// The glue points of the model for the frame it has now, every one written again: for a shape written as a custom shape in place of its plain element.
    pub points: Option<PointsEdit>,
    /// The change of the frame of the shape without its flips: what is written of an element that says none of its own (the bullet on flips, item 6).
    pub bare: FrameChange,
}

impl Flip {
    /// Whether the flips on the page are other than the file's.
    pub(crate) fn changed(&self) -> bool {
        self.now != self.was
    }

    /// Which of the two flips on the page, x and y, are other than the file's.
    pub(crate) fn toggled(&self) -> (bool, bool) {
        (self.now.0 != self.was.0, self.now.1 != self.was.1)
    }

    /// Whether the shape is turned now or was turned in the file: a callout or a 3-D scene of the file that is turned has its turn in DiaCraft's data (the bullet on objects written again,
    /// items 5 and 6), and its frame is written upright.
    pub(crate) fn turned(&self) -> bool {
        [self.turn, self.was_turn].iter().any(|t| elements::own::wrap_turn(*t).abs() > 1e-9)
    }
}
