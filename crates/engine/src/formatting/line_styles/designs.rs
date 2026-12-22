//! The geometry of DiaCraft's 30 line ends, rebuilt in Rust from the recipes of the three 0.2.6 connector line-end boards. The designs are DiaCraft's
//! own; their provenance, and the widths a recipe leaves out, are in `docs/design/decorative-sets/0.2.6/implementation.md`, "Connector line ends and
//! dash styles".
//!
//! **Units.** Nominal logical pixels beside a shaft of **2 pixels** (the recipes' own units): at Medium size a line of weight `w` draws one pixel as
//! `w / 2`, so a recipe's 24 pixel arrow is 12 weights long. The **origin is the end
//! point of the connector**; `x` runs along the connector toward it (so a design lies at `x <= 0`, and a stroked part's outer edge stops at 0) and
//! `y` is up, the shaft along `y = 0`. A design is turned to point out of the line at the end it is on, so the begin shows it rotated half a turn.

mod cap;

pub use cap::Cap;

use crate::stencil::master_name;
use Paint::{Line, Rust, Teal};
use Shape::{Circle, Line as Run, Path, Polygon};

/// The 30 designs in board order.
pub const END_DESIGNS: [EndDesign; 30] = [
    // markers-01, R1 C1: a narrow filled isosceles triangle, 24 long and 12 high.
    design("reed-spear", "markers-01", "R1 C1", 101, &[filled(Teal, &[Polygon(&[(0.0, 0.0), (-24.0, 6.0), (-24.0, -6.0)])])]),
    // R1 C2: a broad filled triangle in ink, span 22 and length 14.
    design("silt-delta", "markers-01", "R1 C2", 102, &[filled(Line, &[Polygon(&[(0.0, 0.0), (-14.0, 11.0), (-14.0, -11.0)])])]),
    // R1 C3: an open two-wing chevron, two 16 px arms at 40 degrees from the shaft, 3 px.
    design(
        "gull-fork",
        "markers-01",
        "R1 C3",
        103,
        &[
            stub(&[Run(&[(-13.757, 0.0), (-1.5, 0.0)])]),
            stroked(Teal, 3.0, Cap::Round, &[Run(&[(-13.757, 10.285), (-1.5, 0.0), (-13.757, -10.285)])]),
        ],
    ),
    // R1 C4: a concave dart, 22 long with a 6 px notch in its tail; the height (18) is read from the board.
    design(
        "barbed-tern",
        "markers-01",
        "R1 C4",
        104,
        &[stub(&[Run(&[(-22.0, 0.0), (-16.0, 0.0)])]), filled(Teal, &[Polygon(&[(0.0, 0.0), (-22.0, 9.0), (-16.0, 0.0), (-22.0, -9.0)])])],
    ),
    // R2 C1: a solid rhombus, 26 long and 14 high.
    design("mica-seed", "markers-01", "R2 C1", 105, &[filled(Teal, &[Polygon(&[(0.0, 0.0), (-13.0, 7.0), (-26.0, 0.0), (-13.0, -7.0)])])]),
    // R2 C2: an open ink rhombus, 22 by 15, 2 px, centre open.
    design(
        "kelp-eye",
        "markers-01",
        "R2 C2",
        106,
        &[stroked(Line, 2.0, Cap::Round, &[Polygon(&[(-1.0, 0.0), (-12.0, 7.5), (-23.0, 0.0), (-12.0, -7.5)])])],
    ),
    // R2 C3: a disk of radius 8.
    design("salt-pearl", "markers-01", "R2 C3", 107, &[filled(Teal, &[Circle { x: -8.0, y: 0.0, r: 8.0 }])]),
    // R2 C4: a ring of outer radius 9 with a 3 px stroke.
    design("tide-halo", "markers-01", "R2 C4", 108, &[stroked(Teal, 3.0, Cap::Round, &[Circle { x: -9.0, y: 0.0, r: 7.5 }])]),
    // R3 C1: a 16 by 16 square.
    design("folio-stop", "markers-01", "R3 C1", 109, &[filled(Teal, &[Polygon(&[(0.0, 8.0), (-16.0, 8.0), (-16.0, -8.0), (0.0, -8.0)])])]),
    // R3 C2: an outlined 17 px square (outer size), ink contour 2 px, open centre.
    design(
        "reed-window",
        "markers-01",
        "R3 C2",
        110,
        &[stroked(Line, 2.0, Cap::Square, &[Polygon(&[(-1.0, 7.5), (-16.0, 7.5), (-16.0, -7.5), (-1.0, -7.5)])])],
    ),
    // R3 C3: two parallel caps, 14 high at the tip and 20 high behind it, 6 px between; their 4 px thickness is read from the board.
    design(
        "pier-gate",
        "markers-01",
        "R3 C3",
        111,
        &[filled(
            Teal,
            &[
                Polygon(&[(0.0, 7.0), (-4.0, 7.0), (-4.0, -7.0), (0.0, -7.0)]),
                Polygon(&[(-10.0, 10.0), (-14.0, 10.0), (-14.0, -10.0), (-10.0, -10.0)]),
            ],
        )],
    ),
    // R3 C4: three open prongs from one junction at -28, 0 and +28 degrees, 2.5 px; their 24 px length is DiaCraft's choice.
    design(
        "firth-crowfoot",
        "markers-01",
        "R3 C4",
        112,
        &[stroked(
            Teal,
            2.5,
            Cap::Round,
            &[Run(&[(-25.25, 0.0), (-4.059, 11.267)]), Run(&[(-25.25, 0.0), (-1.25, 0.0)]), Run(&[(-25.25, 0.0), (-4.059, -11.267)])],
        )],
    ),
    // markers-02, R1 C1: one rear-swept upper barb from the shaft tip, 18 px at 33 degrees; its 3 px width is read from the board.
    design(
        "quill-barb",
        "markers-02",
        "R1 C1",
        113,
        &[stub(&[Run(&[(-16.596, 0.0), (-1.5, 0.0)])]), stroked(Teal, 3.0, Cap::Round, &[Run(&[(-1.5, 0.0), (-16.596, 9.8035)])])],
    ),
    // R1 C2: an ink right triangle below the shaft, 19 long and 9 deep, its base along the shaft.
    design(
        "low-skeg",
        "markers-02",
        "R1 C2",
        114,
        &[stub(&[Run(&[(-19.0, 0.0), (-1.0, 0.0)])]), filled(Line, &[Polygon(&[(0.0, 0.0), (-19.0, 0.0), (0.0, -9.0)])])],
    ),
    // R1 C3: two successive open ink chevrons, 12 long, 16 high, 7 px apart; the 2 px width is the shaft's.
    design(
        "needle-twin",
        "markers-02",
        "R1 C3",
        115,
        &[
            stroked(Line, 2.0, Cap::Round, &[Run(&[(-13.0, 8.0), (-1.0, 0.0), (-13.0, -8.0)]), Run(&[(-20.0, 8.0), (-8.0, 0.0), (-20.0, -8.0)])]),
            stub(&[Run(&[(-20.0, 0.0), (-8.0, 0.0)])]),
        ],
    ),
    // R2 C1: a circle of radius 7, a 5 px gap, then an ink crossbar 16 high at the tip.
    design(
        "mooring-pin",
        "markers-02",
        "R2 C1",
        116,
        &[filled(Teal, &[Circle { x: -14.0, y: 0.0, r: 7.0 }]), filled(Line, &[Polygon(&[(0.0, 8.0), (-2.0, 8.0), (-2.0, -8.0), (0.0, -8.0)])])],
    ),
    // R2 C2: two diagonal 2.5 px ink strokes of 18 px crossing at their middle.
    design(
        "xylem-cross",
        "markers-02",
        "R2 C2",
        117,
        &[
            stroked(Line, 2.5, Cap::Round, &[Run(&[(-13.978, -6.364), (-1.25, 6.364)]), Run(&[(-13.978, 6.364), (-1.25, -6.364)])]),
            stub(&[Run(&[(-13.978, 0.0), (-7.614, 0.0)])]),
        ],
    ),
    // R2 C3: one flat perpendicular bar, 3 wide and 24 high, at the tip.
    design("anchor-tee", "markers-02", "R2 C3", 118, &[filled(Teal, &[Polygon(&[(0.0, 12.0), (-3.0, 12.0), (-3.0, -12.0), (0.0, -12.0)])])]),
    // R3 C1: an open ink right semicircle of radius 10, 2 px, with a centre dot; the dot's radius (3) is read from the board.
    design(
        "shell-crescent",
        "markers-02",
        "R3 C1",
        119,
        &[
            stroked(Line, 2.0, Cap::Round, &[Path(&[Step::Move(-11.0, 10.0), Step::Arc { via: (-1.0, 0.0), to: (-11.0, -10.0) }])]),
            filled(Teal, &[Circle { x: -11.0, y: 0.0, r: 3.0 }]),
        ],
    ),
    // R3 C2: a J-shaped hook curving back above the shaft, radius 7, 2.5 px.
    design(
        "slip-hook",
        "markers-02",
        "R3 C2",
        120,
        &[stroked(
            Teal,
            2.5,
            Cap::Round,
            &[Path(&[Step::Move(-14.25, 0.0), Step::Line(-8.25, 0.0), Step::Arc { via: (-1.25, 7.0), to: (-8.25, 14.0) }, Step::Line(-12.25, 14.0)])],
        )],
    ),
    // R3 C3: two disks of radii 8 (at the tip) and 4, 3 px apart.
    design("lentil-pair", "markers-02", "R3 C3", 121, &[filled(Teal, &[Circle { x: -8.0, y: 0.0, r: 8.0 }, Circle { x: -23.0, y: 0.0, r: 4.0 }])]),
    // markers-03, R1 C1: an open squared U socket, 16 high and 13 deep (outer), 2.5 px, mouth to the right.
    design(
        "cove-socket",
        "markers-03",
        "R1 C1",
        122,
        &[stroked(Teal, 2.5, Cap::Square, &[Run(&[(-1.25, 6.75), (-11.75, 6.75), (-11.75, -6.75), (-1.25, -6.75)])])],
    ),
    // R1 C2: three narrow filled leaves from one junction at -30, 0 and +30 degrees, 24 long and 6 wide at their ends (read from the board).
    design(
        "bracken-fan",
        "markers-03",
        "R1 C2",
        123,
        &[filled(
            Teal,
            &[
                Polygon(&[(-24.0, 0.0), (-4.715, 14.598), (-1.715, 9.402)]),
                Polygon(&[(-24.0, 0.0), (0.0, 3.0), (0.0, -3.0)]),
                Polygon(&[(-24.0, 0.0), (-1.715, -9.402), (-4.715, -14.598)]),
            ],
        )],
    ),
    // R1 C3: a regular ink hexagon of radius 10, 2 px, with a disk of radius 4 in its centre.
    design(
        "salt-lantern",
        "markers-03",
        "R1 C3",
        124,
        &[
            stroked(Line, 2.0, Cap::Round, &[Polygon(&[(-1.0, 0.0), (-6.0, 8.66), (-16.0, 8.66), (-21.0, 0.0), (-16.0, -8.66), (-6.0, -8.66)])]),
            filled(Teal, &[Circle { x: -11.0, y: 0.0, r: 4.0 }]),
        ],
    ),
    // R2 C1: a solid three-step wedge, 22 long and 16 high with a straight lower edge; the shaft meets the low step's middle.
    design(
        "stair-beak",
        "markers-03",
        "R2 C1",
        125,
        &[filled(
            Teal,
            &[Polygon(&[
                (0.0, -2.667),
                (0.0, 13.333),
                (-7.333, 13.333),
                (-7.333, 8.0),
                (-14.667, 8.0),
                (-14.667, 2.667),
                (-22.0, 2.667),
                (-22.0, -2.667),
            ])],
        )],
    ),
    // R2 C2: two small open diamonds tip to tip, each 14 by 10, 2 px.
    design(
        "twill-knot",
        "markers-03",
        "R2 C2",
        126,
        &[stroked(
            Teal,
            2.0,
            Cap::Round,
            &[Polygon(&[(-1.0, 0.0), (-8.0, 5.0), (-15.0, 0.0), (-8.0, -5.0)]), Polygon(&[(-15.0, 0.0), (-22.0, 5.0), (-29.0, 0.0), (-22.0, -5.0)])],
        )],
    ),
    // R2 C3: an ink endbar 16 high (3 wide) with a short outward diagonal arm at its top and its bottom, 2 px.
    design(
        "harbor-cleat",
        "markers-03",
        "R2 C3",
        127,
        &[
            filled(Line, &[Polygon(&[(-6.0, 8.0), (-9.0, 8.0), (-9.0, -8.0), (-6.0, -8.0)])]),
            stroked(Line, 2.0, Cap::Round, &[Run(&[(-7.0, 8.0), (-1.0, 14.0)]), Run(&[(-7.0, -8.0), (-1.0, -14.0)])]),
        ],
    ),
    // R3 C1: two concentric rings of radii 9 and 5, 1.5 px.
    design(
        "pebble-nest",
        "markers-03",
        "R3 C1",
        128,
        &[stroked(Teal, 1.5, Cap::Round, &[Circle { x: -9.75, y: 0.0, r: 9.0 }, Circle { x: -9.75, y: 0.0, r: 5.0 }])],
    ),
    // R3 C2: a filled quarter disk of radius 15 with a straight bottom edge, the shaft meeting its straight left edge (the board places the lower edge 5 below the shaft).
    design(
        "furled-sail",
        "markers-03",
        "R3 C2",
        129,
        &[filled(
            Teal,
            &[Path(&[
                Step::Move(-15.0, -5.0),
                Step::Line(-15.0, 10.0),
                Step::Arc { via: (-4.393, 5.607), to: (0.0, -5.0) },
                Step::Line(-15.0, -5.0),
            ])],
        )],
    ),
    // R3 C3: a deep open V, 22 long and 18 high, with a rust disk of radius 3 at its point; the 3 px width is read from the board.
    design(
        "cutwater-tip",
        "markers-03",
        "R3 C3",
        130,
        &[
            stub(&[Run(&[(-22.0, 0.0), (-3.0, 0.0)])]),
            stroked(Teal, 3.0, Cap::Round, &[Run(&[(-22.0, 9.0), (-3.0, 0.0), (-22.0, -9.0)])]),
            filled(Rust, &[Circle { x: -3.0, y: 0.0, r: 3.0 }]),
        ],
    ),
];

/// What a part of a design is painted in. Every paint takes the line's transparency.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Paint {
    /// The connector's own colour (the recipes' ink).
    Line,
    /// DiaCraft's teal, `#007A8C`.
    Teal,
    /// DiaCraft's rust, `#AE6549`.
    Rust,
}

/// A step of a path: where the pen goes next.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Step {
    /// Lifts the pen to a point.
    Move(f64, f64),
    /// A straight line to a point.
    Line(f64, f64),
    /// An arc of a circle to `to` through `via`.
    Arc {
        /// A point the arc passes through.
        via: (f64, f64),
        /// Where it ends.
        to: (f64, f64),
    },
}

/// A piece of a part.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Shape {
    /// A closed polygon. A filled polygon that is not convex starts at a point every other point is seen from (the picker fills it as a fan from there).
    Polygon(&'static [(f64, f64)]),
    /// An open run of straight lines.
    Line(&'static [(f64, f64)]),
    /// A circle.
    Circle {
        /// Centre along the connector.
        x: f64,
        /// Centre across it.
        y: f64,
        /// Radius.
        r: f64,
    },
    /// A path of lines and arcs.
    Path(&'static [Step]),
}

/// A part of a design: the shapes of one paint, filled or stroked at one width. A recipe's "paper centre" is no fill: what lies behind shows through,
/// which on a page is the paper, and the shaft stops at the back of the design. A width a recipe leaves out is DiaCraft's choice, noted on the
/// design.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Part {
    /// What it is painted in.
    pub paint: Paint,
    /// `None` for a filled part; the stroke's width in nominal pixels and its cap for a stroked one.
    pub stroke: Option<(f64, Cap)>,
    /// What it draws.
    pub shapes: &'static [Shape],
}

/// One of DiaCraft's line ends.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EndDesign {
    /// The stable id: what `shape.format`'s `begin_marker` and `end_marker` take and what a master holds. Never reused and never renamed.
    pub id: &'static str,
    /// The name the picker shows, and the master's: read from the stencil's name table by `id` (`stencil/model/names.rs`), where alone it is written.
    pub name: &'static str,
    /// The recipe board the design was rebuilt from (`markers-01` to `markers-03`).
    pub board: &'static str,
    /// The cell of the board (`R1 C1` is the first row's first).
    pub position: &'static str,
    /// The ordinal of the design's master GUID (series 22, beside the filled diamond's ordinal 1): fixed, and never reused.
    pub(crate) ordinal: u16,
    /// What it draws, in the order the parts are drawn (a later part lies over an earlier one).
    pub parts: &'static [Part],
}

impl Paint {
    /// The word the list gives the paint.
    #[must_use]
    pub fn word(self) -> &'static str {
        match self {
            Paint::Line => "line",
            Paint::Teal => "teal",
            Paint::Rust => "rust",
        }
    }

    /// The recipe colour of an accent paint; `None` for the line's own.
    #[must_use]
    pub fn rgb(self) -> Option<(u8, u8, u8)> {
        match self {
            Paint::Line => None,
            Paint::Teal => Some((0x00, 0x7a, 0x8c)),
            Paint::Rust => Some((0xae, 0x65, 0x49)),
        }
    }
}

const fn filled(paint: Paint, shapes: &'static [Shape]) -> Part {
    Part { paint, stroke: None, shapes }
}

const fn stroked(paint: Paint, width: f64, cap: Cap, shapes: &'static [Shape]) -> Part {
    Part { paint, stroke: Some((width, cap)), shapes }
}

/// A piece of the shaft, in the line's paint at the shaft's width, flat at both ends: part of a design whose figure the shaft would otherwise not
/// reach. Another program trims the line at the back of an end's drawing, so a design that stands on the shaft carries that piece itself
/// and looks the same everywhere.
const fn stub(shapes: &'static [Shape]) -> Part {
    stroked(Paint::Line, 2.0, Cap::Butt, shapes)
}

const fn design(id: &'static str, board: &'static str, position: &'static str, ordinal: u16, parts: &'static [Part]) -> EndDesign {
    EndDesign { id, name: master_name(id), board, position, ordinal, parts }
}

/// The design of the id `id`, exactly (ids are lower case).
#[must_use]
pub fn end_design(id: &str) -> Option<&'static EndDesign> {
    END_DESIGNS.iter().find(|d| d.id == id)
}
