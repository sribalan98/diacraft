//! What a classifier's own cells say of its layout.

use super::Lens;
use super::length;
use super::way::Way;

/// What a classifier's own cells say of its layout. Lengths are drawing units; a cell that holds no finite number of its kind reads as none.
#[derive(Clone, Copy, Debug)]
pub(super) struct Rules {
    pub(super) way: Way,
    /// `User.msvSDListAlignment`: 0 against the left or top side, 1 centred, 2 against the right or bottom.
    pub(super) alignment: f64,
    pub(super) spacing: f64,
    pub(super) margin: f64,
    /// `User.HdrHgt`; `None` where the list has none.
    pub(super) header: Option<f64>,
}

impl Rules {
    pub(super) fn read(lens: &Lens<'_>, list: u32) -> Rules {
        Rules {
            way: Way::of(lens.user_number(list, "msvSDListDirection")),
            alignment: match lens.user_number(list, "msvSDListAlignment") {
                Some(n) if n == 1.0 || n == 2.0 => n,
                _ => 0.0,
            },
            spacing: length(lens.user_number(list, "msvSDListSpacing")),
            margin: length(lens.user_number(list, "msvSDContainerMargin")),
            header: lens.user_number(list, "HdrHgt").filter(|v| v.is_finite()).map(|v| v.max(0.0)),
        }
    }
}
