//! **A turn and flips as the page shows them**: the flips are the product of the shape's own and of every group's round it, one axis at a time (factors `1` and `-1`), and the turn is what is left once they are undone, in (-pi, pi].

use crate::write::elements::own::frame_number;

use crate::write::elements::own::flips_of;

use diacraft_doc::Sheet;

/// How far a page turn may be from 0 and still be none (radians): a turn that a member and the group round it undo (`a + (-a)`, or the nine places a drawing's copy holds
/// each angle at) is no turn.
pub(crate) const NO_TURN: f64 = 1e-9;

/// **A turn and flips as the page shows them**: the flips are the product of the shape's own and of every group's
/// round it, one axis at a time (factors `1` and `-1`), and the turn is what is left once they are undone, in (-pi, pi].
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct PageTurn {
    pub angle: f64,
    pub flips: (f64, f64),
}

impl PageTurn {
    /// The page's own frame: no turn and no flip.
    pub(crate) const NONE: PageTurn = PageTurn { angle: 0.0, flips: (1.0, 1.0) };

    /// The page pose of a shape whose own sheet is `sheet` in a frame whose page pose is this one: a flip taken past a turn turns it the other way, so the turn is
    /// `a + gx gy theta` and the flips `(gx fx, gy fy)`. `None` for a cell that gives none ([`frame_number`]).
    pub(crate) fn then(self, sheet: &Sheet) -> Option<PageTurn> {
        let (fx, fy) = flips_of(sheet)?;
        let angle = frame_number(sheet, "Angle").filter(|a| a.is_finite())?;
        let handed = self.flips.0 * self.flips.1;
        Some(PageTurn { angle: wrap_turn(self.angle + handed * angle), flips: (self.flips.0 * fx, self.flips.1 * fy) })
    }

    /// Whether the frame is neither turned nor flipped on the page.
    pub(crate) fn is_upright(self) -> bool {
        self.angle.abs() <= NO_TURN && self.flips == (1.0, 1.0)
    }

    /// The flips as the two flags of a markup (`FlipX`, `FlipY`).
    pub(crate) fn mirrors(self) -> (bool, bool) {
        (self.flips.0 == -1.0, self.flips.1 == -1.0)
    }
}

/// An angle brought into (-pi, pi]; one that is there already is the number itself (and no negative zero). **A half turn within [`NO_TURN`] of pi either way is pi**: the nine places a
/// drawing's copy holds a half turn at put it a hair past pi, which would otherwise come back as the half turn written the other way round (-180 degrees for 180).
pub(crate) fn wrap_turn(angle: f64) -> f64 {
    use std::f64::consts::PI;
    if (angle.abs() - PI).abs() <= NO_TURN {
        return PI;
    }
    if angle > -PI && angle <= PI {
        return if angle == 0.0 { 0.0 } else { angle };
    }
    let r = angle.rem_euclid(2.0 * PI);
    if r > PI { r - 2.0 * PI } else { r }
}
