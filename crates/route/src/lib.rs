//! Right-angle connector routing: a route round boxes, kept off other connectors, within a work budget.
//!
//! The crate takes boxes, the legs of other connectors, two ends and settings in `f64` (x right, y up), and gives the corners of a route. It uses no ShapeSheet,
//! no DiaCraft type, no thread, no clock and no dependency, and its names say nothing of DiaCraft, so that it can be carved into craft-libs for the other Craft
//! apps: the engine decides which shapes are [`Obstacle`]s and what the cells say. `crates/route/README.md` gives what a route is, the algorithm and its source,
//! and the limits; gives the rules.
//!
//! Every input is hostile: a number is tested before any arithmetic, and every loop charges a [`Work`] before it runs. The same input gives the same route on
//! every machine: lines are sorted and merged by one rule, ties are broken by the order the states were reached, and no hash map's order is in any result.
#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::unimplemented, clippy::todo, clippy::unreachable)]
#![forbid(unsafe_code)]

mod buckets;
mod centre;
mod geom;
mod grid;
mod search;
mod work;

pub use buckets::{MAX_QUERY_VISITS, Obstacle, Obstacles, Query, Wire, Wires, bucket_of};
pub use geom::{DIRS, Dir, DirSet, EPS, MAX_COORD, Point, Rect, turn_cost};
pub use search::{
    MAX_AREA_OBSTACLES, MAX_AREA_WIRES, MAX_EXPANSIONS, MAX_ROUTE_POINTS, MAX_ROUTE_WORK, enters, enters_any, forced_bends, route, state_index,
};
pub use work::{Counts, Step, Work};

/// One end of a connector.
#[derive(Clone, Debug, PartialEq)]
pub struct End {
    /// Where the route starts or finishes: the route's first or last point, exactly.
    pub at: Point,
    /// The ways the route may leave from here: one, or any.
    pub ways: DirSet,
    /// The obstacle this end stands on (the shape it is glued to), whose clearance the stub is let through, when it is one.
    pub stands_on: Option<u32>,
}

/// What to route.
#[derive(Clone, Debug, PartialEq)]
pub struct Request {
    pub begin: End,
    pub end: End,
    /// The obstacles that are none for this request: the shapes whose box holds an end.
    pub exempt: Vec<u32>,
    /// The shapes the two ends are glued to, to tell which wires are related.
    pub glued: [Option<u32>; 2],
}

/// Which wires a route keeps its spacing from (`LineAdjustFrom`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Separate {
    /// From the wires it is not related to.
    Unrelated,
    /// From every wire.
    All,
    /// From none.
    None,
}

/// Which wires a route may lie on (`LineAdjustTo`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Overlap {
    /// On the related ones.
    Related,
    /// On none: it keeps its spacing from every wire.
    Never,
    /// On any.
    Any,
}

/// The settings of a route, in the units of the boxes. The router clamps each: a length or a cost below 0 or not finite is 0, and a length above [`MAX_COORD`] is that.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Settings {
    /// The gap kept from an obstacle: beside upright legs and beside level legs.
    pub clearance: (f64, f64),
    /// The length of the stub of an end, which the clearance does not change: along level legs (an end that leaves to the left or the right) and along upright ones.
    pub stub: (f64, f64),
    /// The gap kept from a wire: beside upright legs and beside level legs.
    pub spacing: (f64, f64),
    /// The cost of a turn.
    pub bend: f64,
    /// The cost of crossing the leg of a wire the route keeps apart from ([`Settings::overlap`]).
    pub cross: f64,
    /// The cost of each unit run closer than the spacing to a wire that is kept apart from.
    pub near: f64,
    /// A flow: a first leg out of the begin against it, where the end lies along it, costs this much more.
    pub lean: Option<(Dir, f64)>,
    pub separate: Separate,
    /// Which wires the route keeps apart from, paying [`Settings::cross`] and [`Settings::near`]: [`Overlap::Never`] every wire, [`Overlap::Any`] none, and
    /// [`Overlap::Related`] every wire that shares no shape with the route's glued ends, unless [`Settings::separate`] is [`Separate::None`].
    pub overlap: Overlap,
    /// How far the first area reaches past the ends and their stubs (one paper inch in the engine).
    pub margin: f64,
}

/// The clearance a route keeps from the obstacles.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Clearance {
    Full,
    Half,
    Quarter,
    None,
}

/// The answer to a request.
#[derive(Clone, Debug, PartialEq)]
pub enum Outcome {
    /// A route: its corners, at most [`MAX_ROUTE_POINTS`], the first the begin and the last the end. `cut` says a query was cut while it was searched, so another route
    /// may be cheaper.
    Routed { points: Vec<Point>, clearance: Clearance, cut: bool },
    /// There is no way: an end is walled in, or the boxes leave none.
    NoWay,
    /// The work (or a cap of an area) ran out first.
    OutOfWork,
    /// The request was refused, in words.
    Refused(&'static str),
}

impl Default for Settings {
    /// The values of a drawing in inches: the clearance and spacing of the root's US sheet and the costs of the engine.
    fn default() -> Settings {
        Settings {
            clearance: (0.125, 0.125),
            stub: (0.125, 0.125),
            spacing: (0.125, 0.125),
            bend: 0.5,
            cross: 0.25,
            near: 1.0,
            lean: None,
            separate: Separate::Unrelated,
            overlap: Overlap::Related,
            margin: 1.0,
        }
    }
}

#[cfg(any(test, feature = "test-support"))]
#[path = "../../../unit-tests/crates/route/test_support.rs"]
pub mod test_support;

#[cfg(kani)]
#[path = "../../../kani-tests/crates/route/src/lib/kani_proofs.rs"]
mod kani_proofs;
