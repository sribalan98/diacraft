//! A fill of a scheme.

use diacraft_doc::{FillEntry, FillToRect, GradientKind, ThemeStop};

use super::super::kit::gradient_of;
use super::Tone;

/// A fill of a scheme.
#[derive(Clone, Copy)]
pub(super) enum Paint {
    Solid(Tone),
    /// A linear gradient at this angle, in degrees.
    Linear(f64, Stops),
    /// A circular path gradient with this focus rectangle.
    Radial(FillToRect, Stops),
}

/// The stops of a gradient: each a place (0 to 1) and a colour.
type Stops = &'static [(f64, Tone)];

impl Paint {
    pub(super) fn entry(self) -> FillEntry {
        let stops = |s: Stops| s.iter().map(|&(pos, tone)| ThemeStop { pos, colour: tone.colour() }).collect();
        match self {
            Paint::Solid(tone) => FillEntry::Solid(tone.colour()),
            Paint::Linear(degrees, s) => gradient_of(stops(s), GradientKind::Linear { degrees }),
            Paint::Radial(focus, s) => gradient_of(stops(s), GradientKind::Circle { focus: Some(focus) }),
        }
    }
}
