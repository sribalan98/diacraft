//! The look of a one-dimensional master.

use super::LineEnd;
use diacraft_doc::{Cell, Value};

use crate::stencil::{number_text, plain};

/// The look of a one-dimensional master.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) struct ConnectorLook {
    pub begin: LineEnd,
    pub end: LineEnd,
    /// The pattern table: 1 solid, 2 dash, 3 dot, 4 dash-dot.
    pub pattern: u8,
    /// The master writes `LinePattern` as `GUARD(n)`, so that no format command changes it (BPMN's flows).
    pub guard_pattern: bool,
    pub route: Route,
    /// The line weight in points, when the master sets one.
    pub weight_pt: Option<f64>,
    /// `CompoundType` (a double line is 1), when the master sets one.
    pub compound: Option<u8>,
}

/// How a connector master is routed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Route {
    /// The page's route style: the master writes none.
    Page,
    /// Straight between its ends (`ShapeRouteStyle` 2, as the Connectors menu's Straight writes it).
    Straight,
    /// Right-angled (`ShapeRouteStyle` 1).
    RightAngle,
}

impl ConnectorLook {
    /// The look the one connector master of before had (the Gane-Sarson Data Flow): no begin end, a solid arrowhead at the end, a solid line, the page's route.
    #[cfg_attr(not(feature = "test-support"), expect(dead_code, reason = "read by the synthetic catalogue of `test-support`"))]
    pub(crate) const DATA_FLOW: ConnectorLook = ConnectorLook::plain(LineEnd::None, LineEnd::Number(4));

    /// A solid line in the page's route with these ends.
    pub(crate) const fn plain(begin: LineEnd, end: LineEnd) -> ConnectorLook {
        ConnectorLook { begin, end, pattern: 1, guard_pattern: false, route: Route::Page, weight_pt: None, compound: None }
    }

    /// The numbers `stencil.list` gives a connector master as `ends: {begin, end, pattern}`: the ends and the pattern its cells resolve to.
    pub(crate) fn numbers(&self) -> (u8, u8, u8) {
        (self.begin.number(), self.end.number(), self.pattern)
    }

    /// The cells the master's shape holds for this look, besides its ends' places.
    ///
    /// `BeginArrow`, `EndArrow` and `FillPattern` are always there, as they were for the one connector master of before. The others are there only when the look says something: a solid
    /// line holds no `LinePattern` (the style's is solid) unless the master guards it.
    pub(crate) fn cells(&self) -> Vec<(&'static str, Cell)> {
        let mut cells = vec![("BeginArrow", self.begin.cell()), ("EndArrow", self.end.cell()), ("FillPattern", plain(0.0))];
        if self.pattern != 1 || self.guard_pattern {
            let n = number_text(f64::from(self.pattern));
            let cell = if self.guard_pattern {
                Cell::with_formula(&format!("GUARD({n})"), Some(diacraft_doc::Value::from_text(&n)))
            } else {
                plain(f64::from(self.pattern))
            };
            cells.push(("LinePattern", cell));
        }
        if let Some(points) = self.weight_pt {
            cells.push(("LineWeight", Cell::constant(Value::from_text(&number_text(points / 72.0))).with_unit("IN")));
        }
        if let Some(compound) = self.compound {
            cells.push(("CompoundType", plain(f64::from(compound))));
        }
        match self.route {
            Route::Page => {}
            Route::Straight => {
                cells.push(("ShapeRouteStyle", plain(2.0)));
                cells.push(("ConLineRouteExt", plain(1.0)));
            }
            Route::RightAngle => {
                cells.push(("ShapeRouteStyle", plain(1.0)));
                cells.push(("ConLineRouteExt", plain(1.0)));
            }
        }
        cells
    }
}
