//! The floating ends of a right-angle connector (S-R30 and S-R58), where draw.io has them:
//! draw.io works out the bends of the route first, and each end lies where a level or upright line from the bend next to it meets the outline.
//!
//! * **`orthogonalEdgeStyle` with no waypoints** ([`boxes`]): each end is at a side of its shape, in line with the shape's centre.
//! * **`elbowEdgeStyle`, `sideToSideEdgeStyle` and `topToBottomEdgeStyle`** ([`middle`]): a middle leg and two outer legs, through the first waypoint alone.
//! * **`orthogonalEdgeStyle` with waypoints and `segmentEdgeStyle`** ([`segments`]): legs level and upright by turns through the waypoints.
//! * **`entityRelationEdgeStyle`**: each end at the left or the right side, level with its shape's centre ([`sides`](super::sides)).
//!
//! A connector of no edge style (`noEdgeStyle=1`), an `isometricEdgeStyle` one and a loop are none of these: their ends aim at the centre of the shape.

mod aim;
mod boxes;
mod middle;
mod place;
mod segments;
mod terminal;

use super::Conn;
use crate::style::Key;
use terminal::Terminal;

/// Two places are level or upright with each other when they are this near, in px.
const IN_LINE: f64 = 1.0e-6;

/// How draw.io works out the bends of a right-angle connector.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum RightAngle {
    /// `orthogonalEdgeStyle` with no waypoints.
    Boxes,
    /// `orthogonalEdgeStyle` with waypoints, and `segmentEdgeStyle`.
    Segments,
    /// A middle leg: upright with the outer legs level (side to side), or level (top to bottom). `overruled` when the first waypoint can change which.
    Middle { top_to_bottom: bool, overruled: bool },
    /// `entityRelationEdgeStyle`.
    EntityRelation,
}

impl RightAngle {
    /// The kind of `conn`: `None` for one that is not right-angle, and for a loop. Its style is walked for `noEdgeStyle` only when its edge style is a right-angle one.
    pub(super) fn of(conn: &Conn<'_>) -> Option<RightAngle> {
        let style = conn.style;
        let kind = match style.text(Key::EdgeStyle)? {
            "orthogonalEdgeStyle" if conn.mids.is_empty() => RightAngle::Boxes,
            "orthogonalEdgeStyle" | "segmentEdgeStyle" => RightAngle::Segments,
            "elbowEdgeStyle" => RightAngle::Middle { top_to_bottom: style.text(Key::Elbow) == Some("vertical"), overruled: true },
            "sideToSideEdgeStyle" => RightAngle::Middle { top_to_bottom: false, overruled: false },
            "topToBottomEdgeStyle" => RightAngle::Middle { top_to_bottom: true, overruled: false },
            "entityRelationEdgeStyle" => RightAngle::EntityRelation,
            _ => return None,
        };
        let looped = conn.looped || conn.same_shape();
        (!looped && style.own_value("noEdgeStyle") != Some("1")).then_some(kind)
    }

    /// Whether the connector reads a `portConstraint` side.
    pub(super) fn reads_sides(self) -> bool {
        matches!(self, RightAngle::Boxes | RightAngle::EntityRelation)
    }
}
