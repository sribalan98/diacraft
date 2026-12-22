//! The 24 border and title designs of collection A, in the order of the two boards (twelve a board, read across and then down). Each is DiaCraft's own design, drawn here as shapes: a frame
//! 18 logical units (6 % of the shorter side) in from the page, plates and ornaments placed as shares of the frame's width and in logical units, and one box for the title words. A perimeter
//! is 2 units wide and an inner rule 1 unit, unless the design's recipe says otherwise. **Nothing is traced from a picture.**
//! `docs/design/decorative-sets/0.2.6/page-decoration-implementation.md` names, for each design, the board and the place it was drawn from.

use super::kit::{
    across, boxed, capsule, down, edged, high, outlined, p, polygon, polyline, rectangle, rounded, solid, stroke, strokes, units, wide,
};
use super::shape::{Co, Frame, Ink, Len, Path, Piece, Seg, TitleBox, at, past};
use super::{Design, Ground};

use Ink::{Black, Mist, Ochre, Paper, Rust, Teal};

/// How far the frame stands in from the page's edges, in units: 6 % of the shorter side of the logical page.
pub(super) const MARGIN: f64 = 18.0;
/// The height of a title plate, in units.
const BAND: f64 = 28.0;

const LEFT: u8 = 0;
const CENTRE: u8 = 1;

pub(super) static BORDERS: [Design; 24] = [
    border("harbor-docket", "Harbor Docket", &[Paper, Teal, Black, Rust, Mist, Ochre], harbor_docket, harbor_docket_title),
    border("folded-current", "Folded Current", &[Paper, Teal, Mist, Black, Rust, Ochre], folded_current, folded_current_title),
    border("reed-ledger", "Reed Ledger", &[Paper, Mist, Teal, Black, Rust, Ochre], reed_ledger, reed_ledger_title),
    border("beacon-notch", "Beacon Notch", &[Paper, Rust, Black, Mist, Ochre], beacon_notch, beacon_notch_title),
    border("mooring-plate", "Mooring Plate", &[Paper, Teal, Mist, Black, Rust], mooring_plate, mooring_plate_title),
    border("slipcase-rule", "Slipcase Rule", &[Paper, Black, Rust, Mist, Ochre], slipcase_rule, slipcase_rule_title),
    border("narrows-tab", "Narrows Tab", &[Paper, Teal, Mist], narrows_tab, narrows_tab_title),
    border("sextant-corners", "Sextant Corners", &[Paper, Teal, Black, Mist, Ochre], sextant_corners, sextant_corners_title),
    border("mudflat-ribbon", "Mudflat Ribbon", &[Paper, Mist, Black, Rust], mudflat_ribbon, mudflat_ribbon_title),
    border("tapered-quill", "Tapered Quill", &[Paper, Rust, Black, Mist, Ochre], tapered_quill, tapered_quill_title),
    border("pond-gate", "Pond Gate", &[Paper, Teal, Mist], pond_gate, pond_gate_title),
    border("cairn-margin", "Cairn Margin", &[Paper, Black, Teal, Mist, Rust], cairn_margin, cairn_margin_title),
    border("ferry-ticket", "Ferry Ticket", &[Paper, Mist, Teal], ferry_ticket, ferry_ticket_title),
    border("sea-glass-rail", "Sea Glass Rail", &[Paper, Mist, Teal, Black, Rust, Ochre], sea_glass_rail, sea_glass_rail_title),
    border("tidal-index", "Tidal Index", &[Paper, Teal, Black, Rust, Mist, Ochre], tidal_index, tidal_index_title),
    border("dockside-seal", "Dockside Seal", &[Paper, Teal, Mist], dockside_seal, dockside_seal_title),
    border("bamboo-bend", "Bamboo Bend", &[Paper, Rust, Teal, Mist, Ochre], bamboo_bend, bamboo_bend_title),
    border("cliff-register", "Cliff Register", &[Paper, Teal, Mist], cliff_register, cliff_register_title),
    border("ink-moor", "Ink Moor", &[Paper, Black, Mist, Rust, Ochre], ink_moor, ink_moor_title),
    border("loam-saddle", "Loam Saddle", &[Paper, Rust, Black, Ochre, Mist], loam_saddle, loam_saddle_title),
    border("needle-bay", "Needle Bay", &[Paper, Teal, Mist], needle_bay, needle_bay_title),
    border("harbor-sill", "Harbor Sill", &[Paper, Mist, Black, Rust, Ochre], harbor_sill, harbor_sill_title),
    border("salt-cartouche", "Salt Cartouche", &[Paper, Teal, Mist], salt_cartouche, salt_cartouche_title),
    border("paper-anchorage", "Paper Anchorage", &[Paper, Black, Mist, Teal, Rust, Ochre], paper_anchorage, paper_anchorage_title),
];

/// The two ends of the gate in the top of Pond Gate's frame, as shares of its width.
const GATE: (f64, f64) = (0.418, 0.585);

/// The top of Cairn Margin's tab and corners, in units down the page.
const CAIRN_CORNERS: f64 = MARGIN + 12.0;

/// The two ends of the gap in the top of Needle Bay's frame, as shares of its width.
const BAY: (f64, f64) = (0.334, 0.669);

/// The two ends of the gap in the bottom of Paper Anchorage's frame, as shares of its width.
const ANCHORAGE: (f64, f64) = (0.235, 0.771);

/// The place at the share `f` of the frame's width.
const fn along(f: f64) -> Len {
    Len::new(f, 0.0, MARGIN * (1.0 - 2.0 * f))
}

/// A width of the share `f` of the frame's width.
const fn span(f: f64) -> Len {
    Len::new(f, 0.0, -2.0 * MARGIN * f)
}

/// The right edge of the frame.
const fn right_edge() -> Len {
    Len::new(1.0, 0.0, -MARGIN)
}

/// The bottom edge of the frame.
const fn bottom_edge() -> Len {
    Len::new(0.0, 1.0, -MARGIN)
}

/// The frame itself.
fn frame_box() -> Frame {
    boxed(units(MARGIN), units(MARGIN), span(1.0), high(1.0).minus(units(2.0 * MARGIN)))
}

/// The rectangular frame, stroked `width` units in `ink`.
fn frame(ink: Ink, width: f64) -> Piece {
    stroke(frame_box(), ink, width, rectangle())
}

const fn title(frame: Frame, ink: Ink, align: u8) -> TitleBox {
    TitleBox { frame, ink, align }
}

/// A border design with its frame and plates (`draw`) and the box its title stands in.
const fn border(id: &'static str, name: &'static str, inks: &'static [Ink], draw: fn() -> Vec<Piece>, words: fn() -> TitleBox) -> Design {
    Design { id, name, inks, ground: Ground::Paper, draw, title: Some(words) }
}

// ---- 1 to 12: the first board ------------------------------------------------------------------------------------------------------

fn harbor_plate() -> Frame {
    boxed(units(MARGIN), units(MARGIN - 9.0), span(0.56), units(26.0))
}

fn harbor_docket() -> Vec<Piece> {
    vec![frame(Black, 2.0), solid(harbor_plate(), Teal, rectangle())]
}

fn harbor_docket_title() -> TitleBox {
    title(harbor_plate(), Paper, LEFT)
}

fn current_ribbon() -> Frame {
    boxed(along(0.143), units(MARGIN - 16.0), span(0.724), units(26.0))
}

fn folded_current() -> Vec<Piece> {
    let fold_top = units(MARGIN - 16.0 + 26.0);
    let fold = |left: Len, points: [(Co, Co); 3]| solid(boxed(left, fold_top, units(22.0), units(12.0)), Black, polygon(&points));
    let ribbon = polygon(&[p(0.0, 0.0), p(1.0, 0.0), (past(1.0, -12.0), at(0.5)), p(1.0, 1.0), p(0.0, 1.0), (past(0.0, 12.0), at(0.5))]);
    vec![
        frame(Teal, 2.0),
        fold(along(0.143), [p(0.0, 0.0), p(1.0, 0.0), p(1.0, 1.0)]),
        fold(along(0.867).minus(units(22.0)), [p(0.0, 0.0), p(1.0, 0.0), p(0.0, 1.0)]),
        outlined(current_ribbon(), Paper, Black, 1.0, ribbon),
    ]
}

fn folded_current_title() -> TitleBox {
    title(current_ribbon(), Black, CENTRE)
}

fn ledger_foot() -> Frame {
    boxed(units(MARGIN + 6.0), bottom_edge().minus(units(26.0)), wide(1.0).minus(units(2.0 * MARGIN + 6.0)), units(26.0))
}

fn reed_ledger() -> Vec<Piece> {
    let spine = boxed(units(MARGIN), units(MARGIN), units(6.0), high(1.0).minus(units(2.0 * MARGIN)));
    vec![frame(Black, 1.0), solid(spine, Teal, rectangle()), outlined(ledger_foot(), Mist, Black, 1.0, rectangle())]
}

fn reed_ledger_title() -> TitleBox {
    title(ledger_foot(), Black, LEFT)
}

fn beacon_plate() -> Frame {
    boxed(along(0.265), bottom_edge().minus(units(16.0)), span(0.47), units(24.0))
}

fn beacon_notch() -> Vec<Piece> {
    let octagon = polygon(&[
        (past(0.0, 30.0), at(0.0)),
        (past(1.0, -30.0), at(0.0)),
        (at(1.0), past(0.0, 30.0)),
        (at(1.0), past(1.0, -30.0)),
        (past(1.0, -30.0), at(1.0)),
        (past(0.0, 30.0), at(1.0)),
        (at(0.0), past(1.0, -30.0)),
        (at(0.0), past(0.0, 30.0)),
    ]);
    vec![stroke(frame_box(), Black, 2.0, octagon), solid(beacon_plate(), Rust, rectangle())]
}

fn beacon_notch_title() -> TitleBox {
    title(beacon_plate(), Paper, CENTRE)
}

fn mooring_cartouche() -> Frame {
    boxed(along(0.24), units(MARGIN - 14.0), span(0.52), units(BAND))
}

fn mooring_plate() -> Vec<Piece> {
    let rivet = |left: Len| {
        let circle = Path { segments: vec![Seg::Circle { x: at(0.5), y: at(0.5), radius: 0.5 }], filled: true, stroked: false };
        solid(boxed(left, units(MARGIN - 5.0), units(10.0), units(10.0)), Paper, circle)
    };
    let mut plate = capsule(BAND / 2.0);
    plate.stroked = false;
    vec![frame(Teal, 2.0), solid(mooring_cartouche(), Teal, plate), rivet(along(0.24).plus(units(15.0))), rivet(along(0.76).minus(units(25.0)))]
}

fn mooring_plate_title() -> TitleBox {
    let words = boxed(along(0.24).plus(units(28.0)), units(MARGIN - 14.0), span(0.52).minus(units(56.0)), units(BAND));
    title(words, Paper, CENTRE)
}

fn slipcase_knockout() -> Frame {
    boxed(wide(0.5), units(MARGIN + 18.0), wide(0.5).minus(units(38.0)), units(26.0))
}

fn slipcase_rule() -> Vec<Piece> {
    let inner =
        boxed(units(MARGIN + 8.0), units(MARGIN + 8.0), wide(1.0).minus(units(2.0 * (MARGIN + 8.0))), high(1.0).minus(units(2.0 * (MARGIN + 8.0))));
    vec![frame(Black, 1.0), stroke(inner, Black, 1.0, rectangle()), outlined(slipcase_knockout(), Paper, Black, 1.0, rectangle())]
}

fn slipcase_rule_title() -> TitleBox {
    title(slipcase_knockout(), Black, CENTRE)
}

fn narrows_tab() -> Vec<Piece> {
    let step = past(0.0, 24.0);
    let outline =
        polygon(&[(at(0.0), step), (at(0.148), step), p(0.148, 0.0), p(0.385, 0.0), (at(0.385), step), (at(1.0), step), p(1.0, 1.0), p(0.0, 1.0)]);
    vec![stroke(frame_box(), Teal, 2.0, outline)]
}

fn narrows_tab_title() -> TitleBox {
    title(boxed(along(0.148), units(MARGIN), span(0.237), units(24.0)), Black, CENTRE)
}

/// The four corners of a frame whose top is `top` units down: legs of `leg` units, `ink`, `width` units wide.
fn corner_marks(top: f64, leg: f64, ink: Ink, width: f64) -> Vec<Piece> {
    let size = units(leg);
    let right = right_edge().minus(size);
    let bottom = bottom_edge().minus(size);
    let mark = |left: Len, top: Len, points: [(Co, Co); 3]| stroke(boxed(left, top, size, size), ink, width, polyline(&points));
    vec![
        mark(units(MARGIN), units(top), [p(0.0, 1.0), p(0.0, 0.0), p(1.0, 0.0)]),
        mark(right, units(top), [p(0.0, 0.0), p(1.0, 0.0), p(1.0, 1.0)]),
        mark(right, bottom, [p(1.0, 0.0), p(1.0, 1.0), p(0.0, 1.0)]),
        mark(units(MARGIN), bottom, [p(0.0, 0.0), p(0.0, 1.0), p(1.0, 1.0)]),
    ]
}

fn sextant_rules() -> Frame {
    boxed(along(0.154), bottom_edge().minus(units(BAND)), span(0.692), units(BAND))
}

fn sextant_corners() -> Vec<Piece> {
    let mut pieces = corner_marks(MARGIN, 36.0, Black, 3.0);
    let rules = strokes(&[vec![p(0.0, 0.0), p(1.0, 0.0)], vec![p(0.0, 1.0), p(1.0, 1.0)]]);
    pieces.push(stroke(sextant_rules(), Teal, 1.0, rules));
    pieces
}

fn sextant_corners_title() -> TitleBox {
    title(sextant_rules(), Black, CENTRE)
}

fn mudflat_header() -> Frame {
    boxed(units(MARGIN), units(MARGIN), span(1.0), units(BAND))
}

fn mudflat_ribbon() -> Vec<Piece> {
    let ribbon = polygon(&[p(0.0, 0.0), p(1.0, 0.0), (past(1.0, -24.0), at(0.5)), p(1.0, 1.0), p(0.0, 1.0)]);
    vec![frame(Black, 1.5), outlined(mudflat_header(), Mist, Black, 1.0, ribbon)]
}

fn mudflat_ribbon_title() -> TitleBox {
    title(boxed(units(MARGIN), units(MARGIN), span(1.0).minus(units(24.0)), units(BAND)), Black, LEFT)
}

fn quill_banner() -> Frame {
    boxed(units(MARGIN), bottom_edge().minus(units(BAND)), span(0.485), units(BAND))
}

fn tapered_quill() -> Vec<Piece> {
    let banner = polygon(&[p(0.0, 0.0), (past(1.0, -22.0), at(0.0)), p(1.0, 0.5), (past(1.0, -22.0), at(1.0)), p(0.0, 1.0)]);
    vec![frame(Black, 1.5), solid(quill_banner(), Rust, banner)]
}

fn tapered_quill_title() -> TitleBox {
    title(boxed(units(MARGIN), bottom_edge().minus(units(BAND)), span(0.485).minus(units(22.0)), units(BAND)), Paper, LEFT)
}

fn pond_gate() -> Vec<Piece> {
    let open = polyline(&[p(GATE.1, 0.0), p(1.0, 0.0), p(1.0, 1.0), p(0.0, 1.0), p(0.0, 0.0), p(GATE.0, 0.0)]);
    let cap = |share: f64| {
        let circle = Path { segments: vec![Seg::Circle { x: at(0.5), y: at(0.5), radius: 0.5 }], filled: true, stroked: false };
        solid(boxed(along(share).minus(units(7.0)), units(MARGIN - 7.0), units(14.0), units(14.0)), Teal, circle)
    };
    vec![stroke(frame_box(), Teal, 2.0, open), cap(GATE.0), cap(GATE.1)]
}

fn pond_gate_title() -> TitleBox {
    title(boxed(along(GATE.0), units(MARGIN - 14.0), span(GATE.1 - GATE.0), units(BAND)), Black, CENTRE)
}

fn cairn_margin() -> Vec<Piece> {
    let mut pieces = corner_marks(CAIRN_CORNERS, 40.0, Black, 3.0);
    // The stepped tab: shares of its box across, and 12 of its 26 units down for the step.
    let step = past(0.0, 12.0);
    let (a, b) = ((0.359 - 0.257) / 0.489, (0.641 - 0.257) / 0.489);
    let tab = polygon(&[p(0.0, 1.0), (at(0.0), step), (at(a), step), p(a, 0.0), p(b, 0.0), (at(b), step), (at(1.0), step), p(1.0, 1.0)]);
    pieces.push(stroke(boxed(along(0.257), units(MARGIN), span(0.489), units(26.0)), Teal, 2.0, tab));
    pieces
}

fn cairn_margin_title() -> TitleBox {
    title(boxed(along(0.359), units(MARGIN), span(0.282), units(26.0)), Black, CENTRE)
}

// ---- 13 to 24: the second board -----------------------------------------------------------------------------------------------------

fn ticket_band() -> Frame {
    boxed(units(MARGIN), units(MARGIN), span(1.0), units(BAND))
}

fn ferry_ticket() -> Vec<Piece> {
    const NOTCH: f64 = 20.0;
    let (above, below) = (past(0.5, -NOTCH), past(0.5, NOTCH));
    let segments = vec![
        Seg::Move(at(0.0), at(0.0)),
        Seg::Line(at(1.0), at(0.0)),
        Seg::Line(at(1.0), above),
        Seg::Arc { to: (at(1.0), below), via: (past(1.0, -NOTCH), at(0.5)) },
        Seg::Line(at(1.0), at(1.0)),
        Seg::Line(at(0.0), at(1.0)),
        Seg::Line(at(0.0), below),
        Seg::Arc { to: (at(0.0), above), via: (past(0.0, NOTCH), at(0.5)) },
        Seg::Line(at(0.0), at(0.0)),
    ];
    let outline = Path { segments, filled: false, stroked: true };
    let band = edged(ticket_band(), Mist, Teal, 2.0, rectangle(), polyline(&[p(0.0, 1.0), p(1.0, 1.0)]));
    vec![band, stroke(frame_box(), Teal, 2.0, outline)]
}

fn ferry_ticket_title() -> TitleBox {
    title(ticket_band(), Black, CENTRE)
}

fn rail_panel() -> Frame {
    boxed(along(0.07), units(MARGIN + 12.0), span(0.86), units(BAND))
}

fn sea_glass_rail() -> Vec<Piece> {
    // The rails run 6 units past the thin rules, above and below.
    let rail = |left: Len| stroke(boxed(left, units(MARGIN - 6.0), units(3.0), high(1.0).minus(units(2.0 * (MARGIN - 6.0)))), Teal, 3.0, down());
    let rule = |top: Len| stroke(boxed(units(MARGIN), top.minus(units(0.5)), span(1.0), units(1.0)), Black, 1.0, across());
    vec![
        rail(units(MARGIN - 1.5)),
        rail(right_edge().minus(units(1.5))),
        rule(units(MARGIN)),
        rule(bottom_edge()),
        solid(rail_panel(), Mist, rectangle()),
    ]
}

fn sea_glass_rail_title() -> TitleBox {
    title(rail_panel(), Black, CENTRE)
}

fn tidal_index() -> Vec<Piece> {
    // The tab's lower left corner is cut at 30 units.
    let tab = polygon(&[p(0.0, 0.0), p(1.0, 0.0), p(1.0, 1.0), (past(0.0, 30.0), at(1.0))]);
    let place = boxed(along(0.475), units(MARGIN), span(0.525), units(BAND));
    vec![frame(Black, 1.0), solid(place, Teal, tab)]
}

fn tidal_index_title() -> TitleBox {
    let words = boxed(along(0.475).plus(units(30.0)), units(MARGIN), span(0.525).minus(units(30.0)), units(BAND));
    title(words, Paper, CENTRE)
}

/// The nameplate of Dockside Seal: 10 units to the right of the disc, to 88 % of the frame.
fn seal_plate() -> Frame {
    let left = wide(0.5).plus(units(22.0));
    boxed(left, bottom_edge().minus(units(36.0)), along(0.88).minus(left), units(24.0))
}

fn dockside_seal() -> Vec<Piece> {
    let disc = Path { segments: vec![Seg::Circle { x: at(0.5), y: at(0.5), radius: 0.5 }], filled: true, stroked: false };
    // The disc is in the middle of the page's width.
    let disc_box = boxed(wide(0.5).minus(units(12.0)), bottom_edge().minus(units(36.0)), units(24.0), units(24.0));
    vec![frame(Teal, 1.0), solid(disc_box, Teal, disc), solid(seal_plate(), Teal, rectangle())]
}

fn dockside_seal_title() -> TitleBox {
    title(seal_plate(), Paper, CENTRE)
}

fn bamboo_bar() -> Frame {
    boxed(units(MARGIN), units(MARGIN), span(0.46), units(BAND))
}

fn bamboo_bend() -> Vec<Piece> {
    const R: f64 = 12.0;
    let outline = Path { segments: rounded(R), filled: false, stroked: true };
    let inset = R * (1.0 - std::f64::consts::FRAC_1_SQRT_2);
    let segments = vec![
        Seg::Move(past(0.0, R), at(0.0)),
        Seg::Line(at(1.0), at(0.0)),
        Seg::Line(at(1.0), at(1.0)),
        Seg::Line(at(0.0), at(1.0)),
        Seg::Line(at(0.0), past(0.0, R)),
        Seg::Arc { to: (past(0.0, R), at(0.0)), via: (past(0.0, inset), past(0.0, inset)) },
    ];
    vec![stroke(frame_box(), Teal, 2.0, outline), solid(bamboo_bar(), Rust, Path { segments, filled: true, stroked: false })]
}

fn bamboo_bend_title() -> TitleBox {
    title(bamboo_bar(), Paper, LEFT)
}

fn register_field() -> Frame {
    boxed(units(MARGIN), units(MARGIN), span(0.62), units(BAND))
}

fn cliff_register() -> Vec<Piece> {
    let (x, y) = (past(0.0, BAND), past(0.0, 12.0));
    let step = || polygon(&[(x, at(0.0)), p(1.0, 0.0), p(1.0, 1.0), p(0.0, 1.0), (at(0.0), y), (x, y)]);
    vec![stroke(frame_box(), Teal, 2.0, step()), outlined(register_field(), Paper, Teal, 2.0, step())]
}

fn cliff_register_title() -> TitleBox {
    title(boxed(units(MARGIN + BAND), units(MARGIN), span(0.62).minus(units(BAND)), units(BAND)), Black, LEFT)
}

fn moor_block() -> Frame {
    boxed(along(0.6), bottom_edge().minus(units(BAND)), span(0.4), units(BAND))
}

fn ink_moor() -> Vec<Piece> {
    vec![frame(Black, 2.0), solid(moor_block(), Black, rectangle())]
}

fn ink_moor_title() -> TitleBox {
    title(moor_block(), Paper, CENTRE)
}

fn saddle() -> Frame {
    boxed(along(0.246), units(MARGIN - 4.0), span(0.508), units(BAND))
}

fn loam_saddle() -> Vec<Piece> {
    let trapezoid = polygon(&[p(0.0, 0.0), p(1.0, 0.0), p(0.874, 1.0), p(0.13, 1.0)]);
    vec![frame(Black, 1.0), solid(saddle(), Rust, trapezoid)]
}

fn loam_saddle_title() -> TitleBox {
    title(saddle(), Paper, CENTRE)
}

fn needle_bay() -> Vec<Piece> {
    let open = polyline(&[p(BAY.1, 0.0), p(1.0, 0.0), p(1.0, 1.0), p(0.0, 1.0), p(0.0, 0.0), p(BAY.0, 0.0)]);
    let finial = |share: f64| {
        let diamond = polygon(&[p(0.0, 0.5), p(0.5, 0.0), p(1.0, 0.5), p(0.5, 1.0)]);
        solid(boxed(along(share).minus(units(8.0)), units(MARGIN - 6.0), units(16.0), units(12.0)), Teal, diamond)
    };
    vec![stroke(frame_box(), Teal, 2.0, open), finial(BAY.0), finial(BAY.1)]
}

fn needle_bay_title() -> TitleBox {
    title(boxed(along(BAY.0).plus(units(8.0)), units(MARGIN - 14.0), span(BAY.1 - BAY.0).minus(units(16.0)), units(BAND)), Black, CENTRE)
}

/// The title cell of Harbor Sill, on the 5-unit sill.
fn sill_cell() -> Frame {
    boxed(along(0.14), bottom_edge().minus(units(5.0 + BAND)), span(0.72), units(BAND))
}

fn harbor_sill() -> Vec<Piece> {
    let sill = boxed(units(MARGIN), bottom_edge().minus(units(5.0)), span(1.0), units(5.0));
    vec![frame(Black, 1.0), solid(sill, Black, rectangle()), outlined(sill_cell(), Mist, Black, 1.0, rectangle())]
}

fn harbor_sill_title() -> TitleBox {
    title(sill_cell(), Black, CENTRE)
}

fn salt_capsule() -> Frame {
    boxed(along(0.213), units(MARGIN - 12.0), span(0.574), units(24.0))
}

fn salt_cartouche() -> Vec<Piece> {
    let outline = Path { segments: rounded(16.0), filled: false, stroked: true };
    vec![stroke(frame_box(), Teal, 2.0, outline), outlined(salt_capsule(), Paper, Teal, 2.0, capsule(12.0))]
}

fn salt_cartouche_title() -> TitleBox {
    title(salt_capsule(), Black, CENTRE)
}

fn paper_anchorage() -> Vec<Piece> {
    let open = polyline(&[p(ANCHORAGE.0, 1.0), p(0.0, 1.0), p(0.0, 0.0), p(1.0, 0.0), p(1.0, 1.0), p(ANCHORAGE.1, 1.0)]);
    // The brackets open towards the title between them: from 20 units above the frame's foot to 10 below it, 12 units wide.
    let bracket = |left: Len, points: [(Co, Co); 4]| {
        stroke(boxed(left, bottom_edge().minus(units(20.0)), units(12.0), units(30.0)), Teal, 3.0, polyline(&points))
    };
    vec![
        stroke(frame_box(), Black, 2.0, open),
        bracket(along(ANCHORAGE.0), [p(1.0, 0.0), p(0.0, 0.0), p(0.0, 1.0), p(1.0, 1.0)]),
        bracket(along(ANCHORAGE.1).minus(units(12.0)), [p(0.0, 0.0), p(1.0, 0.0), p(1.0, 1.0), p(0.0, 1.0)]),
    ]
}

fn paper_anchorage_title() -> TitleBox {
    let words = boxed(
        along(ANCHORAGE.0).plus(units(12.0)),
        bottom_edge().minus(units(14.0)),
        span(ANCHORAGE.1 - ANCHORAGE.0).minus(units(24.0)),
        units(BAND),
    );
    title(words, Black, CENTRE)
}
