//! The route of a connector (S-R28): **approximate**, and through every waypoint exactly, but for an elbow
//! connector with waypoints, whose route is draw.io's own bends ([`ends`](super::ends)), and an entity-relation one, whose waypoints draw.io never reads.
//!
//! draw.io stores a connector's waypoints and not the route its `edgeStyle` computes from them, and its routers are not documented.
//!
//! * **No `edgeStyle`** (or `none`, or a name no style has): straight segments through the waypoints in order.
//! * **A right-angle style** ([`is_right_angle`]): the points joined two by two by a level leg and an upright one. The side a fixed end is on says which comes
//!   first, else the turn after the leg before ("horizontal first when the preceding segment was vertical"), else level, or upright with `elbow=vertical`
//!   ([`lead_of`]). With no waypoint, the same rules make the provisional route that the engine replaces by its own.
//! * **`curved=1`**: the cubic, a `MoveTo` and one `NURBSTo` of degree 3.
//! * **`loopEdgeStyle`, and a connector whose two ends are one shape**: out of the shape's right side by [`LOOP_OUT`] px, along it and back in.

use diacraft_doc::{Cell, Row, Value};
use diacraft_geom::cubic::{control_points, knots};

use crate::error::DrawioError;
use crate::model::passes::kit::Forms;
use crate::read::geom::Pt;
use crate::style::{Key, Style};

/// Two numbers are one when they are this near, in px.
const SAME: f64 = 1.0e-6;

/// How far a loop reaches out of the shape's side, in px.
pub(in crate::model) const LOOP_OUT: f64 = 20.0;

/// A leg's direction on the page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::model) enum Axis {
    /// Level: along x.
    Level,
    /// Upright: along y.
    Upright,
}

/// What kind of route a connector's style asks for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::model) enum Kind {
    /// Straight segments through the waypoints.
    Straight,
    /// Level and upright legs.
    RightAngle,
    /// A cubic spline over the control points gives the straight route or the right-angle one.
    Curved { right_angle: bool },
    /// A loop out of the shape's right side.
    Loop,
}

/// A point in the connector's own frame, in inches.
type Local = (f64, f64);

impl Axis {
    fn other(self) -> Axis {
        match self {
            Axis::Level => Axis::Upright,
            Axis::Upright => Axis::Level,
        }
    }
}

/// The `edgeStyle` names that route with right angles (S-R28).
fn is_right_angle(name: &str) -> bool {
    matches!(
        name,
        "orthogonalEdgeStyle"
            | "segmentEdgeStyle"
            | "elbowEdgeStyle"
            | "entityRelationEdgeStyle"
            | "isometricEdgeStyle"
            | "sideToSideEdgeStyle"
            | "topToBottomEdgeStyle"
    )
}

/// Whether draw.io draws no line for a connector of `style` from a shape to itself (`same_shape`) with no waypoint. With `orthogonalLoop=1` and a fixed end it keeps the connector's own
/// edge style in place of the loop, and with `orthogonalEdgeStyle` or none, and the source alone fixed, the floating end lies on the fixed point.
pub(in crate::model) fn draws_nothing(style: &Style, same_shape: bool, waypoints: usize) -> bool {
    let fixed = |x, y| style.num(x).is_some() && style.num(y).is_some();
    same_shape
        && waypoints == 0
        && style.own_value("orthogonalLoop") == Some("1")
        && matches!(style.text(Key::EdgeStyle), None | Some("none" | "orthogonalEdgeStyle"))
        && fixed(Key::ExitX, Key::ExitY)
        && !fixed(Key::EntryX, Key::EntryY)
}

/// The kind of route of a connector of `style`: a loop for `loopEdgeStyle`, and for a connector whose ends are one shape (`same_shape`) that has no waypoint (a person's own route round
/// it is kept); else by `edgeStyle` and `curved`.
pub(in crate::model) fn kind_of(style: &Style, same_shape: bool, waypoints: usize) -> Kind {
    let name = style.text(Key::EdgeStyle);
    if draws_nothing(style, same_shape, waypoints) {
        return Kind::Straight;
    }
    if name == Some("loopEdgeStyle") || (same_shape && waypoints == 0) {
        return Kind::Loop;
    }
    let right_angle = name.is_some_and(is_right_angle);
    match (style.flag(Key::Curved), right_angle) {
        (true, ra) => Kind::Curved { right_angle: ra },
        (false, true) => Kind::RightAngle,
        (false, false) => Kind::Straight,
    }
}

/// Whether draw.io reads the waypoints of a connector of `style`: never those of an entity-relation one.
pub(in crate::model) fn reads_waypoints(style: &Style) -> bool {
    style.text(Key::EdgeStyle) != Some("entityRelationEdgeStyle")
}

/// Whether the engine routes the connector at import: a right-angle route, or a curve over one, with no waypoint.
pub(in crate::model) fn is_routed_by_engine(kind: Kind, waypoints: usize) -> bool {
    waypoints == 0 && matches!(kind, Kind::RightAngle | Kind::Curved { right_angle: true })
}

/// The axis a pair that bends begins along: the way out of a fixed source when it is the first pair, else the way into a fixed target (the last leg is along `arrive`, so the first is
/// the other) when it is the last, else the turn after the leg before it, else level (or upright with `elbow=vertical`).
fn lead_of(first: bool, last: bool, depart: Option<Axis>, arrive: Option<Axis>, before: Option<Axis>, upright_first: bool) -> Axis {
    let by_rule = if first && depart.is_some() {
        depart
    } else if last && arrive.is_some() {
        arrive.map(Axis::other)
    } else {
        before.map(Axis::other)
    };
    by_rule.unwrap_or(if upright_first { Axis::Upright } else { Axis::Level })
}

/// The route through `points` (the begin, the waypoints and the end) by right angles: see the module's rules. `depart` is the axis the first leg must start along when the source is
/// fixed on a side, `arrive` the axis the last leg must end along when the target is, and `upright_first` is `elbow=vertical`.
pub(in crate::model) fn right_angle(points: &[Pt], depart: Option<Axis>, arrive: Option<Axis>, upright_first: bool) -> Vec<Pt> {
    let mut out = Vec::with_capacity(points.len().saturating_mul(2));
    let Some(first) = points.first() else { return out };
    out.push(*first);
    let pairs = points.len().saturating_sub(1);
    let mut before: Option<Axis> = None;
    for i in 0..pairs {
        let (Some(a), Some(b)) = (points.get(i), points.get(i + 1)) else { break };
        let level = (a.y - b.y).abs() < SAME;
        let upright = (a.x - b.x).abs() < SAME;
        match (level, upright) {
            (true, true) => {}
            (true, false) => before = Some(Axis::Level),
            (false, true) => before = Some(Axis::Upright),
            (false, false) => {
                let lead = lead_of(i == 0, i + 1 == pairs, depart, arrive, before, upright_first);
                out.push(match lead {
                    Axis::Level => Pt { x: b.x, y: a.y },
                    Axis::Upright => Pt { x: a.x, y: b.y },
                });
                before = Some(lead.other());
            }
        }
        out.push(*b);
    }
    out
}

/// The loop from `begin` to `end`: out to the right of both by [`LOOP_OUT`] px, along, and back.
pub(in crate::model) fn loop_route(begin: Pt, end: Pt) -> Vec<Pt> {
    let x = begin.x.max(end.x) + LOOP_OUT;
    vec![begin, Pt { x, y: begin.y }, Pt { x, y: end.y }, end]
}

/// A route of points in the connector's own frame (inches), as the rows of its `Geometry` section, numbered from 1. `Straight` and `RightAngle` routes are a `MoveTo` and a `LineTo` for
/// each point after the first; a curve is the cubic, a `MoveTo` and one `NURBSTo` of degree 3; a route that gives fewer than three control points is a line either way.
/// `follow_width` makes the last row's `X` the formula `Width*1`, as a route set by hand has it, so that its end stays on the connector's end when the ends move.
pub(in crate::model) fn rows(
    forms: &mut Forms<'_>,
    local: &[Local],
    curved: bool,
    follow_width: bool,
) -> Result<Vec<std::sync::Arc<diacraft_doc::Row>>, DrawioError> {
    if curved {
        let control = control_points(local);
        return if control.len() >= 3 { spline_rows(forms, &control, follow_width) } else { line_rows(forms, &control, follow_width) };
    }
    line_rows(forms, local, follow_width)
}

/// The rows of a straight route, numbered from 1: a `MoveTo` and a `LineTo` for each point after the first.
fn line_rows(forms: &mut Forms<'_>, points: &[Local], follow_width: bool) -> Result<Vec<std::sync::Arc<diacraft_doc::Row>>, DrawioError> {
    let mut out = Vec::with_capacity(points.len());
    let last = points.len().saturating_sub(1);
    for (i, p) in points.iter().enumerate() {
        let ix = u32::try_from(i + 1).unwrap_or(u32::MAX);
        let x = if follow_width && i == last && i > 0 { forms.length("Width*1", p.0)? } else { Cell::inches(p.0) };
        out.push(Row::indexed(ix, Some(if i == 0 { "MoveTo" } else { "LineTo" }), vec![("X", x), ("Y", Cell::inches(p.1))]));
    }
    Ok(out)
}

/// The rows of a cubic spline along `control`, numbered from 1: a `MoveTo` to the first control point and one `NURBSTo` of degree 3 to the last, with the control points between
/// in its constructor.
fn spline_rows(forms: &mut Forms<'_>, control: &[Local], follow_width: bool) -> Result<Vec<std::sync::Arc<diacraft_doc::Row>>, DrawioError> {
    let mut out = Vec::with_capacity(2);
    let (Some(first), Some(to)) = (control.first(), control.last()) else { return Ok(out) };
    out.push(Row::indexed(1, Some("MoveTo"), vec![("X", Cell::inches(first.0)), ("Y", Cell::inches(first.1))]));
    let knots = knots(control);
    let knot = |place: usize| knots.get(place).copied().unwrap_or(0.0);
    let n = control.len();
    let mut text = format!("NURBS({},3,1,1", Value::number9(knot(n)).text());
    for (place, p) in control.iter().enumerate().skip(1).take(n.saturating_sub(2)) {
        text.push_str(&format!(",{},{},{},1", Value::number9(p.0).text(), Value::number9(p.1).text(), Value::number9(knot(place)).text()));
    }
    text.push(')');
    let e = diacraft_doc::Cell::constant(diacraft_doc::Value::from_text(&text)).with_unit("NURBS");
    let x = if follow_width { forms.length("Width*1", to.0)? } else { Cell::inches(to.0) };
    out.push(Row::indexed(
        2,
        Some("NURBSTo"),
        vec![
            ("X", x),
            ("Y", Cell::inches(to.1)),
            ("A", Cell::number(knot(n.saturating_sub(1)))),
            ("B", Cell::number(1.0)),
            ("C", Cell::number(knot(0))),
            ("D", Cell::number(1.0)),
            ("E", e),
        ],
    ));
    Ok(out)
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/mxfile/src/model/connectors/route/tests.rs"]
mod tests;
