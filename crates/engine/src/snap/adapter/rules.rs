//! The kinds of target a query uses, each with its pull and rank.

use craft_snap as cs;

use super::Strength;
use super::kinds::Kinds;
use super::{
    PRIORITY_ALIGNMENT, PRIORITY_CONNECTION_POINT, PRIORITY_GRID, PRIORITY_GUIDE, PRIORITY_HANDLE, PRIORITY_INTERSECTION, PRIORITY_OUTLINE,
    PRIORITY_RULER, PRIORITY_VERTEX,
};

/// How far another shape's angle pulls a turn by the rotation handle, in screen pixels: fixed, since no page gives a turn a strength and the six
/// sliders are the pulls of lines, places and the dynamic grid (6 pixels at the pointer).
const ROTATION_PULL: u16 = 6;

/// The kinds of target a query uses, each with its pull and rank.
pub(super) struct Rules {
    pub(super) strength: Strength,
    pub(super) kinds: Kinds,
    pub(super) lines_up: bool,
    pub(super) spacing: bool,
    pub(super) size: bool,
    /// A turn matches another shape's angle, and falls to a step.
    pub(super) angle: bool,
    pub(super) step: bool,
    pub(super) guides: bool,
    /// The page has guide points that this query may be pulled to.
    pub(super) guide_points: bool,
    pub(super) margins: bool,
    pub(super) grid: bool,
    pub(super) ruler: bool,
}

impl Rules {
    pub(super) fn table(&self) -> cs::KindTable {
        let mut t = cs::KindTable::default();
        let s = &self.strength;
        // The pulls are whole screen pixels from 0 to 999 (`Strength`), at the zoom of the query (`Reach::Screen`: a target pulls if and only if its distance on the screen is within).
        let rule = |on: bool, px: u16, priority: u8| cs::KindRule { on, reach: cs::Reach::Screen(f64::from(px)), priority, scope: cs::Scope::All };
        let any = |on: bool, priority: u8| cs::KindRule { on, reach: cs::Reach::Any, priority, scope: cs::Scope::All };
        let off = |priority: u8| cs::KindRule { on: false, reach: cs::Reach::Screen(0.0), priority, scope: cs::Scope::All };
        // The kinds that are places keep their pulls whether they are on or not: the window the places are looked for in is as wide as the widest.
        t.set_all_points(rule(false, s.points, PRIORITY_CONNECTION_POINT));
        t.set(cs::Kind::Point(0), rule(self.kinds.connection_points, s.points, PRIORITY_CONNECTION_POINT));
        t.set(cs::Kind::Vertex, rule(self.kinds.vertices, s.points, PRIORITY_VERTEX));
        t.set(cs::Kind::Corner, rule(self.kinds.handles, s.points, PRIORITY_HANDLE));
        t.set(cs::Kind::SideMiddle, rule(self.kinds.handles, s.points, PRIORITY_HANDLE));
        t.set(cs::Kind::Intersection, rule(self.kinds.crossings, s.geometry, PRIORITY_INTERSECTION));
        t.set(cs::Kind::Nearest, rule(self.kinds.outline, s.geometry, PRIORITY_OUTLINE));
        t.set(cs::Kind::Midpoint, rule(false, s.geometry, PRIORITY_OUTLINE));
        // The places are looked for within the widest pull of a kind of place that is on. A guide point is a place of the guides' kind, which is not one of those, so on a
        // page with guide points the tangent kind is on with the guides' pull, and a point pulls from as far as a line guide does. It adds no target of its own: the
        // library gives a tangent only to a query with a base point, and the engine gives none.
        let tangent = if self.guide_points { rule(true, s.guides, PRIORITY_OUTLINE) } else { off(PRIORITY_OUTLINE) };
        t.set(cs::Kind::Tangent, tangent);
        t.set(cs::Kind::Perpendicular, off(PRIORITY_OUTLINE));
        t.set(cs::Kind::Guide, rule(self.guides, s.guides, PRIORITY_GUIDE));
        t.set(cs::Kind::Edge, rule(self.lines_up, s.extensions, PRIORITY_ALIGNMENT));
        t.set(cs::Kind::Centre, rule(self.lines_up, s.extensions, PRIORITY_ALIGNMENT));
        t.set(cs::Kind::Layout, rule(self.margins, s.extensions, PRIORITY_ALIGNMENT));
        t.set(cs::Kind::Spacing, rule(self.spacing, s.extensions, PRIORITY_ALIGNMENT));
        t.set(cs::Kind::Frame, off(PRIORITY_ALIGNMENT));
        t.set_all_lines(off(PRIORITY_ALIGNMENT));
        t.set(
            cs::Kind::Size,
            cs::KindRule { on: self.size, reach: cs::Reach::Screen(f64::from(s.extensions)), priority: PRIORITY_ALIGNMENT, scope: cs::Scope::View },
        );
        // A turn's kinds keep their places whatever the sliders say: no page gives a turn a strength.
        t.set(cs::Kind::Angle, rule(self.angle, ROTATION_PULL, PRIORITY_ALIGNMENT));
        t.set(cs::Kind::AngleStep, any(self.step, PRIORITY_GRID));
        t.set(cs::Kind::Grid, rule(self.grid, s.grid, PRIORITY_GRID));
        t.set(cs::Kind::Ruler, rule(self.ruler, s.ruler, PRIORITY_RULER));
        t
    }
}
