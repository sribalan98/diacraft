//! The pictograms (S-R4, S-R7, S-R8): a row of ten figures (Star: five) of one glyph, a share of them in the highlight colour.
//!
//! The rules are the spec's (a group of one member per figure, each drawing its master's Tabler Icons outline scaled to fit, centred, the
//! set's stroke alone with round ends), `Data 1` times the figures are lit, `User.Lit` (a share that is not a whole
//! number of figures lights the next figure in part, `User.Part`) and h084: the one handle writes `Data 1` and `Data 2` in one step.

use std::sync::Arc;

use diacraft_doc::{Cell, CellName, Row, Section, Value};

use super::kit::{self, GROUP, Look};
use crate::iconset::IconSeg;
use crate::stencil::family_general::figure::{E, Facts, Member, Pen, f, h};
use crate::stencil::family_icons::art::{Art, Glyph, Pair, Place, Run};
use crate::stencil::family_icons::build::{Fit, bounds, closes};
use crate::stencil::icon_data::tabler;
use crate::stencil::{MAX_ROWS, number_text};

/// The EV Four-Wheeler's glyph: the car with the bolt above its roof at the right (M18: "`car` with `bolt`, combined by DiaCraft").
static CAR_AND_BOLT: Pair = Pair {
    first: &tabler::CAR,
    first_at: Place { scale: 1.0, x: 0.0, y: 0.0 },
    second: &tabler::BOLT,
    second_at: Place { scale: 0.5, x: 0.5, y: 0.5 },
};

/// Half the length of the line a dot is drawn as, in shares of the square.
const POINT: f64 = 5e-4;
/// Two points this close, as shares of the square, are one.
const SAME: f64 = 1e-9;

const FIGURE_NAMES: [&str; 10] =
    ["Figure 1", "Figure 2", "Figure 3", "Figure 4", "Figure 5", "Figure 6", "Figure 7", "Figure 8", "Figure 9", "Figure 10"];

/// The glyph each master draws (M18).
fn art_of(id: &str) -> Option<Art> {
    let def = match id {
        "pictogram.man" => &tabler::MAN,
        "pictogram.woman" => &tabler::WOMAN,
        "pictogram.child" => &tabler::MOOD_KID,
        "pictogram.specially-abled-person" => &tabler::DISABLED,
        "pictogram.star" => &tabler::STAR,
        "pictogram.tree" => &tabler::TREE,
        "pictogram.drop" => &tabler::DROPLET,
        "pictogram.crop" => &tabler::PLANT,
        "pictogram.meal" => &tabler::TOOLS_KITCHEN_2,
        "pictogram.house" => &tabler::HOME,
        "pictogram.building" => &tabler::BUILDING,
        "pictogram.world" => &tabler::WORLD,
        "pictogram.graduation-cap" => &tabler::SCHOOL,
        "pictogram.money" => &tabler::CASH,
        "pictogram.two-wheeler" => &tabler::MOTORBIKE,
        "pictogram.four-wheeler" => &tabler::CAR,
        "pictogram.ev-four-wheeler" => return Some(Art::Pair(&CAR_AND_BOLT)),
        "pictogram.delivery-truck" => &tabler::TRUCK_DELIVERY,
        "pictogram.aeroplane" => &tabler::PLANE,
        "pictogram.tablet" => &tabler::DEVICE_TABLET,
        "pictogram.laptop" => &tabler::DEVICE_LAPTOP,
        "pictogram.mobile" => &tabler::DEVICE_MOBILE,
        "pictogram.injection" => &tabler::VACCINE,
        "pictogram.medical-kit" => &tabler::FIRST_AID_KIT,
        _ => return None,
    };
    Some(Art::Tabler(def))
}

/// How many figures a master's row holds (S-R4): ten, and five for Star.
pub(super) fn figures(id: &str) -> usize {
    if id == "pictogram.star" { 5 } else { 10 }
}

/// The runs of a glyph to draw: a closed run no wider and no taller than the stroke (a dot) becomes a short line across its middle.
fn drawn_runs(glyph: &Glyph) -> Vec<Run> {
    glyph
        .runs
        .iter()
        .map(|run| {
            let dot = closes(run)
                && bounds(std::slice::from_ref(run)).is_some_and(|b| b.width() <= glyph.stroke + SAME && b.height() <= glyph.stroke + SAME);
            match bounds(std::slice::from_ref(run)).filter(|_| dot) {
                Some(b) => {
                    let c = b.center();
                    Run { start: (c.x - POINT, c.y), segs: vec![IconSeg::Line(c.x + POINT, c.y)] }
                }
                None => run.clone(),
            }
        })
        .collect()
}

/// A cell of an x: a number, or that number held left of `limit` (a formula) for the lit part of a figure.
fn x_cell(x: f64, limit: Option<&str>) -> Cell {
    match limit {
        None => Cell::constant(Value::from_text(&number_text(x))),
        Some(limit) => Cell::with_formula(&format!("MIN({},{limit})", number_text(x)), None),
    }
}

fn y_cell(y: f64) -> Cell {
    Cell::constant(Value::from_text(&number_text(y)))
}

/// A row of a section: its index, type and cells.
fn row(ix: usize, kind: &str, made: Vec<(&'static str, Cell)>) -> Arc<Row> {
    let ix = u32::try_from(ix).unwrap_or(u32::MAX);
    Arc::new(Row {
        ix: Some(ix),
        row_type: Some(Arc::from(kind)),
        cells: made.into_iter().map(|(name, cell)| (CellName::new(name), cell)).collect(),
        ..Row::default()
    })
}

/// The one `Geometry` section of a glyph fitted to `fit`: every run in relative rows, never filled, the x of each point held left of `limit` where one is
/// given, and the section hidden while `hidden` is true (a formula).
fn glyph_section(runs: &[Run], fit: &Fit, limit: Option<&str>, hidden: Option<&str>) -> Section {
    let place = |p| fit.place(p);
    let mut made: Vec<Arc<Row>> = Vec::new();
    for run in runs {
        let (sx, sy) = place(run.start);
        let mut these = vec![row(made.len() + 1, "RelMoveTo", vec![("X", x_cell(sx, limit)), ("Y", y_cell(sy))])];
        let mut pen = (sx, sy);
        for seg in &run.segs {
            let at = made.len() + these.len() + 1;
            let (r, end) = match crate::stencil::family_icons::art::moved(*seg, place) {
                IconSeg::Line(x, y) => (row(at, "RelLineTo", vec![("X", x_cell(x, limit)), ("Y", y_cell(y))]), (x, y)),
                IconSeg::Quad(a, b, x, y) => {
                    // The quadratic curve as the same cubic one: the Shapes window's tile draws lines and cubic curves.
                    let third = |from: f64, to: f64| from + (to - from) * 2.0 / 3.0;
                    let cells = vec![
                        ("X", x_cell(x, limit)),
                        ("Y", y_cell(y)),
                        ("A", x_cell(third(pen.0, a), limit)),
                        ("B", y_cell(third(pen.1, b))),
                        ("C", x_cell(third(x, a), limit)),
                        ("D", y_cell(third(y, b))),
                    ];
                    (row(at, "RelCubBezTo", cells), (x, y))
                }
                IconSeg::Cubic(a, b, c, d, x, y) => {
                    let cells = vec![
                        ("X", x_cell(x, limit)),
                        ("Y", y_cell(y)),
                        ("A", x_cell(a, limit)),
                        ("B", y_cell(b)),
                        ("C", x_cell(c, limit)),
                        ("D", y_cell(d)),
                    ];
                    (row(at, "RelCubBezTo", cells), (x, y))
                }
            };
            these.push(r);
            pen = end;
        }
        if made.len() + these.len() > MAX_ROWS / 16 {
            break;
        }
        made.extend(these);
    }
    let flag = |on: bool| y_cell(if on { 1.0 } else { 0.0 });
    let no_show = hidden.map_or_else(|| flag(false), |formula| Cell::with_formula(formula, None));
    let flags = [("NoFill", flag(true)), ("NoLine", flag(false)), ("NoShow", no_show), ("NoSnap", flag(false)), ("NoQuickDrag", flag(false))];
    Section {
        cells: flags.into_iter().map(|(name, cell)| (CellName::new(name), cell)).collect(),
        rows: made.into(),
        ..Section::new("Geometry", Some(0))
    }
}

/// The frame of the figure in place `k` (from 0) of `n`, as formulas of the group.
fn cell_frame(at: &str, n: usize) -> [String; 4] {
    [format!("{GROUP}!Width*({at}+0.5)/{n}"), format!("{GROUP}!Height*0.5"), format!("{GROUP}!Width/{n}"), format!("{GROUP}!Height")]
}

/// A member that draws a figure with its line in `colour`, `weight` inches wide.
fn figure_member(name: &'static str, frame: [String; 4], colour: &str, weight: f64) -> Member {
    let member = kit::framed(name, frame, Vec::new());
    member
        .cell("LineColor", Cell::with_formula(colour, None))
        .cell("LineWeight", Cell::constant(Value::from_text(&number_text(weight))).with_unit("IN"))
        .cell("LineCap", y_cell(0.0))
        .cell("LinePattern", y_cell(1.0))
        .cell("FillPattern", y_cell(0.0))
}

/// Draws a pictogram.
pub(super) fn draw(facts: &'static Facts, pen: &mut Pen, look: &mut Look) {
    let Some(art) = art_of(facts.id) else { return };
    let n = figures(facts.id);
    let glyph = art.glyph();
    let runs = drawn_runs(&glyph);
    let (width, height) = facts.metric_inches();
    #[expect(clippy::cast_precision_loss, reason = "ten figures")]
    let Some(fit) = Fit::of(&glyph, (width / n as f64, height)) else { return };
    let weight = glyph.stroke * fit.inches;
    look.user("Lit", format!("{}*{n}", kit::own_share("Data1")));
    look.user("Part", "User.Lit-INT(User.Lit)");
    for k in 0..n {
        let colour = format!("IF({GROUP}!User.Lit>={}.999999,{},{})", k, kit::highlight(), kit::light());
        let member = figure_member(FIGURE_NAMES.get(k).copied().unwrap_or("Figure"), cell_frame(&k.to_string(), n), &colour, weight);
        look.glyphs.push((pen.members.len(), vec![glyph_section(&runs, &fit, None, None)]));
        pen.member(member);
    }
    // The lit part of the figure after the last whole one: hidden while the share is a whole number of figures.
    let at = format!("MIN(INT({GROUP}!User.Lit),{})", n - 1);
    let part = figure_member("Part", cell_frame(&at, n), &kit::highlight(), weight);
    let hidden = format!("OR({GROUP}!User.Part<0.005,{GROUP}!User.Lit>={n})");
    look.glyphs.push((pen.members.len(), vec![glyph_section(&runs, &fit, Some(&format!("{GROUP}!User.Part")), Some(&hidden))]));
    pen.member(part);
    // The handle stands on the row at the share's place.
    pen.handle_at(0, f(format!("Width*{}", kit::own_share("Data1"))), h(0.0));
    let _ = E::N(0.0);
}
