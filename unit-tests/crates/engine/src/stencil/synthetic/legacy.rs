//! **Test-only legacy shapes**: the first batch's twelve Basic masters as they were before Basic Shapes' observed figures took their ids, four connection points at the middles
//! of the sides (top, left, bottom, right) on most, the style's own line, no handle and no menu. A test whose subject is an operation on such a known box (a route, glue, a doubling of points,
//! a save of a shape a file says in full) opts in to them by their own ids, `legacy.<old id>`; every session and the shipped catalogue still resolve `rectangle`, `ellipse` and the others to
//! the measured masters, whose tests hold the measured values. The first batch's eight Decorative Shapes are held the same way, in a stencil of their own, for the historical stock a page
//! budget was set by, and the first batch's Comm-link (`legacy.comm-link`), the polyline figure the `.odg` writer's tests are written for. Compiled only with the `test-support`
//! feature, as all of [`super`] is.

mod decorative;

/// The first batch's UML, database and data flow masters as they were before the spec's figures took their ids (`legacy.<old id>`).
mod notation {
    pub(super) mod chen;
    pub(super) mod crows_foot;
    pub(super) mod gane_sarson;
    pub(super) mod uml_class;
    pub(super) mod uml_sequence;
    pub(super) mod uml_usecase;
}

mod network;

use std::cell::Cell;

use super::{Installed, hold, leak};
use crate::stencil::catalogue::Catalogue;
use crate::stencil::dress::More;
use crate::stencil::family::FAMILIES;
use crate::stencil::kit::SIDES;
use crate::stencil::{MasterSpec, Outline, Point, StencilSpec, pt, shipped_stencils, tree};

/// The id of the stencil that holds them.
pub const STENCIL: &str = "legacy-shapes";

/// The id of the stencil that holds the first batch's Decorative Shapes.
pub const DECORATIVE: &str = "legacy-decorative";

/// The id of the stencil that holds the first batch's Comm-link (`network.comm-link` has the spec's length and rows).
pub const NETWORK: &str = "legacy-network";

/// The series of their identities, which no shipped family and no other fixture takes.
const SERIES: u16 = 900;

const PENTAGON: [(f64, f64); 5] = [(0.5, 1.0), (0.0, 0.618), (0.191, 0.0), (0.809, 0.0), (1.0, 0.618)];
/// The corner cut of a regular octagon in a square: 1 / (2 + sqrt 2).
const CUT: f64 = 0.2929;

const SQUARE: Outline = Outline::Polygon(&[(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0)]);

static MASTERS: [MasterSpec; 12] = [
    shape(1, "legacy.rectangle", "Legacy Rectangle", (1.5, 1.0), SQUARE, &SIDES),
    shape(2, "legacy.square", "Legacy Square", (1.0, 1.0), SQUARE, &SIDES),
    shape(3, "legacy.ellipse", "Legacy Ellipse", (1.5, 1.0), Outline::Ellipse, &SIDES),
    shape(4, "legacy.circle", "Legacy Circle", (1.0, 1.0), Outline::Ellipse, &SIDES),
    shape(
        5,
        "legacy.triangle",
        "Legacy Triangle",
        (1.0, 1.0),
        Outline::Polygon(&[(0.0, 0.0), (1.0, 0.0), (0.5, 1.0)]),
        &[pt(0.5, 1.0, 0.0, 1.0), pt(0.25, 0.5, -1.0, 0.0), pt(0.5, 0.0, 0.0, -1.0), pt(0.75, 0.5, 1.0, 0.0)],
    ),
    shape(
        6,
        "legacy.right_triangle",
        "Legacy Right Triangle",
        (1.0, 1.0),
        Outline::Polygon(&[(0.0, 0.0), (1.0, 0.0), (0.0, 1.0)]),
        &[pt(0.0, 1.0, 0.0, 1.0), pt(0.0, 0.5, -1.0, 0.0), pt(0.5, 0.0, 0.0, -1.0), pt(0.5, 0.5, 1.0, 0.0)],
    ),
    shape(7, "legacy.diamond", "Legacy Diamond", (1.5, 1.0), Outline::Polygon(&[(0.5, 0.0), (1.0, 0.5), (0.5, 1.0), (0.0, 0.5)]), &SIDES),
    shape(
        8,
        "legacy.pentagon",
        "Legacy Pentagon",
        (1.2, 1.14),
        Outline::Polygon(&PENTAGON),
        &[pt(0.5, 1.0, 0.0, 1.0), pt(0.0, 0.618, -1.0, 0.0), pt(0.5, 0.0, 0.0, -1.0), pt(1.0, 0.618, 1.0, 0.0)],
    ),
    shape(
        9,
        "legacy.hexagon",
        "Legacy Hexagon",
        (1.4, 1.2),
        Outline::Polygon(&[(0.25, 0.0), (0.75, 0.0), (1.0, 0.5), (0.75, 1.0), (0.25, 1.0), (0.0, 0.5)]),
        &SIDES,
    ),
    shape(
        10,
        "legacy.octagon",
        "Legacy Octagon",
        (1.2, 1.2),
        Outline::Polygon(&[(CUT, 0.0), (1.0 - CUT, 0.0), (1.0, CUT), (1.0, 1.0 - CUT), (1.0 - CUT, 1.0), (CUT, 1.0), (0.0, 1.0 - CUT), (0.0, CUT)]),
        &SIDES,
    ),
    shape(
        11,
        "legacy.parallelogram",
        "Legacy Parallelogram",
        (1.5, 1.0),
        Outline::Polygon(&[(0.25, 0.0), (1.0, 0.0), (0.75, 1.0), (0.0, 1.0)]),
        &[pt(0.375, 1.0, 0.0, 1.0), pt(0.125, 0.5, -1.0, 0.0), pt(0.625, 0.0, 0.0, -1.0), pt(0.875, 0.5, 1.0, 0.0)],
    ),
    shape(
        12,
        "legacy.trapezoid",
        "Legacy Trapezoid",
        (1.5, 1.0),
        Outline::Polygon(&[(0.0, 0.0), (1.0, 0.0), (0.8, 1.0), (0.2, 1.0)]),
        &[pt(0.5, 1.0, 0.0, 1.0), pt(0.1, 0.5, -1.0, 0.0), pt(0.5, 0.0, 0.0, -1.0), pt(0.9, 0.5, 1.0, 0.0)],
    ),
];

/// The stencils of the first batch's UML, database and data flow masters as they were before the spec's figures took their ids, each its own (their names repeat across them).
const NOTATION: [(&str, &[MasterSpec]); 6] = [
    ("legacy-uml-class", &notation::uml_class::MASTERS),
    ("legacy-uml-usecase", &notation::uml_usecase::MASTERS),
    ("legacy-uml-sequence", &notation::uml_sequence::MASTERS),
    ("legacy-crows-foot", &notation::crows_foot::MASTERS),
    ("legacy-gane-sarson", &notation::gane_sarson::MASTERS),
    ("legacy-chen", &notation::chen::MASTERS),
];

const fn shape(at: u16, id: &'static str, name: &'static str, (width, height): (f64, f64), outline: Outline, points: &'static [Point]) -> MasterSpec {
    MasterSpec { identity: (SERIES, at), more: &More::PLACEABLE, id, name, width, height, outline, points }
}

/// The shipped stencils followed by the stencil of the legacy shapes. Leaks what it makes, once on a thread.
fn build() -> &'static Catalogue {
    let mut all: Vec<StencilSpec> = shipped_stencils().to_vec();
    all.push(StencilSpec::closed(STENCIL, leak("Legacy Test Shapes".to_owned()), &tree::GENERAL, &MASTERS));
    all.push(StencilSpec::closed(DECORATIVE, leak("Legacy Decorative Test Shapes".to_owned()), &tree::GENERAL, &decorative::MASTERS));
    for (id, masters) in NOTATION {
        all.push(StencilSpec::closed(id, leak(format!("Legacy Test Shapes ({id})")), &tree::SOFTWARE, masters));
    }
    all.push(StencilSpec::closed(NETWORK, leak("Legacy Network Test Shapes".to_owned()), &tree::NETWORK, &network::MASTERS));
    Box::leak(Box::new(Catalogue::with_families(Box::leak(all.into_boxed_slice()), FAMILIES)))
}

/// For as long as it lives, the engine of the calling thread also reads the legacy shapes. A drop made while it lives leaves a drawing that holds its master, which needs it no more.
#[must_use]
pub fn install() -> Installed {
    thread_local! {
        static BUILT: Cell<Option<&'static Catalogue>> = const { Cell::new(None) };
    }
    hold(&BUILT, build)
}

/// The legacy master of the id `id`, for a test that drops a master itself; `None` for an id no legacy master has.
#[must_use]
pub fn master(id: &str) -> Option<&'static MasterSpec> {
    MASTERS
        .iter()
        .chain(&decorative::MASTERS)
        .chain(NOTATION.iter().flat_map(|(_, masters)| masters.iter()))
        .chain(&network::MASTERS)
        .find(|m| m.id == id)
}
