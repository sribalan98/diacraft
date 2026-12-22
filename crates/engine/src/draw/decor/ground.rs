//! What stands under a background design's shapes.

use super::kit;
use super::shape::{Fill, Ink, Piece};

/// What stands under a background design's shapes.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Ground {
    Paper,
    Mist,
    Linear { from: Ink, to: Ink },
    RadialTopRight { from: Ink, to: Ink },
}

impl Ground {
    /// Whether the ground is plain paper, which a design page over a person's background leaves out.
    pub(super) fn is_plain_paper(self) -> bool {
        matches!(self, Ground::Paper)
    }

    /// Its first ink: the fill of a solid ground, the first colour of a gradient. What Background Color's Use Default gives back.
    pub(super) fn first_ink(self) -> Ink {
        match self {
            Ground::Paper => Ink::Paper,
            Ground::Mist => Ink::Mist,
            Ground::Linear { from, .. } | Ground::RadialTopRight { from, .. } => from,
        }
    }

    pub(super) fn piece(self) -> Piece {
        let fill = match self {
            Ground::Paper => Fill::Solid(Ink::Paper),
            Ground::Mist => Fill::Solid(Ink::Mist),
            Ground::Linear { from, to } => Fill::Gradient { from, to, dir: 0, angle: 0.0 },
            // `FillGradientDir` 6: radial from the top right.
            Ground::RadialTopRight { from, to } => Fill::Gradient { from, to, dir: 6, angle: 0.0 },
        };
        let mut path = kit::rectangle();
        path.stroked = false;
        Piece { frame: kit::page(), paths: vec![path], fill: Some(fill), line: None }
    }
}
