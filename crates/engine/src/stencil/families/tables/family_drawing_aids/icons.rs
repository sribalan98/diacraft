//! The Icon Sets stencil: one shape, several icons, the icon shown and the shape's colour following its Display Icon row (Data Icon on Filled
//! circles).
//!
//! Each icon is DiaCraft's own drawing (free figures) whose paths are hidden while the row holds another number (`NoShow`); a traffic
//! signal's icons are its lamps, members of the group with colours of their own ([`signal`]). The rules are S-R7 with the lamps' order, and the colour and mark of each icon,
//! restated in `docs/commands/data.md`. Change Icon... opens the
//! row in the Shape Data card, and a program writes it with `shapedata.set`.

use super::build::{Figure, formula, number};
use super::looks;
use super::spec::Extra;
use crate::stencil::bands::Ends;
use crate::stencil::family_engineering_process::kit::paths;
use crate::stencil::family_general::figure::{Facts, Member, Path, UserValue, banded, f, h, inked, w};
use crate::stencil::maths::SameMaths;
use crate::stencil::{MASTER_SHAPE_ID, MasterSpec, Units};

const GREEN: &str = "RGB(0,153,68)";
const YELLOW: &str = "RGB(240,196,0)";
const ORANGE: &str = "RGB(240,115,0)";
const RED: &str = "RGB(204,32,39)";
const GREY: &str = "RGB(128,128,128)";
const BLUE: &str = "RGB(0,102,204)";

/// The colour of each of a set's five icons, first to fifth. A traffic signal's colours are its lamps'.
fn colours(short: &str) -> [&'static str; 5] {
    match short {
        "flags" => [RED, ORANGE, YELLOW, GREEN, BLUE],
        "status-icons" => [GREEN, ORANGE, RED, RED, BLUE],
        "colored-shapes" => [GREEN, YELLOW, RED, YELLOW, RED],
        "lights" => [GREEN, YELLOW, RED, GREY, BLUE],
        "trend-arrows-1" => [GREEN, GREEN, RED, ORANGE, BLUE],
        "trend-arrows-2" => [RED, GREEN, GREEN, ORANGE, BLUE],
        "faces" => [ORANGE; 5],
        _ => [BLUE; 5],
    }
}

/// The colour of the icon shown, as a formula: the one colour of a set whose icons share it, else the colour the number picks.
fn colour_shown([a, b, c, d, e]: [&str; 5]) -> String {
    if [b, c, d, e].iter().all(|other| *other == a) {
        return a.to_owned();
    }
    format!("IF(User.Icon=1,{a},IF(User.Icon=2,{b},IF(User.Icon=3,{c},IF(User.Icon=4,{d},{e}))))")
}

/// The number the row holds, as a formula: 0 to 5.
fn shown_number(row: &str) -> String {
    format!("LOOKUP(Prop.{row},\"0;1;2;3;4;5\")")
}

/// An arrow pointing at `degrees` (anticlockwise from the right) about the box's middle: a closed outline of seven points.
fn arrow(degrees: f64) -> String {
    let (s, c) = degrees.to_radians().same_sin_cos();
    let shape = [(0.45, 0.0), (0.0, 0.4), (0.0, 0.15), (-0.42, 0.15), (-0.42, -0.15), (0.0, -0.15), (0.0, -0.4)];
    let points: Vec<String> = shape
        .iter()
        .map(|(x, y)| {
            let (px, py) = (0.5 + x * c - y * s, 0.5 + x * s + y * c);
            format!("{:.4} {:.4}", px, py)
        })
        .collect();
    format!("G {}", points.join(" "))
}

/// The five icons of a set that is one shape, in drawing words.
fn icons(short: &str) -> Vec<String> {
    let five = |list: [&str; 5]| list.iter().map(|s| (*s).to_owned()).collect::<Vec<String>>();
    // Up, up and to the right, down, left and right: what was read is up, left and right on the first set and down, left and right on the second.
    let arrows = [90.0, 45.0, -90.0, 180.0, 0.0];
    match short {
        "trend-arrows-1" => arrows.iter().map(|d| arrow(*d)).collect(),
        "trend-arrows-2" => arrows.iter().map(|d| format!("~{}", arrow(*d))).collect(),
        "directions" => five([
            "G 0.5 0.92 0.92 0.12 0.08 0.12",
            "R 0.12 0.12 0.88 0.88",
            "G 0.08 0.88 0.92 0.88 0.5 0.08",
            "G 0.08 0.5 0.88 0.92 0.88 0.08",
            "G 0.92 0.5 0.12 0.92 0.12 0.08",
        ]),
        "flags" => (0..5).map(|_| "M 0.2 0 L 0.2 1; G 0.2 0.98 0.9 0.78 0.2 0.56".to_owned()).collect(),
        "status-icons" => five([
            "C 0.5 0.5 0.45; M 0.28 0.5 L 0.45 0.32 L 0.74 0.68",
            "G 0.5 0.95 0.95 0.08 0.05 0.08; M 0.5 0.7 L 0.5 0.4; M 0.5 0.26 L 0.5 0.2",
            "C 0.5 0.5 0.45; M 0.32 0.32 L 0.68 0.68; M 0.32 0.68 L 0.68 0.32",
            "C 0.5 0.5 0.45; M 0.36 0.62 A 0.64 0.62 0.5 0.78 L 0.5 0.4; M 0.5 0.28 L 0.5 0.22",
            "C 0.5 0.5 0.45; M 0.5 0.72 L 0.5 0.66; M 0.5 0.55 L 0.5 0.25",
        ]),
        "colored-shapes" => {
            five(["C 0.5 0.5 0.45", "C 0.5 0.5 0.45", "C 0.5 0.5 0.45", "G 0.5 0.95 0.95 0.08 0.05 0.08", "G 0.5 0.95 0.95 0.5 0.5 0.05 0.05 0.5"])
        }
        "lights" => (0..5).map(|_| "R 0.08 0.08 0.92 0.92; ~R 0.24 0.24 0.76 0.76".to_owned()).collect(),
        "ratings" => (1..=5)
            .map(|score| {
                let bars = ["0.02 0 0.2 0.25", "0.22 0 0.4 0.45", "0.42 0 0.6 0.65", "0.62 0 0.8 0.85", "0.82 0 1 1"];
                bars.iter().enumerate().map(|(i, b)| if i < score { format!("R {b}") } else { format!("~R {b}") }).collect::<Vec<_>>().join("; ")
            })
            .collect(),
        "faces" => five([
            "C 0.5 0.5 0.45; ~C 0.35 0.62 0.05; ~C 0.65 0.62 0.05; M 0.28 0.38 A 0.72 0.38 0.5 0.2",
            "C 0.5 0.5 0.45; ~C 0.35 0.62 0.05; ~C 0.65 0.62 0.05; M 0.32 0.34 A 0.68 0.34 0.5 0.26",
            "C 0.5 0.5 0.45; ~C 0.35 0.62 0.05; ~C 0.65 0.62 0.05; M 0.3 0.3 L 0.7 0.3",
            "C 0.5 0.5 0.45; ~C 0.35 0.62 0.05; ~C 0.65 0.62 0.05; M 0.32 0.26 A 0.68 0.26 0.5 0.34",
            "C 0.5 0.5 0.45; ~C 0.35 0.62 0.05; ~C 0.65 0.62 0.05; M 0.28 0.22 A 0.72 0.22 0.5 0.4",
        ]),
        "filled-circles" => five([
            "~C 0.5 0.5 0.45",
            "~C 0.5 0.5 0.45; S 0.5 0.5 0.5 0.95 0.95 0.5",
            "~C 0.5 0.5 0.45; S 0.5 0.95 0.95 0.5 0.5 0.05",
            "~C 0.5 0.5 0.45; S 0.5 0.5 0.5 0.95 0.95 0.5 0.5 0.05 0.05 0.5",
            "D 0.5 0.5 0.45",
        ]),
        // A square filled from its left by one quarter more each; the fifth, which was not read, is empty.
        "boxes" => five([
            "~R 0.1 0.1 0.9 0.9; R 0.1 0.1 0.3 0.9",
            "~R 0.1 0.1 0.9 0.9; R 0.1 0.1 0.5 0.9",
            "~R 0.1 0.1 0.9 0.9; R 0.1 0.1 0.7 0.9",
            "~R 0.1 0.1 0.9 0.9; R 0.1 0.1 0.9 0.9",
            "~R 0.1 0.1 0.9 0.9",
        ]),
        _ => Vec::new(),
    }
}

/// A traffic signal's lamps as they stand, from the top of the upright signal and from the left of a level one.
fn lamps_of(short: &str) -> Option<[&'static str; 3]> {
    match short {
        "traffic-signal-1" => Some([GREEN, YELLOW, RED]),
        "traffic-signal-2" => Some([RED, GREEN, YELLOW]),
        "traffic-signal-3" => Some([GREEN, RED, YELLOW]),
        _ => None,
    }
}

/// Draws a traffic signal: the group draws the housing and the three lamps unlit, and each lamp is a member that lights in its colour, alone for its own icon and with the
/// others for the fourth.
fn signal(lamps: [&'static str; 3], upright: bool, fig: &mut Figure) {
    let (housing, places, r): (&str, [(f64, f64); 3], f64) = if upright {
        ("~R 0.1 0 0.9 1", [(0.5, 0.8), (0.5, 0.5), (0.5, 0.2)], 0.3)
    } else {
        ("~R 0 0.05 1 0.95", [(0.2, 0.5), (0.5, 0.5), (0.8, 0.5)], 0.11)
    };
    let shown = format!("Sheet.{MASTER_SHAPE_ID}!User.Icon");
    if upright {
        housing_member(fig, housing, &places, r);
    } else {
        let off = "OR(User.Icon<1,User.Icon>5)";
        let mut text = format!("^R 0 0 1 1; {{{off}}}{housing}");
        for (x, y) in places {
            text.push_str(&format!("; {{{off}}}~C {x} {y} {r}"));
        }
        looks::words(fig, &text);
    }
    for ((x, y), (name, colour)) in places.into_iter().zip(["Lamp 1", "Lamp 2", "Lamp 3"].into_iter().zip(lamps)) {
        let alone = match colour {
            RED => 1,
            YELLOW => 2,
            _ => 3,
        };
        let lamp = Path::ellipse((w(x), h(y)), w(r), w(r)).hidden_when(format!("AND({shown}<>{alone},{shown}<>4)"));
        fig.pen.member(Member::new(name, vec![lamp]).cell("FillForegnd", formula(colour)).cell("FillPattern", number(1.0)));
    }
    // The last lamp takes the words typed on the group, so that no member is added for them.
    fig.text_member = Some(fig.pen.members.len() - 1);
    fig.pen.members_over();
}

/// The housing and the unlit lamps of the upright signal, whose own line is off (M13, LinePattern 0): they are
/// the member "Housing", their strokes as bands in the line's colour, behind the lamps. The group itself draws nothing.
fn housing_member(fig: &mut Figure, housing: &str, places: &[(f64, f64)], r: f64) {
    looks::words(fig, "^R 0 0 1 1");
    let (width, height) = fig.pen.facts.metric_mm;
    let mut lines = housing.to_owned();
    for (x, y) in places {
        lines.push_str(&format!("; ~C {x} {y} {r}"));
    }
    let band = width.min(height) * 0.06 / 25.4;
    let off = format!("OR(Sheet.{MASTER_SHAPE_ID}!User.Icon<1,Sheet.{MASTER_SHAPE_ID}!User.Icon>5)");
    let figure = banded(&paths(&lines, width / height), (width / 25.4, height / 25.4), band, Ends::Round);
    fig.pen.member(inked("Housing", figure.into_iter().map(|path| path.hidden_when(off.as_str())).collect()));
}

/// Draws a master of the stencil.
pub(super) fn draw(spec: &MasterSpec, facts: &'static Facts, _extra: &'static Extra, _units: Units, fig: &mut Figure) {
    let short = spec.id.split('.').nth(1).unwrap_or("");
    let row = if short == "filled-circles" { "DataIcon" } else { "DisplayIcon" };
    let lamps = lamps_of(short);
    let list = icons(short);
    if lamps.is_none() && list.is_empty() {
        looks::plain(facts, fig);
        return;
    }
    // The number the row holds, in a `User` row of its own: a drawing word's condition holds no `;` (the words are apart at it).
    fig.pen.user("Icon", UserValue::Number(f(shown_number(row))));
    if let Some(lamps) = lamps {
        signal(lamps, short == "traffic-signal-1", fig);
        return;
    }
    let mut text = String::from("^R 0 0 1 1");
    for (i, icon) in list.iter().enumerate() {
        for part in icon.split(';') {
            text.push_str(&format!("; {{User.Icon<>{}}}{}", i + 1, part.trim()));
        }
    }
    looks::words(fig, &text);
    let colour = colour_shown(colours(short));
    fig.cell("FillForegnd", formula(&colour));
    fig.cell("FillPattern", number(1.0));
    // A mark drawn in lines shows its colour on the line.
    if matches!(short, "trend-arrows-2" | "filled-circles" | "boxes") {
        fig.cell("LineColor", formula(&colour));
    }
}
