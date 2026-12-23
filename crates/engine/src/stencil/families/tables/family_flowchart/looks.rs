//! The looks of the one-dimensional masters of the core Flowchart families: line ends, pattern and route.

use crate::stencil::{ConnectorLook, LineEnd, Route};

/// A line with no ends, in the page's route: a figure drawn along its own line.
pub(in crate::stencil) const PLAIN: ConnectorLook = ConnectorLook::plain(LineEnd::None, LineEnd::None);

/// IDEF0's arrow: right-angled, a solid arrowhead at its end, 0.24 pt.
pub(super) const IDEF0: ConnectorLook = ConnectorLook {
    begin: LineEnd::None,
    end: LineEnd::Number(4),
    pattern: 1,
    guard_pattern: false,
    route: Route::RightAngle,
    weight_pt: Some(0.24),
    compound: None,
};

pub(in crate::stencil) const LINE: ConnectorLook = directed(0, 4);
pub(in crate::stencil) const LINE_DOUBLE: ConnectorLook = directed(4, 4);

/// Dotted Line: round dots (M13, pattern 23), no ends.
pub(in crate::stencil) const DOTTED: ConnectorLook = ConnectorLook {
    begin: LineEnd::None,
    end: LineEnd::None,
    pattern: 23,
    guard_pattern: false,
    route: Route::Page,
    weight_pt: None,
    compound: None,
};

/// A poly-line with a solid arrowhead at its end (Multi-Arrow).
pub(in crate::stencil) const ARROWED: ConnectorLook = ConnectorLook::plain(LineEnd::None, LineEnd::Number(4));

/// A solid arrowhead where `User.Direction` points (1 to the right, 2 to the left, 3 both ways): a line arrow's ends.
const fn directed(begin: u8, end: u8) -> ConnectorLook {
    ConnectorLook::plain(
        LineEnd::Formula { formula: "IF(User.Direction=1,0,4)", value: begin },
        LineEnd::Formula { formula: "IF(User.Direction=2,0,4)", value: end },
    )
}
