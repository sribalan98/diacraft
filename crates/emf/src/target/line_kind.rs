//! How the GDI records draw a line.

use diacraft_color::Rgba;
use diacraft_render::Paint;
use kurbo::{Cap, Join, Stroke};

use crate::target::Dashing;

/// How the GDI records draw a line.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum LineKind {
    /// An opaque solid colour, no dashes, round caps and a round join: its LOGPEN.
    Pen(Rgba),
    /// Any other opaque line of one colour: its filled outline in one polygon record.
    Outline(Rgba),
    /// A see-through or gradient line: the area it covers, filled.
    Area,
}

impl LineKind {
    pub(super) fn of(stroke: &Stroke, paint: &Paint, dashing: &Dashing) -> LineKind {
        match paint {
            Paint::Solid(c) if c.a == 255 => {
                let round = stroke.start_cap == Cap::Round && stroke.end_cap == Cap::Round && stroke.join == Join::Round;
                if round && matches!(dashing, Dashing::Solid) { LineKind::Pen(*c) } else { LineKind::Outline(*c) }
            }
            _ => LineKind::Area,
        }
    }
}
