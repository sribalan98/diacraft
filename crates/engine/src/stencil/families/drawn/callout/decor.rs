//! The eighteen decorative callouts of `docs/design/decorative-sets/0.2.6/` (in `docs/commands/containers.md`): DiaCraft's own
//! designs, rebuilt from the written recipe of each row of the manifest, with the proportions a recipe leaves open recorded in
//! `docs/design/decorative-sets/0.2.6/implementation.md`, "Callouts". The gallery picture, `callout.insert`, the ties, a move, a resize and a save
//! all use the cells built here, and no picture file is in the program.
//!
//! A design is a 160 by 90 annotation of logical pixels of 1/96 inch. Every coordinate is a formula of the box, of the leader's end (`Scratch.X1`,
//! `Scratch.Y1`) or of the working in `Scratch` row `IX` 1; a length in pixels is a number of the page's drawing units, and a stroke a paper length
//! (`LineWeight`). A design of one fill and one stroke is one shape; one of more is a group of the callout, a member for each paint and on top a
//! member that holds the words (`IsTextEditTarget` 0, for an `.odg` group holds no text of its own), each tied to the group's size and end. The inks
//! are the design's: no theme recolours it.

mod dim;

pub(super) use dim::Dim;
use std::sync::Arc;

use diacraft_doc::{Cell, Links, Section, Shape, ShapeList, ShapeType, Sheet, Text, Value};

use super::{G, TIP_X as TX, TIP_Y as TY, geometry_row};
use crate::draw::decor::Ink;
use crate::stencil::{flagged_section, length, length_formula, number_text, plain, put, row};

/// A design: its board, its place on it, whether it points, its free end, the ink of its text, its text block and its paints.
macro_rules! design {
    ($board:literal, $row:literal, $column:literal, $pointer:literal, $tip:expr, $ink:ident, $text:expr, $layers:ident) => {
        Design { board: $board, row: $row, column: $column, pointer: $pointer, tip: $tip, ink: Ink::$ink, text: $text, layers: $layers }
    };
}

/// One recipe pixel, in inches.
pub(super) const PIXEL: f64 = 1.0 / 96.0;
/// The size of the logical annotation, in pixels.
pub(super) const LOGICAL: (f64, f64) = (160.0, 90.0);
/// The radius of an anchor, in pixels.
const ANCHOR: f64 = 4.0;
/// The room between the text and the contour it is in, in pixels.
const INSET: f64 = 8.0;

/// The widths of the strokes a recipe names or leaves to the defaults, in pixels.
const CONTOUR: f64 = 2.0;
const LEADER: f64 = 1.5;
const RULE: f64 = 1.0;
const BOLD: f64 = 3.0;

/// The half height of Lantern Pin's badge, a hexagon that stays regular.
const LANTERN: &str = "MIN(Height*0.4,Width*0.5)";

/// The side of Quay Elbow's square.
const QUAY: &str = "MIN(Height*0.85,Width*0.55)";

/// Half the distance between Split Sprig's two dots, which stand above and below the end.
const SPRIG: &str = "MIN(Height*0.42,Height*0.5-0.000001)";

/// The radius of Bay Aperture's ring, in pixels.
const RING: f64 = 15.0;

/// Net Float's diamond: half its height and width, and the x of its middle.
const NET: &str = "MIN(Height*0.36,Width*0.3)";
const NET_X: &str = "Width*0.68";

/// The radius of Marsh Post's head, in pixels.
const HEAD: f64 = 7.0;

pub(super) const TERN_WHISPER: Design =
    design!(1, 1, 1, true, |d| (d.width * 0.055, 0.0), Teal, |d| inside(d, "0", "Height*0.18", "Width", "Height"), tern_whisper);

pub(super) const PEBBLE_REPLY: Design = design!(
    1,
    1,
    2,
    true,
    |d| (d.width * 0.855, 0.0),
    Black,
    |d| {
        let r = "MIN(Height*0.39,Width*0.5)";
        let i = d.px(INSET);
        // Within the two round ends: the block's sides are inset half the radius, which keeps its corners inside the contour.
        block(format!("{r}*0.5"), format!("Height-2*{r}+{i}"), format!("Width-{r}*0.5"), format!("Height-{i}"))
    },
    pebble_reply
);

pub(super) const REED_LEADER: Design = design!(
    1,
    1,
    3,
    true,
    |d| (d.width - d.pixels(ANCHOR), d.height * 0.13),
    Black,
    |_| block("0", "Height*0.75", "Width*0.56", "Height"),
    reed_leader
);

pub(super) const SALT_BRACKET: Design =
    design!(1, 2, 1, false, below, Black, |_| block("Width*0.22", "Height*0.38", "Width", "Height*0.63"), salt_bracket);

pub(super) const FOLDED_HUSK: Design = design!(1, 2, 2, false, below, Black, |d| inside(d, "0", "0", "Width", "Height"), folded_husk);

pub(super) const LANTERN_PIN: Design = design!(
    1,
    2,
    3,
    true,
    |d| (d.width * 0.5, d.pixels(ANCHOR)),
    Black,
    |d| {
        let (r, i) = (LANTERN, d.px(INSET));
        block(format!("Width*0.5-{r}*0.866025+{i}"), format!("Height-{r}*1.52"), format!("Width*0.5+{r}*0.866025-{i}"), format!("Height-{r}*0.48"))
    },
    lantern_pin
);

pub(super) const QUAY_ELBOW: Design = design!(
    1,
    3,
    1,
    true,
    |d| (d.width * 0.96, d.height * 0.08),
    Teal,
    |d| inside(d, "0", "Height-MIN(Height*0.85,Width*0.55)", "MIN(Height*0.85,Width*0.55)", "Height"),
    quay_elbow
);

pub(super) const SHELL_MURMUR: Design = design!(
    1,
    3,
    2,
    true,
    |d| (d.width * 0.97, d.height * 0.05),
    Teal,
    // The rectangle that fits in the ellipse.
    |_| block("Width*0.117", "Height*0.317", "Width*0.683", "Height*0.883"),
    shell_murmur
);

pub(super) const TIDE_PENNANT: Design = design!(
    1,
    3,
    3,
    true,
    |d| (d.pixels(ANCHOR), d.pixels(ANCHOR)),
    Paper,
    |d| {
        let (mast, i) = (d.px(ANCHOR), d.px(INSET));
        block(format!("{mast}+{i}"), "Height*0.43", format!("{mast}+(Width-{mast})*0.636-{i}*0.5"), "Height*0.93")
    },
    tide_pennant
);

pub(super) const INK_SPUR: Design =
    design!(2, 1, 1, true, |d| (d.width, d.height * 0.5), Paper, |_| block("Width*0.1", "Height*0.38", "Width*0.76", "Height*0.66"), ink_spur);

pub(super) const MOORING_TAG: Design = design!(
    2,
    1,
    2,
    true,
    |d| (d.pixels(ANCHOR), d.height - d.pixels(ANCHOR)),
    Black,
    |d| {
        let i = d.px(INSET);
        block(format!("Width*0.23+Height*0.12+{i}"), i.clone(), format!("Width-{i}"), format!("Height-{i}"))
    },
    mooring_tag
);

pub(super) const SPLIT_SPRIG: Design = design!(
    2,
    1,
    3,
    true,
    |d| (d.width - d.pixels(ANCHOR), d.height * 0.5),
    Black,
    |_| Block { sits: true, ..block("Width*0.05", "Height*0.73", "Width*0.6", "Height") },
    split_sprig
);

pub(super) const BAY_APERTURE: Design = design!(
    2,
    2,
    1,
    true,
    |d| (d.pixels(RING + 1.0), d.height - d.pixels(RING + 1.0)),
    Black,
    |d| inside(d, "Width*0.33", "0", "Width", "Height*0.46"),
    bay_aperture
);

pub(super) const NET_FLOAT: Design = design!(
    2,
    2,
    2,
    true,
    |d| (0.0, d.height),
    Black,
    |d| {
        let i = d.px(INSET);
        block(format!("{NET_X}-{NET}+{i}"), format!("{NET}*0.5"), format!("{NET_X}+{NET}-{i}"), format!("{NET}*1.5"))
    },
    net_float
);

pub(super) const PEARL_SLIP: Design =
    design!(2, 2, 3, false, below, Black, |_| block("Width*0.32", "Height*0.38", "Width*0.89", "Height*0.62"), pearl_slip);

pub(super) const CREASE_FLAG: Design = design!(2, 3, 1, false, below, Black, |d| inside(d, "Width*0.17", "0", "Width", "Height*0.73"), crease_flag);

pub(super) const MARSH_POST: Design = design!(
    2,
    3,
    2,
    true,
    |d| (d.pixels(HEAD), 0.0),
    Black,
    |d| {
        let (r, i) = (d.px(HEAD), d.px(INSET));
        block(format!("2*{r}+{i}"), "Height*0.53", format!("Width-{i}"), "Height*0.93")
    },
    marsh_post
);

pub(super) const COVE_BRACE: Design = design!(
    2,
    3,
    3,
    true,
    |d| (d.width - d.pixels(ANCHOR), d.height * 0.5),
    Black,
    |_| block("0", "Height*0.34", "Width*0.54", "Height*0.66"),
    cove_brace
);

/// A design of the collection.
#[derive(Debug)]
pub(super) struct Design {
    /// Which of the two boards (1 or 2), and the row and the column of the cell, counted from the top left.
    pub board: u8,
    pub row: u8,
    pub column: u8,
    /// Whether the figure reaches the end of the leader: a design without a leader, tail or marker keeps it as the place of the callout's yellow handle only.
    pub pointer: bool,
    /// Where the end of the leader is when the callout is tied to nothing, in its own frame.
    pub tip: fn(&Dim) -> (f64, f64),
    /// The ink of the text.
    pub ink: Ink,
    pub text: fn(&Dim) -> Block,
    /// The paints, in drawing order.
    pub layers: fn(&Dim) -> Vec<Layer>,
}

/// The text block, as its sides in the callout's frame.
#[derive(Debug)]
pub(super) struct Block {
    left: String,
    bottom: String,
    right: String,
    top: String,
    /// Whether the text sits on the bottom side (the single rule under it) instead of the middle.
    sits: bool,
}

/// A path of a layer.
#[derive(Debug)]
pub(super) struct Part {
    filled: bool,
    stroked: bool,
    rows: Vec<G>,
}

/// One paint of a design: the shape that holds it has this fill and this line.
#[derive(Debug)]
pub(super) struct Layer {
    fill: Option<Ink>,
    /// The ink and the width in pixels.
    line: Option<(Ink, f64)>,
    /// The cells of `Scratch` row `IX` 1 that several rows of the layer share: the column, the formula, and whether it is a length.
    helpers: Vec<(&'static str, String, bool)>,
    paths: Vec<Part>,
}

/// A place, as the formulas of its two coordinates.
type Spot = (String, String);

impl Layer {
    fn new(fill: Option<Ink>, line: Option<(Ink, f64)>, paths: Vec<Part>) -> Layer {
        Layer { fill, line, helpers: Vec::new(), paths }
    }

    /// A layer of fill alone.
    fn filled(ink: Ink, paths: Vec<Part>) -> Layer {
        Layer::new(Some(ink), None, paths)
    }

    /// A layer of strokes alone, `width` pixels wide.
    fn stroked(ink: Ink, width: f64, paths: Vec<Part>) -> Layer {
        Layer::new(None, Some((ink, width)), paths)
    }

    fn with(mut self, helpers: Vec<(&'static str, String, bool)>) -> Layer {
        self.helpers = helpers;
        self
    }
}

fn block(left: impl Into<String>, bottom: impl Into<String>, right: impl Into<String>, top: impl Into<String>) -> Block {
    Block { left: left.into(), bottom: bottom.into(), right: right.into(), top: top.into(), sits: false }
}

/// A path that takes the fill and the stroke.
fn outlined(rows: Vec<G>) -> Part {
    Part { filled: true, stroked: true, rows }
}

/// A path that takes the fill alone.
fn area(rows: Vec<G>) -> Part {
    Part { filled: true, stroked: false, rows }
}

/// A path that only strokes.
fn stroke(rows: Vec<G>) -> Part {
    Part { filled: false, stroked: true, rows }
}

// ---- the shorthand of a figure -----------------------------------------------------------------------------------------------------

/// `Width*share`.
fn w(share: f64) -> String {
    super::wf(share)
}

/// `Height*share`.
fn h(share: f64) -> String {
    super::hf(share)
}

fn spot(x: impl Into<String>, y: impl Into<String>) -> Spot {
    (x.into(), y.into())
}

/// The end of the leader.
fn end() -> Spot {
    spot(TX, TY)
}

/// A path through `points` that is closed by coming back to the first.
fn polygon(points: &[Spot]) -> Vec<G> {
    let mut rows = polyline(points);
    if let Some((x, y)) = points.first() {
        rows.push(G::Line(x.clone(), y.clone()));
    }
    rows
}

/// A path through `points`, left open.
fn polyline(points: &[Spot]) -> Vec<G> {
    points.iter().enumerate().map(|(n, (x, y))| if n == 0 { G::Move(x.clone(), y.clone()) } else { G::Line(x.clone(), y.clone()) }).collect()
}

/// The rectangle from (`left`, `bottom`) to (`right`, `top`).
fn rectangle(left: &str, bottom: &str, right: &str, top: &str) -> Vec<G> {
    polygon(&[spot(left, bottom), spot(right, bottom), spot(right, top), spot(left, top)])
}

/// The straight line across from `left` to `right` at the height `y`.
fn rule(left: &str, right: &str, y: &str) -> Vec<G> {
    polyline(&[spot(left, y), spot(right, y)])
}

/// A circle of radius `r` round the place `(x, y)`.
fn circle((x, y): Spot, r: &str) -> G {
    G::Ellipse { centre: (x.clone(), y.clone()), right: (format!("{x}+{r}"), y.clone()), top: (x, format!("{y}+{r}")) }
}

/// The filled anchor of 4 pixels' radius round `at`, which is a layer of its own.
fn anchor(d: &Dim, ink: Ink, at: Spot) -> Layer {
    Layer::filled(ink, vec![area(vec![circle(at, &d.px(ANCHOR))])])
}

/// A cubic Bézier to `to` with the controls `c1` and `c2`, each place a formula in the callout's frame; the row holds them as shares of the box.
fn curve(c1: Spot, c2: Spot, to: Spot) -> G {
    let share = |(x, y): Spot| (format!("({x})/MAX(Width,0.000001)"), format!("({y})/MAX(Height,0.000001)"));
    G::Curve { c1: share(c1), c2: share(c2), to: share(to) }
}

/// An elbow from the box (`left`, `bottom`)-(`right`, `top`) to the end: across at the height `side_y` and then up or down when the end is beyond the box's sides, up or down at `middle_x` and
/// then across when it is not. The end stops `short` drawing units before the end of the leader (an open anchor's radius, or 0): on the circle of that radius, on whichever leg reaches it first. When the
/// second leg would be shorter than the radius, the first leg stops on the circle and the second has no length.
fn elbow(d: &Dim, body: (&str, &str, &str, &str), side_y: &str, middle_x: &str, short: f64) -> Vec<G> {
    let (left, bottom, right, top) = body;
    let outside = format!("OR({TX}>{right},{TX}<{left})");
    let r = d.px(short);
    let from =
        spot(format!("IF({outside},IF({TX}>{right},{right},{left}),{middle_x})"), format!("IF({outside},{side_y},IF({TY}>{side_y},{top},{bottom}))"));
    // How far the circle reaches along a leg that passes `off` from the end of the leader.
    let reach = |off: &str| format!("SQRT(MAX(0,{r}*{r}-({off})*({off})))");
    // The second leg runs up or down beyond the box's sides, and across within them; the first leg meets the circle when the second would be shorter than its radius.
    let (rise, run) = (format!("{TY}-({side_y})"), format!("{TX}-({middle_x})"));
    let (early_x, early_y) = (format!("ABS({rise})<{r}"), format!("ABS({run})<{r}"));
    let stop_x = format!("IF({TX}>{right},MAX({right},{TX}-{}),MIN({left},{TX}+{}))", reach(&rise), reach(&rise));
    let stop_y = format!("IF({TY}>{side_y},MAX({top},{TY}-{}),MIN({bottom},{TY}+{}))", reach(&run), reach(&run));
    let corner = spot(format!("IF({outside},IF({early_x},{stop_x},{TX}),{middle_x})"), format!("IF({outside},{side_y},IF({early_y},{stop_y},{TY}))"));
    let to = spot(
        format!("IF({outside},IF({early_x},{stop_x},{TX}),IF({early_y},{middle_x},{TX}-IF({TX}>={middle_x},{r},-{r})))"),
        format!("IF({outside},IF({early_x},{side_y},{TY}-IF({TY}>={side_y},{r},-{r})),IF({early_y},{stop_y},{TY}))"),
    );
    polyline(&[from, corner, to])
}

/// A rectangle body whose side that faces the end carries a triangular wedge to it, with the working in `Scratch` row `IX` 1: the side (0 the bottom, 1 the right, 2 the top, 3 the left), the middle of the
/// wedge's base along a horizontal and along a vertical side (the end's, `inset` from the corners), and half of the base on each.
fn wedge(body: (&str, &str, &str, &str), half: (&str, &str), inset: (&str, &str)) -> (Vec<(&'static str, String, bool)>, Vec<G>) {
    let (left, bottom, right, top) = body;
    let (mid_x, mid_y) = (format!("({left}+{right})*0.5"), format!("({bottom}+{top})*0.5"));
    let helpers = vec![
        ("A", format!("IF(ABS({TX}-{mid_x})*({top}-{bottom})>ABS({TY}-{mid_y})*({right}-{left}),IF({TX}>{mid_x},1,3),IF({TY}>{mid_y},2,0))"), false),
        ("B", format!("MAX({left}+{},MIN({right}-{},{TX}))", inset.0, inset.0), true),
        ("C", format!("MAX({bottom}+{},MIN({top}-{},{TY}))", inset.1, inset.1), true),
        ("X", half.0.to_owned(), true),
        ("Y", half.1.to_owned(), true),
    ];
    let (side, along_x, along_y, hx, hy) = ("Scratch.A2", "Scratch.B2", "Scratch.C2", "Scratch.X2", "Scratch.Y2");
    let on = |k: u8, then: String, otherwise: &str| format!("IF({side}={k},{then},{otherwise})");
    // Each side holds three rows between its corners: the wedge's start, its point and its end, or the middle of the side when the wedge is on another.
    let rows = polygon(&[
        spot(left, bottom),
        spot(on(0, format!("{along_x}-{hx}"), &mid_x), bottom),
        spot(on(0, TX.to_owned(), &mid_x), on(0, TY.to_owned(), bottom)),
        spot(on(0, format!("{along_x}+{hx}"), &mid_x), bottom),
        spot(right, bottom),
        spot(right, on(1, format!("{along_y}-{hy}"), &mid_y)),
        spot(on(1, TX.to_owned(), right), on(1, TY.to_owned(), &mid_y)),
        spot(right, on(1, format!("{along_y}+{hy}"), &mid_y)),
        spot(right, top),
        spot(on(2, format!("{along_x}+{hx}"), &mid_x), top),
        spot(on(2, TX.to_owned(), &mid_x), on(2, TY.to_owned(), top)),
        spot(on(2, format!("{along_x}-{hx}"), &mid_x), top),
        spot(left, top),
        spot(left, on(3, format!("{along_y}+{hy}"), &mid_y)),
        spot(on(3, TX.to_owned(), left), on(3, TY.to_owned(), &mid_y)),
        spot(left, on(3, format!("{along_y}-{hy}"), &mid_y)),
    ]);
    (helpers, rows)
}

// ---- the eighteen designs ----------------------------------------------------------------------------------------------------------

/// The free end of a design that draws nothing there: below the box and near its left side, as the basic callouts have theirs.
fn below(d: &Dim) -> (f64, f64) {
    (d.width * 0.12, -d.pixels(12.0))
}

/// A block inside the box, `INSET` pixels in from the sides named by the formulas of the contour.
fn inside(d: &Dim, left: &str, bottom: &str, right: &str, top: &str) -> Block {
    let i = d.px(INSET);
    block(format!("{left}+{i}"), format!("{bottom}+{i}"), format!("{right}-{i}"), format!("{top}-{i}"))
}

// callouts-01, R1 C1: paper 2 px teal rectangle with a triangular tail on the bottom left.
fn tern_whisper(_: &Dim) -> Vec<Layer> {
    let (helpers, rows) =
        wedge(("0", "Height*0.18", "Width", "Height"), ("Width*0.065", "MIN(Width*0.065,Height*0.12)"), ("Width*0.145", "Height*0.2"));
    vec![Layer::new(Some(Ink::Paper), Some((Ink::Teal, CONTOUR)), vec![outlined(rows)]).with(helpers)]
}

// R1 C2: mist capsule speech bubble with a rounded lower-right hook, 2 px ink outline. An end left of the middle mirrors the hook to the left, and one above the capsule's middle to the top. The edges
// curl as the recipe draws them while the end stands outward and below the hook's foot and no further from it than the recipe has it; anywhere else they run straight, so that the two never knot.
fn pebble_reply(_: &Dim) -> Vec<Layer> {
    let r = "MIN(Height*0.39,Width*0.5)";
    let (bottom, cap_x, cap_y) = (format!("Height-2*{r}"), format!("Width-{r}"), format!("Height-{r}"));
    let (left, above) = (format!("{TX}<Width*0.5"), format!("{TY}>{cap_y}"));
    let across = |x: &str| format!("IF({left},Width-({x}),{x})");
    let up = |y: &str| format!("IF({above},2*({cap_y})-({y}),{y})");
    let foot = up(&bottom);
    let drawn_x = format!("MIN(Width*0.76,{cap_x})");
    let hook_x = across(&drawn_x);
    // Where the hook meets the end of the capsule: 50 degrees below its middle (as drawn at the lower right).
    let meet = spot(across(&format!("{cap_x}+{r}*0.642788")), up(&format!("{cap_y}-{r}*0.766044")));
    // 1 while the end, mirrored back to the lower right as the recipe draws it, curls; 0 for straight edges. `Scratch.B2` and `C2` are the hook's foot.
    let near = format!(
        "SQRT(({TX}-Scratch.B2)*({TX}-Scratch.B2)+({TY}-Scratch.C2)*({TY}-Scratch.C2))<=1.15*SQRT(Width*0.095*Width*0.095+Height*0.22*Height*0.22)"
    );
    let curls = format!("IF(AND({near},{}>={drawn_x},{}<={bottom}),1,0)", across(TX), up(TY));
    let helpers = vec![("B", hook_x.clone(), true), ("C", foot.clone(), true), ("A", curls, false)];
    // Between a straight edge and the curl: `straight + curls*(curled - straight)`.
    let mix = |straight: String, curled: String| format!("({straight})+Scratch.A2*(({curled})-({straight}))");
    let third = |from: &str, to: &str, share: &str| format!("({from})+(({to})-({from}))*{share}");
    let (base, ground) = ("Scratch.B2", "Scratch.C2");
    let rows = vec![
        G::Move(across(r), foot.clone()),
        G::Line(hook_x, foot.clone()),
        curve(
            spot(mix(third(base, TX, "0.333333"), third(base, TX, "0.5")), mix(third(ground, TY, "0.333333"), ground.to_owned())),
            spot(mix(third(base, TX, "0.666667"), TX.to_owned()), mix(third(ground, TY, "0.666667"), third(ground, TY, "0.5"))),
            end(),
        ),
        curve(
            spot(mix(third(TX, &meet.0, "0.333333"), third(TX, &meet.0, "0.75")), mix(third(TY, &meet.1, "0.333333"), third(TY, &meet.1, "0.1"))),
            spot(mix(third(TX, &meet.0, "0.666667"), meet.0.clone()), mix(third(TY, &meet.1, "0.666667"), third(TY, &meet.1, "0.5"))),
            meet,
        ),
        G::Arc { to: spot(across(&cap_x), up("Height")), via: spot(across("Width"), cap_y.clone()) },
        G::Line(across(r), up("Height")),
        G::Arc { to: spot(across(r), foot), via: spot(across("0"), cap_y) },
    ];
    vec![Layer::new(Some(Ink::Mist), Some((Ink::Black, CONTOUR)), vec![outlined(rows)]).with(helpers)]
}

// R1 C3: a single elbow leader ends at a teal circular anchor, with two thin horizontal ink rules at the opposite end.
fn reed_leader(d: &Dim) -> Vec<Layer> {
    let rules = vec![stroke(rule("0", &w(0.56), "Height")), stroke(rule("0", &w(0.56), &h(0.75)))];
    let leader = elbow(d, ("0", &h(0.75), &w(0.57), "Height"), &h(0.875), &w(0.285), 0.0);
    vec![Layer::stroked(Ink::Black, LEADER, vec![stroke(leader)]), Layer::stroked(Ink::Black, RULE, rules), anchor(d, Ink::Teal, end())]
}

// R2 C1: left vertical ink bracket 3 px with a rust midpoint dot and two short horizontal guide rules extending right.
fn salt_bracket(d: &Dim) -> Vec<Layer> {
    let x = d.px(ANCHOR);
    let bracket = polyline(&[spot(w(0.16), "Height"), spot(x.clone(), "Height"), spot(x.clone(), "0"), spot(w(0.16), "0")]);
    let rules = vec![stroke(rule(&w(0.22), "Width", &h(0.63))), stroke(rule(&w(0.22), "Width", &h(0.38)))];
    vec![Layer::stroked(Ink::Black, BOLD, vec![stroke(bracket)]), Layer::stroked(Ink::Black, RULE, rules), anchor(d, Ink::Rust, spot(x, h(0.5)))]
}

// R2 C2: a cream note rectangle with 2 px ink stroke and small folded rust triangular top-right corner.
fn folded_husk(_: &Dim) -> Vec<Layer> {
    let f = "MIN(Width,Height)*0.25";
    let (in_x, in_y) = (format!("Width-{f}"), format!("Height-{f}"));
    let note = polygon(&[spot("0", "0"), spot("Width", "0"), spot("Width", in_y.clone()), spot(in_x.clone(), "Height"), spot("0", "Height")]);
    let fold = polygon(&[spot(in_x.clone(), "Height"), spot(in_x, in_y.clone()), spot("Width", in_y)]);
    vec![
        Layer::new(Some(Ink::Paper), Some((Ink::Black, CONTOUR)), vec![outlined(note)]),
        Layer::new(Some(Ink::Rust), Some((Ink::Black, CONTOUR)), vec![outlined(fold)]),
    ]
}

// R2 C3: teal hexagonal badge with a central cream circle, on a thin vertical stem with a dot.
fn lantern_pin(d: &Dim) -> Vec<Layer> {
    let r = LANTERN;
    let (cx, cy) = (w(0.5), format!("Height-{r}"));
    let (side_a, side_b) = (format!("{cx}+{r}*0.866025"), format!("{cx}-{r}*0.866025"));
    let (upper, lower) = (format!("Height-{r}*0.5"), format!("Height-{r}*1.5"));
    let badge = polygon(&[
        spot(cx.clone(), "Height"),
        spot(side_a.clone(), upper.clone()),
        spot(side_a, lower.clone()),
        spot(cx.clone(), format!("Height-{r}*2")),
        spot(side_b.clone(), lower),
        spot(side_b, upper),
    ]);
    // The stem leaves the badge by its bottom point, or its top one when the end is above its middle.
    let stem = polyline(&[spot(cx.clone(), format!("IF({TY}<{cy},Height-{r}*2,Height)")), end()]);
    vec![
        Layer::filled(Ink::Teal, vec![area(badge)]),
        Layer::filled(Ink::Paper, vec![area(vec![circle(spot(cx, cy), &format!("{r}*0.52"))])]),
        Layer::stroked(Ink::Black, LEADER, vec![stroke(stem)]),
        anchor(d, Ink::Black, end()),
    ]
}

// R3 C1 (and the clarification: a two-segment leader with an open tip): paper square with a 2 px dark teal orthogonal leader to the lower right, open circle at the tip.
fn quay_elbow(d: &Dim) -> Vec<Layer> {
    let side = QUAY;
    let foot = format!("Height-{side}");
    let square = rectangle("0", &foot, side, "Height");
    let leader = elbow(d, ("0", &foot, side, "Height"), &format!("Height-{side}*0.5"), &format!("{side}*0.5"), ANCHOR);
    let ring = vec![circle(end(), &d.px(ANCHOR))];
    vec![Layer::new(Some(Ink::Paper), Some((Ink::Teal, CONTOUR)), vec![outlined(square), stroke(leader), stroke(ring)])]
}

// R3 C2: paper ellipse outlined 2 px teal with three shrinking bubble circles toward the lower right.
fn shell_murmur(d: &Dim) -> Vec<Layer> {
    let (cx, cy, rx, ry) = (w(0.4), h(0.6), w(0.4), h(0.4));
    let oval = vec![G::Ellipse { centre: spot(cx.clone(), cy.clone()), right: spot(w(0.8), cy.clone()), top: spot(cx.clone(), "Height") }];
    // Where the line from the ellipse's middle to the end leaves it: the bubbles run from there to the end.
    let helpers = vec![
        ("A", format!("({TX}-{cx})/MAX({rx},0.000001)"), false),
        ("B", format!("({TY}-{cy})/MAX({ry},0.000001)"), false),
        ("C", "MIN(1,1/MAX(SQRT(Scratch.A2*Scratch.A2+Scratch.B2*Scratch.B2),0.000001))".to_owned(), false),
        ("X", format!("{cx}+Scratch.C2*({TX}-{cx})"), true),
        ("Y", format!("{cy}+Scratch.C2*({TY}-{cy})"), true),
    ];
    let mut paths = vec![outlined(oval)];
    // The bubbles are open: filled, one over the ellipse or over another would leave a hole where the two crossed.
    for (share, radius) in [(0.35, 9.0), (0.7, 6.0), (1.0, ANCHOR)] {
        let place = spot(format!("Scratch.X2+({TX}-Scratch.X2)*{share}"), format!("Scratch.Y2+({TY}-Scratch.Y2)*{share}"));
        paths.push(stroke(vec![circle(place, &d.px(radius))]));
    }
    vec![Layer::new(Some(Ink::Paper), Some((Ink::Teal, CONTOUR)), paths).with(helpers)]
}

// R3 C3: a swallowtail teal pennant attached to a thin black mast with a round foot.
fn tide_pennant(d: &Dim) -> Vec<Layer> {
    let mast = d.px(ANCHOR);
    let (high, low) = (h(0.93), h(0.43));
    let notch = format!("{mast}+(Width-{mast})*0.636");
    let flag = polygon(&[
        spot(mast.clone(), high.clone()),
        spot("Width", high),
        spot(notch, h(0.68)),
        spot("Width", low.clone()),
        spot(mast.clone(), low.clone()),
    ]);
    let pole = polyline(&[spot(mast.clone(), "Height"), spot(mast, low), end()]);
    vec![Layer::filled(Ink::Teal, vec![area(flag)]), Layer::stroked(Ink::Black, LEADER, vec![stroke(pole)]), anchor(d, Ink::Black, end())]
}

// callouts-02, R1 C1: near-black paper-cut speech rectangle with triangular side spur and two fine cream strokes.
fn ink_spur(_: &Dim) -> Vec<Layer> {
    let (helpers, rows) =
        wedge(("0", "0", "Width*0.867", "Height"), ("MIN(Width*0.1,Height*0.16)", "Height*0.16"), ("MIN(Width*0.1,Height*0.16)", "Height*0.16"));
    let strokes = vec![stroke(rule(&w(0.1), &w(0.76), &h(0.66))), stroke(rule(&w(0.1), &w(0.76), &h(0.38)))];
    vec![Layer::filled(Ink::Black, vec![area(rows)]).with(helpers), Layer::stroked(Ink::Paper, RULE, strokes)]
}

// R1 C2: mist luggage-tag pentagon with a teal circular hole and short curved 2 px tether.
fn mooring_tag(_: &Dim) -> Vec<Layer> {
    let tag = polygon(&[spot(w(0.12), h(0.5)), spot(w(0.29), "Height"), spot("Width", "Height"), spot("Width", "0"), spot(w(0.29), "0")]);
    let hole = spot(w(0.23), h(0.5));
    let tether = vec![
        G::Move(hole.0.clone(), hole.1.clone()),
        curve(spot(format!("{}-({}-{TX})*0.6", hole.0, hole.0), hole.1.clone()), spot(TX, format!("{}+({TY}-{})*0.4", hole.1, hole.1)), end()),
    ];
    vec![
        Layer::new(Some(Ink::Mist), Some((Ink::Black, CONTOUR)), vec![outlined(tag)]),
        Layer::filled(Ink::Teal, vec![area(vec![circle(hole.clone(), "Height*0.12")])]),
        Layer::filled(Ink::Paper, vec![area(vec![circle(hole, "Height*0.06")])]),
        Layer::stroked(Ink::Teal, CONTOUR, vec![stroke(tether)]),
    ]
}

// R1 C3: one teal forked leader dividing into two rust dot anchors, with a horizontal rule for text. An end left of the middle mirrors the trunk and the fork to the left.
fn split_sprig(d: &Dim) -> Vec<Layer> {
    let left = format!("{TX}<Width*0.5");
    let (from, fork) = (format!("IF({left},Width,0)"), spot(format!("IF({left},Width*0.34,Width*0.66)"), h(0.5)));
    let upper = spot(TX, format!("{TY}+{SPRIG}"));
    let lower = spot(TX, format!("{TY}-{SPRIG}"));
    let legs = vec![
        stroke(polyline(&[spot(from, h(0.5)), fork.clone()])),
        stroke(polyline(&[fork.clone(), upper.clone()])),
        stroke(polyline(&[fork, lower.clone()])),
    ];
    let dots = Layer::filled(Ink::Rust, vec![area(vec![circle(upper, &d.px(ANCHOR))]), area(vec![circle(lower, &d.px(ANCHOR))])]);
    vec![Layer::stroked(Ink::Teal, LEADER, legs), dots, Layer::stroked(Ink::Black, RULE, vec![stroke(rule(&w(0.05), &w(0.6), &h(0.73)))])]
}

// R2 C1: an open teal circular ring attached diagonally to a floating cream note rectangle.
fn bay_aperture(d: &Dim) -> Vec<Layer> {
    let (left, top) = (w(0.33), h(0.46));
    let note = rectangle(&left, "0", "Width", &top);
    // The leader runs from the note's nearest place toward the middle of the ring, and stops at the ring. While the ring reaches the note there is no leader: it would run back into the note.
    let helpers = vec![
        ("A", format!("MAX({left},MIN(Width,{TX}))"), true),
        ("B", format!("MAX(0,MIN({top},{TY}))"), true),
        ("C", format!("MAX(SQRT(({TX}-Scratch.A2)*({TX}-Scratch.A2)+({TY}-Scratch.B2)*({TY}-Scratch.B2)),0.000001)"), true),
    ];
    let r = d.px(RING);
    let to = spot(
        format!("IF(Scratch.C2>{r},{TX}-{r}*({TX}-Scratch.A2)/Scratch.C2,Scratch.A2)"),
        format!("IF(Scratch.C2>{r},{TY}-{r}*({TY}-Scratch.B2)/Scratch.C2,Scratch.B2)"),
    );
    let tie = polyline(&[spot("Scratch.A2", "Scratch.B2"), to]);
    vec![
        Layer::new(Some(Ink::Paper), Some((Ink::Black, CONTOUR)), vec![outlined(note)]),
        Layer::stroked(Ink::Teal, CONTOUR, vec![stroke(vec![circle(end(), &r)])]),
        Layer::stroked(Ink::Teal, LEADER, vec![stroke(tie)]).with(helpers),
    ]
}

// R2 C2: a rust outlined diamond badge, cream center, suspended from a two-segment black leader.
fn net_float(_: &Dim) -> Vec<Layer> {
    let diamond =
        polygon(&[spot(NET_X, format!("{NET}*2")), spot(format!("{NET_X}+{NET}"), NET), spot(NET_X, "0"), spot(format!("{NET_X}-{NET}"), NET)]);
    // Across from the end to the diamond's middle line, then down to its top point (up to its bottom one when the end is below its middle).
    let leader = polyline(&[end(), spot(NET_X, TY), spot(NET_X, format!("IF({TY}>={NET},{NET}*2,0)"))]);
    vec![Layer::new(Some(Ink::Paper), Some((Ink::Rust, CONTOUR)), vec![outlined(diamond)]), Layer::stroked(Ink::Black, LEADER, vec![stroke(leader)])]
}

// R2 C3: a paper capsule with a single teal roundel at left end and two fine black guide strokes.
fn pearl_slip(_: &Dim) -> Vec<Layer> {
    let r = "MIN(Height*0.31,Width*0.5)";
    let (low, high, middle) = (format!("Height*0.5-{r}"), format!("Height*0.5+{r}"), h(0.5));
    let right = format!("Width-{r}");
    let capsule = vec![
        G::Move(r.to_owned(), low.clone()),
        G::Line(right.clone(), low.clone()),
        G::Arc { to: spot(right.clone(), high.clone()), via: spot("Width", middle.clone()) },
        G::Line(r.to_owned(), high),
        G::Arc { to: spot(r, low), via: spot("0", middle.clone()) },
    ];
    let strokes = vec![stroke(rule(&w(0.32), &w(0.89), &h(0.62))), stroke(rule(&w(0.32), &w(0.89), &h(0.38)))];
    vec![
        Layer::new(Some(Ink::Paper), Some((Ink::Black, CONTOUR)), vec![outlined(capsule)]),
        Layer::filled(Ink::Teal, vec![area(vec![circle(spot(w(0.153), middle), "MIN(Height*0.15,Width*0.1)")])]),
        Layer::stroked(Ink::Black, RULE, strokes),
    ]
}

/// The clipped corner of Crease Flag.
fn clip(d: &Dim) -> String {
    format!("MIN({},MIN(Width,Height)*0.25)", d.px(12.0))
}

// R3 C1: two overlapping rectangular rust and cream note flags with clipped upper corners and 1.5 px black keyline.
fn crease_flag(d: &Dim) -> Vec<Layer> {
    let c = clip(d);
    let flag = |left: &str, bottom: &str, right: &str, top: &str| {
        polygon(&[spot(left, bottom), spot(right, bottom), spot(right, format!("{top}-{c}")), spot(format!("{right}-{c}"), top), spot(left, top)])
    };
    vec![
        Layer::new(Some(Ink::Rust), Some((Ink::Black, LEADER)), vec![outlined(flag("0", &h(0.19), &w(0.79), "Height"))]),
        Layer::new(Some(Ink::Paper), Some((Ink::Black, LEADER)), vec![outlined(flag(&w(0.17), "0", "Width", &h(0.73)))]),
    ]
}

// R3 C2: an upright teal pin, small circular head and right-facing rectangular note attached flush near top.
fn marsh_post(d: &Dim) -> Vec<Layer> {
    let (r, half) = (d.px(HEAD), d.px(2.0));
    let head = spot(r.clone(), format!("Height-{r}"));
    let note = rectangle(&format!("2*{r}"), &h(0.53), "Width", &h(0.93));
    // The pin: its point is the end of the leader.
    let shaft = polygon(&[spot(format!("{}-{half}", head.0), head.1.clone()), end(), spot(format!("{}+{half}", head.0), head.1.clone())]);
    // The shaft and the head are paints of their own: filled in one shape, they would leave a hole where they cross.
    vec![
        Layer::new(Some(Ink::Paper), Some((Ink::Black, CONTOUR)), vec![outlined(note)]),
        Layer::filled(Ink::Teal, vec![area(shaft)]),
        Layer::filled(Ink::Teal, vec![area(vec![circle(head, &r)])]),
    ]
}

// R3 C3: a 3 px teal right square brace, short leader to an ink dot, two thin rules to its left.
fn cove_brace(d: &Dim) -> Vec<Layer> {
    let x = w(0.73);
    let brace = polyline(&[spot(w(0.6), "Height"), spot(x.clone(), "Height"), spot(x.clone(), "0"), spot(w(0.6), "0")]);
    // From the middle of the brace to an end beyond it, and from its foot or its head to one on the words' side, so that the leader crosses none of the words.
    let from = format!("IF({TX}>={x},Height*0.5,IF({TY}<Height*0.5,0,Height))");
    let leader = polyline(&[spot(x, from), end()]);
    let rules = vec![stroke(rule("0", &w(0.54), &h(0.66))), stroke(rule("0", &w(0.54), &h(0.34)))];
    vec![
        Layer::stroked(Ink::Teal, BOLD, vec![stroke(brace)]),
        Layer::stroked(Ink::Black, LEADER, vec![stroke(leader)]),
        anchor(d, Ink::Black, end()),
        Layer::stroked(Ink::Black, RULE, rules),
    ]
}

// ---- the shape ---------------------------------------------------------------------------------------------------------------------

/// The cell that holds an ink: the call and its value, as the formatting commands write a colour.
fn ink(ink: Ink) -> Cell {
    let (r, g, b) = ink.rgb();
    Cell::with_formula(&format!("RGB({r},{g},{b})"), Some(Value::from_text(&format!("#{r:02x}{g:02x}{b:02x}"))))
}

/// A length on paper in points, `pixels` recipe pixels.
fn paper(pixels: f64) -> Cell {
    Cell::constant(Value::from_text(&number_text(pixels * PIXEL))).with_unit("PT")
}

/// How many member shapes a design's callout has: none for one paint, which the callout draws and writes itself; one for each paint and one for the words when there are more.
pub(super) fn members(design: &Design, dim: &Dim) -> usize {
    let layers = (design.layers)(dim).len();
    if layers > 1 { layers.saturating_add(1) } else { 0 }
}

/// The cells of the paint of a layer on `sheet`: its fill, its line, and no effect a theme would give it.
fn paint(sheet: &mut Sheet, layer: &Layer) {
    let cells = &mut sheet.cells;
    put(cells, "FillPattern", plain(f64::from(u8::from(layer.fill.is_some()))));
    put(cells, "LinePattern", plain(f64::from(u8::from(layer.line.is_some()))));
    if let Some(colour) = layer.fill {
        put(cells, "FillForegnd", ink(colour));
    }
    if let Some((colour, width)) = layer.line {
        put(cells, "LineColor", ink(colour));
        put(cells, "LineWeight", paper(width));
    }
}

/// The cells a theme applied to the page would otherwise answer for the shape (`theme/style.rs`, the cells that hold `THEMEVAL()`), set as the root style has them: no gradient, shadow, rounded
/// corners or arrowheads, a round cap and no transparency. With the paint cells and the text colour set too, a theme changes nothing a design paints.
fn flat(sheet: &mut Sheet) {
    for name in [
        "ShdwPattern",
        "FillGradientEnabled",
        "LineGradientEnabled",
        "Rounding",
        "LineCap",
        "BeginArrow",
        "EndArrow",
        "LineColorTrans",
        "FillForegndTrans",
    ] {
        put(&mut sheet.cells, name, plain(0.0));
    }
}

/// The geometry sections of a layer.
fn sections(layer: &Layer) -> impl Iterator<Item = Section> + '_ {
    layer.paths.iter().enumerate().map(|(n, part)| {
        let mut section = flagged_section(u32::try_from(n).unwrap_or(u32::MAX), part.filled);
        put(&mut section.cells, "NoLine", plain(f64::from(u8::from(!part.stroked))));
        for (i, g) in part.rows.iter().enumerate() {
            section.append_row(geometry_row(u32::try_from(i + 1).unwrap_or(u32::MAX), g));
        }
        section
    })
}

/// The cells of `Scratch` row `IX` 1 that a layer's rows share, or `None` for none.
fn working(layer: &Layer) -> Option<Arc<diacraft_doc::Row>> {
    if layer.helpers.is_empty() {
        return None;
    }
    let cells = layer
        .helpers
        .iter()
        .map(|(name, text, is_length)| {
            (*name, if *is_length { length_formula(text, 0.0) } else { Cell::with_formula(text, Some(Value::from_text("0"))) })
        })
        .collect();
    Some(row(1, None, cells))
}

/// The pose cells of a member of the group `group`: the whole box of the group, as ties to its size.
fn member_sheet(group: u32, dim: &Dim) -> Sheet {
    let mut sheet = Sheet { links: Links { line: Some(0), fill: Some(0), text: Some(0) }, ..Sheet::default() };
    // A share of the group's size, as writes a member's ties.
    let tie = |cell: &str, share: &str, value: f64| length_formula(&format!("Sheet.{group}!{cell}*{share}"), value);
    let cells = &mut sheet.cells;
    put(cells, "PinX", tie("Width", "0.5", dim.width * 0.5));
    put(cells, "PinY", tie("Height", "0.5", dim.height * 0.5));
    put(cells, "Width", tie("Width", "1", dim.width));
    put(cells, "Height", tie("Height", "1", dim.height));
    put(cells, "LocPinX", length_formula("Width*0.5", dim.width * 0.5));
    put(cells, "LocPinY", length_formula("Height*0.5", dim.height * 0.5));
    for name in ["Angle", "FlipX", "FlipY", "ResizeMode"] {
        put(cells, name, plain(0.0));
    }
    sheet
}

/// The member (`id`) of a group callout `group` that paints `layer`: the whole box of the group, its end tied to the group's.
fn member(id: u32, group: u32, dim: &Dim, layer: &Layer) -> Shape {
    let mut sheet = member_sheet(group, dim);
    paint(&mut sheet, layer);
    flat(&mut sheet);
    let mut scratch = Section::new("Scratch", None);
    let tied = |cell: &str| length_formula(&format!("Sheet.{group}!Scratch.{cell}1"), 0.0);
    scratch.append_row(row(0, None, vec![("X", tied("X")), ("Y", tied("Y"))]));
    if let Some(working) = working(layer) {
        scratch.append_row(working);
    }
    sheet.push_section(Arc::new(scratch));
    for section in sections(layer) {
        sheet.push_section(Arc::new(section));
    }
    Shape { kind: ShapeType::Shape, sheet: Arc::new(sheet), ..Shape::new(id) }
}

/// The member (`id`) of a group callout `group` that holds the words, on top of the paints. It paints nothing, as a text box paints nothing: its one path is the rectangle of the text block, so that a
/// pointer meets it where the words are and meets the paints everywhere else.
fn words_member(id: u32, group: u32, dim: &Dim, design: &Design, words: Option<Arc<Text>>) -> Shape {
    let mut sheet = member_sheet(group, dim);
    put(&mut sheet.cells, "FillPattern", plain(0.0));
    put(&mut sheet.cells, "LinePattern", plain(0.0));
    flat(&mut sheet);
    text_cells(&mut sheet, design, dim);
    let at = (design.text)(dim);
    let mut outline = flagged_section(0, true);
    for (i, g) in rectangle(&at.left, &at.bottom, &at.right, &at.top).iter().enumerate() {
        outline.append_row(geometry_row(u32::try_from(i + 1).unwrap_or(u32::MAX), g));
    }
    sheet.push_section(Arc::new(outline));
    Shape { kind: ShapeType::Shape, sheet: Arc::new(sheet), text: words, ..Shape::new(id) }
}

/// The callout `shape`, whose pose, tip, `User` rows, connection points and words are on it already, with the drawing of `design`: the cells of its text and its paints. A design of one paint draws on
/// the callout itself; one of more makes the callout a group with a member for each paint and one for the words, with the `ID`s after the callout's.
pub(super) fn dress(mut shape: Shape, design: &Design, dim: &Dim) -> Shape {
    let layers = (design.layers)(dim);
    let id = shape.id;
    let words = shape.text.take();
    let sheet = Arc::make_mut(&mut shape.sheet);
    flat(sheet);
    if let [only] = layers.as_slice() {
        text_cells(sheet, design, dim);
        shape.text = words;
        paint(sheet, only);
        if let Some(working) = working(only)
            && let Some(scratch) = sheet.sections.iter_mut().find(|s| s.name.as_str() == "Scratch")
        {
            Arc::make_mut(scratch).append_row(working);
        }
        for section in sections(only) {
            sheet.push_section(Arc::new(section));
        }
        return shape;
    }
    // A group draws nothing of its own, and typing on it goes to the member on top, which holds the words.
    put(&mut sheet.cells, "FillPattern", plain(0.0));
    put(&mut sheet.cells, "LinePattern", plain(0.0));
    put(&mut sheet.cells, "IsTextEditTarget", plain(0.0));
    // The members' `ID`s are the ones after the callout's: its maker keeps them free.
    let member_id = |n: usize| u32::try_from(n).ok().and_then(|n| id.checked_add(n)).and_then(|n| n.checked_add(1)).unwrap_or(u32::MAX);
    let mut members: Vec<Arc<Shape>> = layers.iter().enumerate().map(|(n, layer)| Arc::new(member(member_id(n), id, dim, layer))).collect();
    members.push(Arc::new(words_member(member_id(layers.len()), id, dim, design, words)));
    // The members are the group's from the start: a new list of a new shape.
    Shape { kind: ShapeType::Group, children: ShapeList::from_vec(members), ..shape }
}

/// The cells of the design's text: the block, no margin of its own (the block is inset already), where the words sit in it and their ink.
fn text_cells(sheet: &mut Sheet, design: &Design, dim: &Dim) {
    let at = (design.text)(dim);
    let cells = &mut sheet.cells;
    let formula = |text: String| length_formula(&text, 0.0);
    put(cells, "TxtWidth", formula(format!("({})-({})", at.right, at.left)));
    put(cells, "TxtHeight", formula(format!("({})-({})", at.top, at.bottom)));
    put(cells, "TxtPinX", formula(format!("(({})+({}))*0.5", at.left, at.right)));
    put(cells, "TxtPinY", formula(format!("(({})+({}))*0.5", at.bottom, at.top)));
    put(cells, "TxtLocPinX", formula("TxtWidth*0.5".to_owned()));
    put(cells, "TxtLocPinY", formula("TxtHeight*0.5".to_owned()));
    for margin in ["LeftMargin", "RightMargin", "TopMargin", "BottomMargin"] {
        put(cells, margin, length(0.0).with_unit("PT"));
    }
    put(cells, "VerticalAlign", plain(if at.sits { 2.0 } else { 1.0 }));
    // The text's colour is a value and not the call that makes it, in capitals: the `.odg` writer cannot add a text cell that holds a formula to a drawing read from an `.odg`, and checks what it
    // wrote against a reading that gives a colour in capitals.
    let (r, g, b) = design.ink.rgb();
    let colour = Cell::constant(Value::from_text(&format!("#{r:02X}{g:02X}{b:02X}")));
    let mut characters = Section::new("Character", None);
    characters.append_row(row(0, None, vec![("Color", colour)]));
    sheet.push_section(Arc::new(characters));
}
