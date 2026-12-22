//! How a part's words stand and look.

use super::{INK, LINK, MUTED, PAPER};

/// How a part's words stand and look.
#[derive(Clone, Copy, Debug)]
pub(in crate::stencil) struct Style {
    /// `HorzAlign`: 0 left, 1 centred, 2 right.
    pub align: u8,
    /// `VerticalAlign`: 0 top, 1 middle, 2 bottom.
    pub valign: u8,
    /// The colour of the words, a formula.
    pub colour: &'static str,
    pub bold: bool,
    pub underline: bool,
}

impl Style {
    pub(in crate::stencil) const TEXT: Style = Style { align: 1, valign: 1, colour: INK, bold: false, underline: false };
    pub(in crate::stencil) const LEFT: Style = Style { align: 0, ..Style::TEXT };
    pub(in crate::stencil) const RIGHT: Style = Style { align: 2, ..Style::TEXT };
    pub(in crate::stencil) const HINT: Style = Style { align: 0, colour: MUTED, ..Style::TEXT };
    pub(in crate::stencil) const BOLD: Style = Style { bold: true, ..Style::TEXT };
    pub(in crate::stencil) const BOLD_LEFT: Style = Style { bold: true, align: 0, ..Style::TEXT };
    pub(in crate::stencil) const LINK: Style = Style { colour: LINK, underline: true, ..Style::TEXT };
    pub(in crate::stencil) const WHITE: Style = Style { colour: PAPER, ..Style::TEXT };
}
