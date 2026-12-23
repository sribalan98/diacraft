//! What a shape's list makes of it.

use super::LayerColour;

/// What a shape's list makes of it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct Verdict {
    pub drawn: bool,
    pub colour: Option<LayerColour>,
}

impl Verdict {
    pub(crate) const PLAIN: Verdict = Verdict { drawn: true, colour: None };
}
