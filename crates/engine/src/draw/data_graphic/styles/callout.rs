//! The Text callout, the style a Text item has unless another is named: the value of a field as text, its label beside it, a border and a fill.
//!
//! Where the label and the value stand and how wide a callout is are in `docs/commands/data.md`, "Text callout, Progress bar and icon
//! sets": with Callout Width 0 the shape's width where both its places are inside the shape, else at least `least_width`, by a formula over the
//! shape's `Width` (read for Left with Above Shape, DiaCraft's own for the other places). The parts are drawn as shares of the member, so
//! they are laid out to its width.
//!
//! Our rule. Border Type Bottom is a thin line under the callout, Outline a rectangle round it; Fill Type Filled fills it white.

use crate::draw::data_graphic::board::{Board, label_of, line_of, words};
use crate::draw::data_graphic::build::{Part, UNITS_PER_INCH};
use crate::draw::data_graphic::definition::{Item, ItemType};
use crate::draw::data_graphic::settings;
use crate::draw::data_graphic::{FIELD_PART, Linked, TAG_PART};
use crate::draw::decor::Ink;
use crate::stencil::Units;

/// The least width of a callout on a drawing in US units, in inches of paper, where Callout Width says none or 0.
pub(in crate::draw::data_graphic) const WIDTH: f64 = 1.25;
/// The least width of a callout on a metric drawing, in inches of paper, where Callout Width says none or 0: 30 mm.
const LEAST_METRIC: f64 = 30.0 / 25.4;
/// The narrowest and widest a Callout Width makes one.
const WIDTHS: (f64, f64) = (0.25, 20.0);
/// The room beside and above and below the words, in units.
const SIDE: f64 = 3.0;
const FOOT: f64 = 2.0;
/// The room between a label and the value it stands left of, in units.
const BETWEEN: f64 = 4.0;

/// The least width of a callout whose Callout Width says none or 0, in inches of paper, by the units of the page it stands on: 1.25 inches on a drawing in US units and 30 mm on a
/// metric one, as a Callout Offset moves by the page's units.
pub(in crate::draw::data_graphic) fn least_width(units: Units) -> f64 {
    match units {
        Units::Us => WIDTH,
        Units::Metric => LEAST_METRIC,
    }
}

/// How wide `item` is, in units: what its Callout Width says, 1.25 inches where that is 0.
pub(in crate::draw::data_graphic) fn width_of(item: &Item) -> f64 {
    let said = settings::inches(item, "Callout Width", 0.0, (0.0, WIDTHS.1));
    if said > 0.0 { said.max(WIDTHS.0) * UNITS_PER_INCH } else { WIDTH * UNITS_PER_INCH }
}

/// Whether the width of `item` is the shape's it stands against: a Text callout whose Callout Width says 0. Its member's `Width` is then a formula over the shape's (`place::callout_width`),
/// and the parts of the callout, which are shares of the member's width, follow it. Every other style, and a callout whose Callout Width says a number, is as wide as [`width_of`] says.
pub(in crate::draw::data_graphic) fn follows_shape(item: &Item) -> bool {
    item.kind == ItemType::Text
        && item.style.eq_ignore_ascii_case("Text callout")
        && settings::inches(item, "Callout Width", 0.0, (0.0, WIDTHS.1)) <= 0.0
}

/// The callout of `item`: `name` is what its field is called, `tag` the formula and picture its value is shown by, `linked` what it reads.
pub(in crate::draw::data_graphic) fn draw(item: &Item, name: &str, tag: (String, Option<String>), linked: Linked) -> Board {
    let width = width_of(item);
    let label_points = settings::points(item, "Label Font Size", 8.0);
    let value_points = settings::points(item, "Value Font Size", 8.0);
    let position = settings::choice(item, "Label Position", &["Left of Value", "Right of Value", "Above Value", "Below Value", "Not Shown"]);
    let said = label_of(settings::text(item, "Label"), name);
    let label = (position != "Not Shown" && !said.is_empty()).then(|| said.to_owned());
    let shows = !settings::is(item, "Show Value", "No");
    let (label_high, value_high) = (line_of(label_points), line_of(value_points));
    let inner = (width - SIDE * 2.0).max(1.0);
    // The height, and where the label and the value stand: left, top, width, height, and how the words stand.
    let (height, label_at, value_at) = match (label.is_some(), shows, position) {
        (true, true, "Above Value") => (
            label_high + value_high + FOOT * 2.0,
            Some(((SIDE, FOOT, inner, label_high), 0)),
            Some(((SIDE, FOOT + label_high, inner, value_high), 0)),
        ),
        (true, true, "Below Value") => (
            label_high + value_high + FOOT * 2.0,
            Some(((SIDE, FOOT + value_high, inner, label_high), 0)),
            Some(((SIDE, FOOT, inner, value_high), 0)),
        ),
        (true, true, _) => {
            let height = label_high.max(value_high) + FOOT * 2.0;
            let half = ((inner - BETWEEN) * 0.5).max(1.0);
            // The two stand against each other: the one on the left ends at the middle and the one on the right begins there.
            let (left, right) = (SIDE, SIDE + half + BETWEEN);
            let (label_left, label_align, value_left, value_align) =
                if position == "Right of Value" { (right, 0, left, 2) } else { (left, 2, right, 0) };
            (
                height,
                Some(((label_left, (height - label_high) * 0.5, half, label_high), label_align)),
                Some(((value_left, (height - value_high) * 0.5, half, value_high), value_align)),
            )
        }
        (true, false, _) => (label_high + FOOT * 2.0, Some(((SIDE, FOOT, inner, label_high), 0)), None),
        (false, shows, _) => (value_high + FOOT * 2.0, None, shows.then_some(((SIDE, FOOT, inner, value_high), 0))),
    };
    let all = (0.0, 0.0, width, height);
    let mut parts = vec![Part::new(FIELD_PART, all).rectangle()];
    let mut white = Vec::new();
    if settings::is(item, "Fill Type", "Filled") {
        parts.push(Part::new("fill", all).rectangle().fill(Ink::Paper));
        white.push("fill");
    }
    match settings::choice(item, "Border Type", &["Bottom", "Outline", "None"]) {
        "Bottom" => parts.push(Part::new("border", all).line((0.0, height), (width, height)).stroke(Ink::Black, 1.0)),
        "Outline" => parts.push(Part::new("border", all).rectangle().stroke(Ink::Black, 1.0)),
        _ => {}
    }
    let mut says = Vec::new();
    if let (Some(text), Some((frame, align))) = (label, label_at) {
        parts.push(words("label", frame, label_points, align));
        says.push(("label", text));
    }
    let tags = value_at
        .map(|(frame, align)| {
            parts.push(words(TAG_PART, frame, value_points, align));
            (TAG_PART, tag.0, tag.1)
        })
        .into_iter()
        .collect();
    let way = settings::callout_way(item);
    Board { size: (width, height), parts, says, bar: None, white, linked, more: Vec::new(), tags, way, stretch: (1.0, 1.0) }
}

#[cfg(kani)]
#[path = "../../../../../../kani-tests/crates/engine/src/draw/data_graphic/styles/callout/kani_proofs.rs"]
mod kani_proofs;
