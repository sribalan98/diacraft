//! The Embellishments (`embellishments`, GUID series 40): the 41 ornaments of the four boards of `docs/design/decorative-sets/0.2.6/embellishments/`,
//! rebuilt in code from the manifest's written recipes (`docs/design/decorative-sets/0.2.6/implementation.md`, "Embellishments"). They are DiaCraft's
//! own designs: no picture is in the program, nothing is traced from another product, and the family is not the theme's embellishment level of
//! Design, Variants. The rules are.
//!
//! A figure is written in the units of its own frame ([`Frame`]: `x` to the right and `y` up), and every coordinate becomes a share of `Width` or
//! `Height` and an arc an `EllipticalArcTo` whose ratio is a formula of the box, so a resize carries every point. An ornament of one
//! fill and one line is one shape, and one of more looks a group whose members each paint one look. No shape holds more than eight
//! `Geometry` sections, as many as the window reads of a shape for its tile and the pointer.

mod board_four;
mod board_three;
mod composition;
mod frames;
mod ink;
mod mapping;
mod strip;

use ink::Ink;
pub(in crate::stencil) use mapping::{FAMILY, QUICK};

use std::sync::Arc;

use diacraft_doc::Shape;

use crate::stencil::group_master::{MemberFrame, MemberSpec};
use crate::stencil::{Co, Flag, MasterSpec, More, Outline, OwnedPath, Point, Seg, TextBox, fh, fw, length, plain, pt, put};

/// A member whose middle is at (`cx`, `cy`) of the group's box and which is `w` by `h` of it.
macro_rules! placed {
    ($cx:literal, $cy:literal, $w:literal, $h:literal) => {
        Placed {
            left: $cx - $w / 2.0,
            bottom: $cy - $h / 2.0,
            across: $w,
            up: $h,
            frame: MemberFrame::Formulas {
                pin_x: concat!("Sheet.5!Width*", $cx),
                pin_y: concat!("Sheet.5!Height*", $cy),
                width: concat!("Sheet.5!Width*", $w),
                height: concat!("Sheet.5!Height*", $h),
            },
        }
    };
}

// Keep the catalogue and its per-ordinal paints in the same board order.
macro_rules! catalogue {
    ([$($original:expr,)*], [$($addition:path,)*]) => {
        static ARTWORK: [MasterSpec;41]=[$($original,)* $($addition.master,)*];
        pub(in crate::stencil) static MASTERS: [MasterSpec; 41] = [$(mapping::descriptor($original),)* $(mapping::descriptor($addition.master),)*];
        static ADDITIONS: &[Recipe] = &[$($addition,)*];
    }
}

catalogue!(
    [
        master(1, "embellishments.tide-spandrel", TIDE.compact(), single(tide_spandrel), &TIDE_POINTS),
        master(2, "embellishments.salt-stitch", SALT.divider(), grouped(&SALT_MEMBERS), &SALT_POINTS),
        master(3, "embellishments.reed-rosette", REED.compact(), grouped(&REED_MEMBERS), &REED_POINTS),
        master(4, "embellishments.ink-weir", WEIR.divider(), single(ink_weir), &WEIR_POINTS),
        master(5, "embellishments.tern-flights", TERN.compact(), single(tern_flights), &TERN_POINTS),
        master(6, "embellishments.pebble-stop", PEBBLE.divider(), single(pebble_stop), &TIPS),
        master(7, "embellishments.kelp-frond", KELP.compact(), grouped(&KELP_MEMBERS), &KELP_POINTS),
        master(8, "embellishments.folio-seal", FOLIO.compact(), grouped(&FOLIO_MEMBERS), &TIPS),
        master(9, "embellishments.quay-knuckle", QUAY.compact(), single(quay_knuckle), &QUAY_POINTS),
        master(10, "embellishments.cairn-divider", CAIRN.compact(), single(cairn_divider), &CAIRN_POINTS),
        master(11, "embellishments.shell-fan", SHELL.compact(), single(shell_fan), &SHELL_POINTS),
        master(12, "embellishments.ledger-sprout", LEDGER.compact(), single(ledger_sprout), &LEDGER_POINTS),
        master(13, "embellishments.drift-knot", DRIFT.compact(), single(drift_knot), &DRIFT_POINTS),
        master(14, "embellishments.copper-wake", COPPER.divider(), grouped(&COPPER_MEMBERS), &COPPER_POINTS),
        master(15, "embellishments.paper-burr", BURR.compact(), grouped(&BURR_MEMBERS), &TIPS),
        master(16, "embellishments.reef-compass", REEF.compact(), grouped(&REEF_MEMBERS), &TIPS),
        master(17, "embellishments.firth-hook", FIRTH.compact(), grouped(&FIRTH_MEMBERS), &FIRTH_POINTS),
        master(18, "embellishments.silt-chain", SILT.divider(), single(silt_chain), &TIPS),
    ],
    [
        board_three::NACRE_CLASP,
        board_three::LEDGE_ARCADE,
        board_three::SCREE_CASCADE,
        board_three::FOLIO_WICK,
        board_three::SHALE_HOURGLASS,
        board_three::RUSH_WEAVE,
        board_three::COVE_TRANSIT,
        board_three::POLDER_LADDER,
        board_three::FLINT_SUTURE,
        board_three::QUILL_COMMA,
        board_three::PEBBLE_SILL,
        board_three::REED_SHUTTLE,
        board_four::RILL_MEANDER,
        board_four::MARSH_POD,
        board_four::INK_COMB,
        board_four::DUNE_KEYSTONE,
        board_four::VELLUM_TURN,
        board_four::LICHEN_MOSAIC,
        board_four::SHOAL_BUOY,
        board_four::CAIRN_APERTURE,
        board_four::WREN_TRACKS,
        board_four::HARBOR_SPOOL,
        board_four::FROST_PANES,
    ]
);

/// The series of the stencil's masters in their GUIDs (`MasterSpec::guid`, `D1AC0028-...`). The series below it are free for the stencils of the catalogue's batches.
pub(in crate::stencil) const SERIES: u16 = 40;

/// One unit of the manifest's glyph window, in inches.
const UNIT: f64 = 1.0 / 48.0;

/// A member that covers the whole group.
const WHOLE: Placed = placed!(0.5, 0.5, 1.0, 1.0);

// ---- the eighteen, in the boards' reading order ------------------------------------------------------------------------------------------------

// Board 1, row 1.

const TIDE: Frame = Frame::new(100.0, 100.0);

const SALT: Frame = Frame::new(388.0, 32.0);
const SALT_STITCHES: Placed = placed!(0.5, 0.5, 0.525773196, 1.0);

const REED: Frame = Frame::new(160.0, 180.0);
const REED_CORE: Placed = placed!(0.5, 0.5, 0.2625, 0.233333333);

// Board 1, row 2.

const WEIR: Frame = Frame::new(387.0, 105.0);

const TERN: Frame = Frame::new(179.5, 172.0);

const PEBBLE: Frame = Frame::new(387.0, 70.6);

// Board 1, row 3.

const KELP: Frame = Frame::new(201.0, 176.0);
const KELP_STEM: Placed = placed!(0.492537313, 0.5, 0.502487562, 1.0);
const KELP_LEAVES: Placed = placed!(0.5, 0.514204545, 1.0, 0.840909091);

const FOLIO: Frame = Frame::new(173.0, 173.0);
const FOLIO_CENTRE: Placed = placed!(0.5, 0.5, 0.757225434, 0.757225434);

const QUAY: Frame = Frame::new(206.0, 179.3);

// Board 2, row 1.

const CAIRN: Frame = Frame::new(241.0, 178.0);

const SHELL: Frame = Frame::new(314.6, 178.6);

const LEDGER: Frame = Frame::new(125.0, 179.0);

// Board 2, row 2.

const DRIFT: Frame = Frame::new(176.0, 176.0);

const COPPER: Frame = Frame::new(383.4, 79.6);
const COPPER_BASE: Placed = placed!(0.5, 0.5, 0.175795514, 1.0);

const BURR: Frame = Frame::new(1.0, 1.0);
const BURR_DISK: Placed = placed!(0.5, 0.5, 0.444, 0.444);

// Board 2, row 3.

const REEF: Frame = Frame::new(188.0, 178.0);
const REEF_CENTRE: Placed = placed!(0.5, 0.5, 0.14893617, 0.157303371);
const REEF_TICKS: Placed = placed!(0.5, 0.5, 0.510638298, 0.539325843);

const FIRTH: Frame = Frame::new(322.6, 178.6);
const FIRTH_DOT: Placed = placed!(0.494730316, 0.182530795, 0.104153751, 0.188129899);

const SILT: Frame = Frame::new(387.0, 66.6);

static SALT_MEMBERS: [MemberSpec; 2] = [member("Rules", WHOLE, salt_rules), member("Stitches", SALT_STITCHES, salt_stitches)];
static REED_MEMBERS: [MemberSpec; 2] = [member("Petals", WHOLE, reed_petals), member("Core", REED_CORE, reed_core)];
static KELP_MEMBERS: [MemberSpec; 2] = [member("Stem", KELP_STEM, kelp_stem), member("Leaves", KELP_LEAVES, kelp_leaves)];
static FOLIO_MEMBERS: [MemberSpec; 2] = [member("Rings", WHOLE, folio_rings), member("Centre", FOLIO_CENTRE, folio_centre)];
static COPPER_MEMBERS: [MemberSpec; 2] = [member("Waves", WHOLE, copper_waves), member("Baseline", COPPER_BASE, copper_baseline)];
static BURR_MEMBERS: [MemberSpec; 2] = [member("Star", WHOLE, paper_burr_star), member("Disk", BURR_DISK, paper_burr_disk)];

static REEF_MEMBERS: [MemberSpec; 3] =
    [member("Points", WHOLE, reef_points), member("Centre", REEF_CENTRE, reef_centre), member("Ticks", REEF_TICKS, reef_ticks)];

static FIRTH_MEMBERS: [MemberSpec; 2] = [member("Arrow", WHOLE, firth_arrow), member("Dot", FIRTH_DOT, firth_dot)];

// ---- connection points: four on each outline, one facing each way ----------------------------------------------------------------------------

/// The four points of a figure that has its outline's ends at the middles of its box's sides.
const TIPS: [Point; 4] = crate::stencil::kit::SIDES;

static TIDE_POINTS: [Point; 4] = four(TIDE, (0.0, 50.0), (50.0, 0.0), (70.710_678_118_654_75, 70.710_678_118_654_75), (100.0, 0.0));
static SALT_POINTS: [Point; 4] = four(SALT, (0.0, 16.0), (178.0, 0.0), (197.2, 32.0), (388.0, 16.0));
static REED_POINTS: [Point; 4] = four(REED, (0.0, 134.0), (80.0, 0.0), (80.0, 180.0), (160.0, 134.0));
static WEIR_POINTS: [Point; 4] = four(WEIR, (0.0, 35.0), (193.5, 0.0), (264.3, 105.0), (387.0, 35.0));
static TERN_POINTS: [Point; 4] = four(TERN, (42.0, 129.0), (0.0, 0.0), (0.0, 172.0), (179.5, 86.0));
static KELP_POINTS: [Point; 4] = four(KELP, (0.0, 42.5), (48.5, 0.0), (149.5, 176.0), (201.0, 157.5));
static QUAY_POINTS: [Point; 4] = four(QUAY, (0.0, 158.15), (11.8, 0.0), (22.3, 179.3), (206.0, 167.6));
static CAIRN_POINTS: [Point; 4] = four(CAIRN, (0.0, 89.0), (120.5, 15.7), (120.5, 162.3), (241.0, 89.0));
static SHELL_POINTS: [Point; 4] = four(SHELL, (0.0, 80.0), (157.3, 0.0), (157.3, 178.6), (314.6, 80.0));
static LEDGER_POINTS: [Point; 4] = four(LEDGER, (0.0, 155.0), (62.5, 0.0), (24.4, 179.0), (125.0, 155.0));
static DRIFT_POINTS: [Point; 4] = four(DRIFT, (0.0, 88.0), (88.0, 16.0), (88.0, 176.0), (176.0, 88.0));
static COPPER_POINTS: [Point; 4] = four(COPPER, (0.0, 29.5), (191.7, 0.0), (66.0, 79.6), (383.4, 29.5));
static FIRTH_POINTS: [Point; 4] = four(FIRTH, (0.0, 22.0), (92.3, 0.0), (244.6, 178.6), (322.6, 124.6));

// ---- inks and looks ------------------------------------------------------------------------------------------------------------------------

/// What one shape or member paints: its fill, and its line and the line's width in units.
#[derive(Clone, Copy)]
struct Look {
    fill: Option<Ink>,
    line: Option<(Ink, f64)>,
}

// ---- the frame a figure is written in --------------------------------------------------------------------------------------------------------

/// The frame of a design: its width and height in the design's own units, and the part of it a shape's box covers, as shares (all of it for a shape of one piece).
#[derive(Clone, Copy)]
struct Frame {
    width: f64,
    height: f64,
    left: f64,
    bottom: f64,
    across: f64,
    up: f64,
}

// ---- members of a group ----------------------------------------------------------------------------------------------------------------------

/// A member's box in the group's, as shares: where it stands and how big it is, and the frame formulas that say so, so that the figure and the frame cannot differ.
#[derive(Clone, Copy)]
struct Placed {
    left: f64,
    bottom: f64,
    across: f64,
    up: f64,
    frame: MemberFrame,
}

/// Geometry, paint and descriptor-only search data for one additional board cell.
struct Recipe {
    master: MasterSpec,
    paper_unit: f64,
    looks: &'static [Look],
    words: &'static str,
}

impl Frame {
    /// A design of `width` by `height` units that a shape's box covers whole.
    const fn new(width: f64, height: f64) -> Frame {
        Frame { width, height, left: 0.0, bottom: 0.0, across: 1.0, up: 1.0 }
    }

    /// The part of the design a member's box covers ([`placed!`]).
    const fn of(mut self, part: &Placed) -> Frame {
        (self.left, self.bottom, self.across, self.up) = (part.left, part.bottom, part.across, part.up);
        self
    }

    /// The default size in inches of a compact ornament (its proportion fitted into 48 by 48 units) and of a divider (100 by 28).
    const fn fitted(self, window: (f64, f64)) -> (f64, f64) {
        let (wide, tall) = (window.0 / self.width, window.1 / self.height);
        let scale = if wide < tall { wide } else { tall } * UNIT;
        (tidy(self.width * scale), tidy(self.height * scale))
    }

    const fn compact(self) -> (f64, f64) {
        self.fitted((48.0, 48.0))
    }

    const fn divider(self) -> (f64, f64) {
        self.fitted((100.0, 28.0))
    }

    /// The coordinate of the design point `(x, y)` in the box.
    fn at(&self, (x, y): (f64, f64)) -> (Co, Co) {
        (fw(tidy((x / self.width - self.left) / self.across)), fh(tidy((y / self.height - self.bottom) / self.up)))
    }

    /// The semi-axes `rx` by `ry` (units) of an arc.
    fn axes(&self, rx: f64, ry: f64) -> (Co, Co) {
        (fw(tidy(rx / self.width / self.across)), fh(tidy(ry / self.height / self.up)))
    }

    /// The arc of the ellipse of semi-axes `rx` by `ry` from the pen to `to` through `via`.
    fn arc(&self, via: (f64, f64), to: (f64, f64), (rx, ry): (f64, f64)) -> Seg {
        let (rx, ry) = self.axes(rx, ry);
        Seg::Half { to: self.at(to), via: self.at(via), rx, ry }
    }

    /// The segments of a run of straight lines through `points`.
    fn run(&self, points: &[(f64, f64)]) -> Vec<Seg> {
        points
            .iter()
            .enumerate()
            .map(|(at, p)| {
                let (x, y) = self.at(*p);
                if at == 0 { Seg::Move(x, y) } else { Seg::Line(x, y) }
            })
            .collect()
    }

    fn start(&self, point: (f64, f64)) -> Seg {
        let (x, y) = self.at(point);
        Seg::Move(x, y)
    }

    fn line(&self, point: (f64, f64)) -> Seg {
        let (x, y) = self.at(point);
        Seg::Line(x, y)
    }

    /// Cubic coordinates are dimensionless shares, including control points outside the box.
    fn cubic(&self, first: (f64, f64), second: (f64, f64), end: (f64, f64)) -> Seg {
        let share = |(x, y): (f64, f64)| (tidy((x / self.width - self.left) / self.across), tidy((y / self.height - self.bottom) / self.up));
        Seg::RelativeCubic { first: share(first), second: share(second), end: share(end) }
    }

    fn rect(&self, x: f64, y: f64, width: f64, height: f64) -> OwnedPath {
        self.solid(&[(x, y), (x + width, y), (x + width, y + height), (x, y + height)])
    }

    fn diamond(&self, x: f64, y: f64, width: f64, height: f64) -> OwnedPath {
        self.solid(&[(x - width / 2., y), (x, y + height / 2.), (x + width / 2., y), (x, y - height / 2.)])
    }

    /// A stroked open path through `points`: it takes no fill.
    fn stroke(&self, points: &[(f64, f64)]) -> OwnedPath {
        path(false, Flag::Off, self.run(points))
    }

    /// A filled polygon with no line of its own: the path comes back to its first point.
    fn solid(&self, points: &[(f64, f64)]) -> OwnedPath {
        let mut segs = self.run(points);
        if let Some(first) = points.first() {
            let (x, y) = self.at(*first);
            segs.push(Seg::Line(x, y));
        }
        path(true, Flag::On, segs)
    }

    /// The two half-turns of the circle of radius `r` units round `(x, y)`, from its left point over its top.
    fn circle(&self, (x, y): (f64, f64), r: f64) -> Vec<Seg> {
        let (left, right) = ((x - r, y), (x + r, y));
        let (sx, sy) = self.at(left);
        vec![Seg::Move(sx, sy), self.arc((x, y + r), right, (r, r)), self.arc((x, y - r), left, (r, r))]
    }

    /// A filled disk with no line.
    fn disk(&self, centre: (f64, f64), r: f64) -> OwnedPath {
        path(true, Flag::On, self.circle(centre, r))
    }

    /// A ring: a circle that is stroked and takes no fill.
    fn ring(&self, centre: (f64, f64), r: f64) -> OwnedPath {
        path(false, Flag::Off, self.circle(centre, r))
    }
}

/// `v` to a millionth, so that a share a formula writes (to nine places) is the very number its cached value is worked out with: a longer share makes a master that a recalculation changes.
const fn tidy(v: f64) -> f64 {
    (v * 1.0e6).round() / 1.0e6
}

const fn filled(ink: Ink) -> Look {
    Look { fill: Some(ink), line: None }
}

const fn stroked(ink: Ink, units: f64) -> Look {
    Look { fill: None, line: Some((ink, units)) }
}

const fn painted(fill: Ink, line: Ink, units: f64) -> Look {
    Look { fill: Some(fill), line: Some((line, units)) }
}

/// The looks of the master `at` (its ordinal in the series): one for a shape of one piece, and one for each member of a group, in the members' order.
fn looks(at: u16) -> &'static [Look] {
    use Ink::{Black, Paper, Rust, Teal};
    match at {
        1 => &const { [painted(Black, Teal, 2.0)] },
        2 => &const { [stroked(Black, 2.0), stroked(Teal, 2.0)] },
        3 => &const { [filled(Teal), painted(Paper, Black, 1.0)] },
        4 => &const { [painted(Teal, Black, 2.0)] },
        5 => &const { [stroked(Teal, 3.0)] },
        6 => &const { [painted(Rust, Black, 1.0)] },
        7 => &const { [stroked(Teal, 2.0), filled(Teal)] },
        8 => &const { [stroked(Teal, 2.0), painted(Black, Black, 2.0)] },
        9 => &const { [painted(Teal, Rust, 2.0)] },
        10 => &const { [painted(Black, Teal, 1.0)] },
        11 => &const { [painted(Teal, Black, 2.0)] },
        12 => &const { [painted(Teal, Black, 1.0)] },
        13 => &const { [stroked(Teal, 3.0)] },
        14 => &const { [stroked(Rust, 2.0), stroked(Teal, 2.0)] },
        15 => &const { [filled(Teal), filled(Paper)] },
        16 => &const { [filled(Teal), filled(Rust), stroked(Black, 1.0)] },
        17 => &const { [filled(Teal), filled(Rust)] },
        18 => &const { [painted(Black, Teal, 2.0)] },
        _ => at.checked_sub(19).and_then(|i| ADDITIONS.get(usize::from(i))).map_or(&[], |recipe| recipe.looks),
    }
}

/// Puts the look's cells on a shape of the master: an ink or no fill, an ink, a weight and flat ends or no line, and no rounding.
fn apply(look: Look, shape: &mut Shape) {
    let cells = &mut Arc::make_mut(&mut shape.sheet).cells;
    if let Some(fill) = look.fill {
        put(cells, "FillForegnd", fill.cell());
    }
    put(cells, "FillPattern", plain(f64::from(u8::from(look.fill.is_some()))));
    if let Some((ink, units)) = look.line {
        put(cells, "LineColor", ink.cell());
        put(cells, "LineWeight", length(units * UNIT));
        put(cells, "LineCap", plain(1.0));
    }
    put(cells, "LinePattern", plain(f64::from(u8::from(look.line.is_some()))));
    put(cells, "Rounding", length(0.0));
}

/// Paints the shape a master of this stencil builds, and its members: what a table of outlines cannot say. Any other master is left as it is.
pub(in crate::stencil) fn paint(spec: &MasterSpec, shape: &mut Shape) {
    if spec.identity.0 != SERIES {
        return;
    }
    let looks = looks(spec.identity.1);
    if shape.children.is_empty() {
        if let Some(look) = looks.first() {
            apply(*look, shape);
        }
        return;
    }
    for (at, look) in looks.iter().enumerate() {
        if let Some(member) = shape.children.get_mut(at) {
            apply(*look, Arc::make_mut(member));
        }
    }
}

fn path(fill: bool, no_line: Flag, segs: Vec<Seg>) -> OwnedPath {
    OwnedPath { fill, segs, no_show: Flag::Off, no_line }
}

const fn member(name: &'static str, part: Placed, build: fn() -> Vec<OwnedPath>) -> MemberSpec {
    MemberSpec { name, frame: part.frame, outline: Outline::Code { build, text: TextBox::FULL }, points: &[], dress: None }
}

const fn single(build: fn() -> Vec<OwnedPath>) -> Outline {
    Outline::Code { build, text: TextBox::FULL }
}

const fn grouped(members: &'static [MemberSpec]) -> Outline {
    Outline::Group { members, text: TextBox::FULL }
}

/// Three nested quarter circles on the two straight edges that close them, and a dot at the inner corner.
fn tide_spandrel() -> Vec<OwnedPath> {
    let mut paths = vec![TIDE.stroke(&[(0.0, 100.0), (0.0, 0.0), (100.0, 0.0)])];
    for r in [100.0, 70.0, 40.0] {
        let diagonal = r * std::f64::consts::FRAC_1_SQRT_2;
        let (x, y) = TIDE.at((r, 0.0));
        paths.push(path(false, Flag::Off, vec![Seg::Move(x, y), TIDE.arc((diagonal, diagonal), (0.0, r), (r, r))]));
    }
    paths.push(TIDE.disk((12.0, 12.0), 5.0));
    paths
}

/// The two short rules of the divider.
fn salt_rules() -> Vec<OwnedPath> {
    let f = SALT.of(&WHOLE);
    vec![f.stroke(&[(0.0, 16.0), (85.0, 16.0)]), f.stroke(&[(303.0, 16.0), (388.0, 16.0)])]
}

/// Five pairs of oblique stitch marks, each pair a section of two open strokes.
fn salt_stitches() -> Vec<OwnedPath> {
    let f = SALT.of(&SALT_STITCHES);
    [92.0, 135.0, 178.0, 221.0, 264.0]
        .into_iter()
        .map(|x: f64| {
            let mut segs = f.run(&[(x, 0.0), (x + 19.2, 32.0)]);
            segs.extend(f.run(&[(x + 12.8, 0.0), (x + 32.0, 32.0)]));
            path(false, Flag::Off, segs)
        })
        .collect()
}

/// Six narrow petals: the upright one at the top and the one at the bottom, and four that lean to the four corners.
fn reed_petals() -> Vec<OwnedPath> {
    let f = REED.of(&WHOLE);
    let (cx, cy) = (80.0, 90.0);
    let upright = [(0.0, 90.0), (17.0, 56.0), (0.0, 22.0), (-17.0, 56.0)];
    let leaning = [(-80.0, 44.0), (-39.0, 41.0), (-18.0, 11.0), (-57.0, 12.5)];
    let petal = |points: &[(f64, f64)], (sx, sy): (f64, f64)| {
        let moved: Vec<(f64, f64)> = points.iter().map(|(x, y)| (cx + sx * x, cy + sy * y)).collect();
        f.solid(&moved)
    };
    vec![
        petal(&upright, (1.0, 1.0)),
        petal(&leaning, (-1.0, 1.0)),
        petal(&leaning, (-1.0, -1.0)),
        petal(&upright, (1.0, -1.0)),
        petal(&leaning, (1.0, -1.0)),
        petal(&leaning, (1.0, 1.0)),
    ]
}

/// The round paper core with its thin ink rim: filled and stroked.
fn reed_core() -> Vec<OwnedPath> {
    let f = REED.of(&REED_CORE);
    vec![path(true, Flag::Off, f.circle((80.0, 90.0), 21.0))]
}

/// Three teeth that rise to the right on a solid base, and a short black rule at each side.
fn ink_weir() -> Vec<OwnedPath> {
    let teeth = WEIR.solid(&[
        (100.05, 0.0),
        (286.95, 0.0),
        (286.95, 105.0),
        (241.65, 105.0),
        (241.65, 35.0),
        (216.15, 35.0),
        (216.15, 85.5),
        (170.85, 85.5),
        (170.85, 35.0),
        (145.35, 35.0),
        (145.35, 66.0),
        (100.05, 66.0),
    ]);
    vec![teeth, WEIR.stroke(&[(0.0, 35.0), (77.0, 35.0)]), WEIR.stroke(&[(310.0, 35.0), (387.0, 35.0)])]
}

/// Three open chevrons pointing right, each smaller than the one before.
fn tern_flights() -> Vec<OwnedPath> {
    vec![
        TERN.stroke(&[(0.0, 172.0), (84.0, 86.0), (0.0, 0.0)]),
        TERN.stroke(&[(65.0, 156.0), (133.5, 86.0), (65.0, 16.0)]),
        TERN.stroke(&[(124.5, 141.0), (179.5, 86.0), (124.5, 31.0)]),
    ]
}

/// A thin rule broken by three disks, the middle one larger.
fn pebble_stop() -> Vec<OwnedPath> {
    let y = 35.3;
    vec![
        PEBBLE.stroke(&[(0.0, y), (93.0, y)]),
        PEBBLE.disk((122.5, y), 20.3),
        PEBBLE.disk((193.5, y), 35.3),
        PEBBLE.disk((264.5, y), 20.3),
        PEBBLE.stroke(&[(294.0, y), (387.0, y)]),
    ]
}

/// The inclined stem.
fn kelp_stem() -> Vec<OwnedPath> {
    vec![KELP.of(&KELP_STEM).stroke(&[(48.5, 0.0), (149.5, 176.0)])]
}

/// Four pairs of narrow rhombus leaves, the left four from the top down and then the right four.
fn kelp_leaves() -> Vec<OwnedPath> {
    const LEAVES: [[(f64, f64); 4]; 8] = [
        [(64.5, 164.5), (99.5, 164.5), (122.5, 142.0), (86.0, 142.5)],
        [(41.0, 124.0), (76.5, 124.0), (99.0, 101.0), (63.5, 101.5)],
        [(18.0, 83.5), (52.5, 83.5), (76.5, 60.5), (40.5, 61.0)],
        [(0.0, 42.5), (34.5, 42.5), (55.5, 21.5), (21.0, 21.5)],
        [(135.0, 145.5), (164.5, 162.5), (201.0, 157.5), (171.5, 138.5)],
        [(111.5, 101.5), (142.0, 119.5), (178.0, 114.5), (148.5, 95.5)],
        [(91.0, 62.0), (121.0, 79.5), (157.5, 74.5), (128.0, 55.5)],
        [(68.5, 23.0), (99.0, 41.0), (135.0, 35.5), (105.0, 16.5)],
    ];
    let f = KELP.of(&KELP_LEAVES);
    LEAVES.iter().map(|leaf| f.solid(leaf)).collect()
}

/// The double ring.
fn folio_rings() -> Vec<OwnedPath> {
    let f = FOLIO.of(&WHOLE);
    vec![f.ring((86.5, 86.5), 86.5), f.ring((86.5, 86.5), 73.2)]
}

/// The ink rhombus in the middle and the four ticks near the inner ring.
fn folio_centre() -> Vec<OwnedPath> {
    let f = FOLIO.of(&FOLIO_CENTRE);
    vec![
        f.solid(&[(86.5, 117.5), (117.5, 86.5), (86.5, 55.5), (55.5, 86.5)]),
        f.stroke(&[(86.5, 132.5), (86.5, 152.0)]),
        f.stroke(&[(40.5, 86.5), (21.0, 86.5)]),
        f.stroke(&[(86.5, 40.5), (86.5, 21.0)]),
        f.stroke(&[(132.5, 86.5), (152.0, 86.5)]),
    ]
}

/// A square elbow with two arms, and a pair of accent lines past the end of each arm.
fn quay_knuckle() -> Vec<OwnedPath> {
    let elbow = QUAY.solid(&[
        (0.0, 179.3),
        (44.6, 179.3),
        (44.6, 168.3),
        (129.3, 168.3),
        (129.3, 153.3),
        (44.6, 153.3),
        (44.6, 137.0),
        (25.3, 137.0),
        (25.3, 59.0),
        (9.3, 59.0),
        (9.3, 137.0),
        (0.0, 137.0),
    ]);
    vec![
        elbow,
        QUAY.stroke(&[(136.0, 167.6), (206.0, 167.6)]),
        QUAY.stroke(&[(136.0, 153.8), (206.0, 153.8)]),
        QUAY.stroke(&[(11.8, 0.0), (11.8, 53.0)]),
        QUAY.stroke(&[(24.8, 0.0), (24.8, 53.0)]),
    ]
}

/// Three ink blocks stacked and tapering to the top between two slender rails.
fn cairn_divider() -> Vec<OwnedPath> {
    let block = |left: f64, right: f64, bottom: f64, top: f64| CAIRN.solid(&[(left, bottom), (right, bottom), (right, top), (left, top)]);
    vec![
        block(96.3, 144.7, 132.3, 162.3),
        block(71.3, 169.7, 81.3, 118.7),
        block(45.0, 196.0, 15.7, 67.7),
        CAIRN.stroke(&[(0.0, 0.0), (0.0, 178.0)]),
        CAIRN.stroke(&[(241.0, 0.0), (241.0, 178.0)]),
    ]
}

/// A dome cut from a circle on a straight base, and five rays round it.
fn shell_fan() -> Vec<OwnedPath> {
    let radius = 82.4585;
    let (x, y) = SHELL.at((75.6, 0.0));
    let (back_x, back_y) = (x, y);
    let dome = path(true, Flag::On, vec![Seg::Move(x, y), SHELL.arc((157.3, 71.3), (239.0, 0.0), (radius, radius)), Seg::Line(back_x, back_y)]);
    let rays: [[(f64, f64); 2]; 5] = [
        [(74.6, 36.6), (0.0, 80.0)],
        [(109.0, 71.6), (62.0, 151.3)],
        [(157.3, 84.0), (157.3, 178.6)],
        [(205.6, 71.6), (252.6, 151.3)],
        [(240.0, 36.6), (314.6, 80.0)],
    ];
    std::iter::once(dome).chain(rays.iter().map(|ray| SHELL.stroke(ray))).collect()
}

/// A fine upright rule that forks into two branches, each ending in a diamond leaf. The branches stop at the leaves' edges.
fn ledger_sprout() -> Vec<OwnedPath> {
    let leaf = |x: f64| LEDGER.solid(&[(x, 179.0), (x + 24.4, 155.0), (x, 131.0), (x - 24.4, 155.0)]);
    vec![
        LEDGER.stroke(&[(62.5, 0.0), (62.5, 120.8)]),
        LEDGER.stroke(&[(62.5, 120.8), (37.16, 143.55)]),
        LEDGER.stroke(&[(62.5, 120.8), (87.84, 143.55)]),
        leaf(24.4),
        leaf(100.6),
    ]
}

/// A square spiral of one open stroke, thirty units between one turn and the next.
fn drift_knot() -> Vec<OwnedPath> {
    vec![DRIFT.stroke(&[
        (176.0, 0.0),
        (176.0, 176.0),
        (0.0, 176.0),
        (0.0, 16.0),
        (146.0, 16.0),
        (146.0, 146.0),
        (30.0, 146.0),
        (30.0, 46.0),
        (116.0, 46.0),
        (116.0, 116.0),
        (60.0, 116.0),
        (60.0, 62.0),
    ])]
}

/// Two opposed waves, each a crest and a falling flank of an ellipse of ratio 118 to 290, that end on the base line.
fn copper_waves() -> Vec<OwnedPath> {
    let f = COPPER.of(&WHOLE);
    let mirror = |x: f64| 383.4 - x;
    [false, true]
        .into_iter()
        .map(|turned| {
            let x = |x: f64| if turned { mirror(x) } else { x };
            let (sx, sy) = f.at((x(0.0), 29.5));
            let axes = (118.0, 290.0);
            path(
                false,
                Flag::Off,
                vec![Seg::Move(sx, sy), f.arc((x(66.0), 79.6), (x(129.0), 32.0), axes), f.arc((x(142.5), 14.6), (x(158.0), 0.0), axes)],
            )
        })
        .collect()
}

/// The short straight base line the two waves meet.
fn copper_baseline() -> Vec<OwnedPath> {
    let f = COPPER.of(&COPPER_BASE);
    vec![f.stroke(&[(158.0, 0.0), (225.4, 0.0)])]
}

/// Two equal squares crossed, as the one outline they make: eight points round the middle.
fn paper_burr_star() -> Vec<OwnedPath> {
    // Half a side of a square as a share of the box, and where the squares' sides cross: both follow from the half-diagonal of one half.
    let (side, cut) = (0.353_553_390_593_273_8, 0.146_446_609_406_726_2);
    let (low, high) = (0.5 - side, 0.5 + side);
    vec![BURR.of(&WHOLE).solid(&[
        (0.5, 1.0),
        (0.5 + cut, high),
        (high, high),
        (high, 0.5 + cut),
        (1.0, 0.5),
        (high, 0.5 - cut),
        (high, low),
        (0.5 + cut, low),
        (0.5, 0.0),
        (0.5 - cut, low),
        (low, low),
        (low, 0.5 - cut),
        (0.0, 0.5),
        (low, 0.5 + cut),
        (low, high),
        (0.5 - cut, high),
    ])]
}

/// The paper disk in the middle.
fn paper_burr_disk() -> Vec<OwnedPath> {
    vec![BURR.of(&BURR_DISK).disk((0.5, 0.5), 0.222)]
}

/// A point of Reef Compass from its middle.
fn from_reef_middle(x: f64, y: f64) -> (f64, f64) {
    (94.0 + x, 89.0 + y)
}

/// Four elongated kites: up, down, left and right.
fn reef_points() -> Vec<OwnedPath> {
    let f = REEF.of(&WHOLE);
    let kite = |points: [(f64, f64); 4], (sx, sy): (f64, f64)| {
        let moved: Vec<(f64, f64)> = points.iter().map(|(x, y)| from_reef_middle(sx * x, sy * y)).collect();
        f.solid(&moved)
    };
    let upright = [(0.0, 89.0), (13.5, 51.5), (0.0, 17.0), (-13.5, 51.5)];
    let level = [(94.0, 0.0), (54.0, 14.0), (18.5, 0.0), (54.0, -14.0)];
    vec![kite(upright, (1.0, 1.0)), kite(upright, (1.0, -1.0)), kite(level, (-1.0, 1.0)), kite(level, (1.0, 1.0))]
}

/// The small rhombus in the middle.
fn reef_centre() -> Vec<OwnedPath> {
    let f = REEF.of(&REEF_CENTRE);
    vec![f.solid(&[from_reef_middle(0.0, 14.0), from_reef_middle(14.0, 0.0), from_reef_middle(0.0, -14.0), from_reef_middle(-14.0, 0.0)])]
}

/// Four short diagonal ticks between the kites.
fn reef_ticks() -> Vec<OwnedPath> {
    let f = REEF.of(&REEF_TICKS);
    [(-1.0, 1.0), (1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)]
        .into_iter()
        .map(|(sx, sy): (f64, f64)| f.stroke(&[from_reef_middle(sx * 22.0, sy * 22.0), from_reef_middle(sx * 48.0, sy * 48.0)]))
        .collect()
}

/// The broad bent arrow: a squared tail, a rise and an arrowhead to the right.
fn firth_arrow() -> Vec<OwnedPath> {
    vec![FIRTH.of(&WHOLE).solid(&[
        (0.0, 0.0),
        (184.6, 0.0),
        (184.6, 103.6),
        (244.6, 103.6),
        (244.6, 71.6),
        (322.6, 124.6),
        (244.6, 178.6),
        (244.6, 145.6),
        (140.3, 145.6),
        (140.3, 44.0),
        (0.0, 44.0),
    ])]
}

/// The small disk at the lower bend.
fn firth_dot() -> Vec<OwnedPath> {
    vec![FIRTH.of(&FIRTH_DOT).disk((159.6, 32.6), 16.8)]
}

/// Five touching outlined lozenges and a dot at each end.
fn silt_chain() -> Vec<OwnedPath> {
    let y = 33.3;
    let lozenges =
        [67.5, 130.5, 193.5, 256.5, 319.5].into_iter().map(|x: f64| SILT.stroke(&[(x, 66.6), (x + 31.5, y), (x, 0.0), (x - 31.5, y), (x, 66.6)]));
    std::iter::once(SILT.disk((9.5, y), 9.5)).chain(lozenges).chain(std::iter::once(SILT.disk((377.5, y), 9.5))).collect()
}

/// A point on each side of a design: left, bottom, top and right, each given in the design's units.
const fn four(f: Frame, left: (f64, f64), bottom: (f64, f64), top: (f64, f64), right: (f64, f64)) -> [Point; 4] {
    const fn on(f: Frame, (x, y): (f64, f64), dx: f64, dy: f64) -> Point {
        pt(tidy(x / f.width), tidy(y / f.height), dx, dy)
    }
    [on(f, left, -1.0, 0.0), on(f, bottom, 0.0, -1.0), on(f, top, 0.0, 1.0), on(f, right, 1.0, 0.0)]
}

/// A master of the stencil: its ordinal `at` in the series, its id, its default size in inches, its figure and its connection points.
const fn master(at: u16, id: &'static str, (width, height): (f64, f64), outline: Outline, points: &'static [Point]) -> MasterSpec {
    MasterSpec { identity: (SERIES, at), id, name: crate::stencil::names::master(id), width, height, outline, points, more: &More::NONE }
}

const fn recipe(
    at: u16,
    id: &'static str,
    (frame, size): (Frame, (f64, f64)),
    points: &'static [Point],
    words: &'static str,
    members: &'static [MemberSpec],
    looks: &'static [Look],
) -> Recipe {
    let outline = match members {
        [MemberSpec { outline: Outline::Code { build, .. }, .. }] => single(*build),
        _ => grouped(members),
    };
    Recipe { master: master(at, id, size, outline, points), paper_unit: size.0 / frame.width, looks, words }
}

/// Words for each ornament in the closed-stencil search.
pub(in crate::stencil) fn keywords(master_id: &str) -> &'static str {
    match master_id {
        "embellishments.tide-spandrel" => "ornament embellishment decoration corner arc quarter circle",
        "embellishments.salt-stitch" => "ornament embellishment decoration divider rule stitch",
        "embellishments.reed-rosette" => "ornament embellishment decoration flower petal rosette",
        "embellishments.ink-weir" => "ornament embellishment decoration divider teeth steps",
        "embellishments.tern-flights" => "ornament embellishment decoration chevron arrow",
        "embellishments.pebble-stop" => "ornament embellishment decoration divider dot stop",
        "embellishments.kelp-frond" => "ornament embellishment decoration leaf plant frond",
        "embellishments.folio-seal" => "ornament embellishment decoration stamp ring seal circle",
        "embellishments.quay-knuckle" => "ornament embellishment decoration corner elbow bracket",
        "embellishments.cairn-divider" => "ornament embellishment decoration stack blocks",
        "embellishments.shell-fan" => "ornament embellishment decoration sun rays fan",
        "embellishments.ledger-sprout" => "ornament embellishment decoration leaf branch sprout",
        "embellishments.drift-knot" => "ornament embellishment decoration spiral knot square",
        "embellishments.copper-wake" => "ornament embellishment decoration divider wave curve",
        "embellishments.paper-burr" => "ornament embellishment decoration star burst",
        "embellishments.reef-compass" => "ornament embellishment decoration compass star kite",
        "embellishments.firth-hook" => "ornament embellishment decoration arrow bent turn",
        "embellishments.silt-chain" => "ornament embellishment decoration divider chain diamond lozenge",
        _ => ADDITIONS.iter().find(|r| r.master.id == master_id).map_or("", |r| r.words),
    }
}
