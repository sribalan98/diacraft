//! How a shape's frame stands to the page and the box LibreOffice measures its glue points in: the shape's size, its turn and mirrors as the model has them (`Angle`, `FlipX`, `FlipY`), and the box ([`crate::read::Boxed`]), which is what the reader places a `draw:glue-point` with ([`crate::read::Place`]).

use super::Size;
use crate::write::elements::drawn_frame::backward;
use diacraft_doc::Sheet;

/// How a shape's frame stands to the page and the box LibreOffice measures its glue points in: the shape's size, its turn and mirrors as the model has them
/// (`Angle`, `FlipX`, `FlipY`), and the box ([`crate::read::Boxed`]), which is what the reader places a `draw:glue-point` with ([`crate::read::Place`]). LibreOffice places such a point in the
/// page's axes, from the box the shape takes up on the page, so a turned or mirrored shape's point is written there and not at its share of its own frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct GlueFrame {
    pub place: crate::read::Place,
    pub size: (f64, f64),
}

impl GlueFrame {
    /// The frame of `sheet`, whose glue points LibreOffice measures in `boxed`: `None` for a size that is no length above 0.
    pub(crate) fn of(sheet: &Sheet, boxed: crate::read::Boxed) -> Option<GlueFrame> {
        // A side below 0 is drawn at its length.
        let size = backward(sheet).as_ref().map_or_else(|| Size::of(sheet), Size::of);
        let number = |name: &str| sheet.cell(name).and_then(|c| c.value.as_ref()?.number()).filter(|v| v.is_finite());
        let place =
            crate::read::Place { angle: number("Angle").unwrap_or(0.0), flip: (number("FlipX") == Some(1.0), number("FlipY") == Some(1.0)), boxed };
        Some(GlueFrame { place, size: (size.w?, size.h?) })
    }

    /// The frame of a line (`draw:line`) whose page pose is `turn`, whose points LibreOffice measures in the box of its two ends on the page ([`crate::read::Boxed::Line`]): the length of the
    /// line and a height that may be 0. `None` for a line of no length.
    ///
    /// A turn within [`super::super::own::NO_TURN`] of a quarter turn is that quarter turn: the model may hold an angle at nine places, and an upright line must have a box with no width. With the
    /// rounding left in, the box gets a width that small and the point gets a share of it, which says nothing and may have either sign.
    pub(crate) fn of_line(sheet: &Sheet, turn: super::super::own::PageTurn) -> Option<GlueFrame> {
        use std::f64::consts::FRAC_PI_2;
        let number = |name: &str| sheet.cell(name).and_then(|c| c.value.as_ref()?.number()).filter(|v| v.is_finite());
        let quarter = (turn.angle / FRAC_PI_2).round() * FRAC_PI_2;
        let angle = if (turn.angle - quarter).abs() <= super::super::own::NO_TURN { quarter } else { turn.angle };
        let place = crate::read::Place { angle, flip: turn.mirrors(), boxed: crate::read::Boxed::Line };
        Some(GlueFrame { place, size: (Size::of(sheet).w?, number("Height").filter(|h| *h > 0.0).unwrap_or(0.0)) })
    }

    /// [`GlueFrame::of`] for a shape whose page pose is `turn` (the elements are in the page's axes, so a member of a turned or flipped group is placed by its turn and
    /// flips on the page and not by its own cells).
    pub(crate) fn on_page(sheet: &Sheet, turn: super::super::own::PageTurn, boxed: crate::read::Boxed) -> Option<GlueFrame> {
        let mut frame = GlueFrame::of(sheet, boxed)?;
        frame.place.angle = turn.angle;
        frame.place.flip = turn.mirrors();
        Some(frame)
    }

    /// Whether the shape is turned or mirrored in the model, or its box is not its frame's: the points are then written in the page's axes.
    pub(crate) fn turned(&self) -> bool {
        !self.place.is_own()
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/odg/src/write/elements/geometry/glue_frame/tests.rs"]
mod tests;
