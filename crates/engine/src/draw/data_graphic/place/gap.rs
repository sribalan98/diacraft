//! The room between a shape and an item that stands outside it: the length of `User.msvDGCalloutGap` of the page, in drawing units, and how many drawing units go to a paper inch, which a formula multiplies the row by (1 where the drawing's units are the paper's).

use super::super::definition::{Horizontal, Position, Vertical};
use super::super::saved::GAP_ROW;
use crate::stencil::number_text;

/// How every pin up of an item ends: half the item's own height under its top.
const OWN_HALF: &str = "-Height*0.5";

/// The room between a shape and an item that stands outside it: the length of `User.msvDGCalloutGap` of the page, in drawing units, and how many drawing units go to a paper inch,
/// which a formula multiplies the row by (1 where the drawing's units are the paper's).
#[derive(Clone, Copy, Debug)]
pub(in crate::draw::data_graphic) struct Gap {
    pub length: f64,
    pub per_inch: f64,
}

/// A member of a stack: its shape `ID`, its width and height, and how far it stands to the right of its place (to the left where below 0), all in drawing units.
#[derive(Clone, Copy, Debug)]
pub(in crate::draw::data_graphic) struct Boxed {
    pub id: u32,
    pub width: f64,
    pub height: f64,
    pub offset: f64,
}

/// A formula and the number it gives now.
pub(in crate::draw::data_graphic) type Written = (String, f64);

/// Which way an outside place stands past the edge of its shape: -1 left or below, 1 right or above, 0 for the other five.
fn way_across(h: Horizontal) -> f64 {
    match h {
        Horizontal::FarLeft => -1.0,
        Horizontal::FarRight => 1.0,
        _ => 0.0,
    }
}

fn way_up(v: Vertical) -> f64 {
    match v {
        Vertical::Below => -1.0,
        Vertical::Above => 1.0,
        _ => 0.0,
    }
}

/// The end of a formula that adds the page's gap, or takes it away, for a place that stands `way` past the shape's edge: nothing for 0.
fn gap_term(way: f64, gap: &Gap) -> String {
    if way == 0.0 {
        return String::new();
    }
    let sign = if way < 0.0 { '-' } else { '+' };
    let scale = if gap.per_inch == 1.0 { String::new() } else { format!("*{}", number_text(gap.per_inch)) };
    format!("{sign}ThePage!User.{GAP_ROW}{scale}")
}

/// The shares `(a, b)` of a pin across: `shape width * a + item width * b`.
pub(in crate::draw::data_graphic) fn across(h: Horizontal) -> (f64, f64) {
    match h {
        Horizontal::FarLeft => (0.0, -0.5),
        Horizontal::LeftEdge => (0.0, 0.0),
        Horizontal::Left => (0.0, 0.5),
        Horizontal::Center => (0.5, 0.0),
        Horizontal::Right => (1.0, -0.5),
        Horizontal::RightEdge => (1.0, 0.0),
        Horizontal::FarRight => (1.0, 0.5),
    }
}

/// The shares `(a, c)` of the top of a stack: `shape height * a + stack height * c`.
pub(in crate::draw::data_graphic) fn up(v: Vertical) -> (f64, f64) {
    match v {
        Vertical::Below => (0.0, 0.0),
        Vertical::BottomEdge => (0.0, 0.5),
        Vertical::Bottom => (0.0, 1.0),
        Vertical::Middle => (0.5, 0.5),
        Vertical::Top => (1.0, 0.0),
        Vertical::TopEdge => (1.0, 0.5),
        Vertical::Above => (1.0, 1.0),
    }
}

/// A share as a formula holds it: a negative one in parentheses.
fn share(n: f64) -> String {
    if n < 0.0 { format!("({})", number_text(n)) } else { number_text(n) }
}

/// The end of a formula that adds `length` drawing units: nothing for none.
fn plus(length: f64) -> String {
    if length == 0.0 {
        String::new()
    } else if length < 0.0 {
        format!("-{} in", number_text(-length))
    } else {
        format!("+{} in", number_text(length))
    }
}

/// The formula of the pin across of an item of shape `host` at `h`, moved `offset` to the right, and what it gives for a shape `shape` wide and an item `item` wide. At an outside place the page's
/// gap stands between them.
fn pin_x(host: u32, h: Horizontal, shape: f64, item: f64, offset: f64, gap: &Gap) -> Written {
    let (a, b) = across(h);
    let way = way_across(h);
    (
        format!("Sheet.{host}!Width*{}+Width*{}{}{}", share(a), share(b), gap_term(way, gap), plus(offset)),
        shape * a + item * b + way * gap.length + offset,
    )
}

/// How a member's pin up begins: the part that reads the shape's height. A pin that does not begin so was written by someone else.
pub(super) fn pin_y_head(host: u32, v: Vertical) -> String {
    format!("Sheet.{host}!Height*{}+", number_text(up(v).0))
}

/// A sum of heights as a formula reads them: the member's own height is `Height`.
fn heights(stack: &[Boxed], own: u32) -> String {
    if stack.is_empty() {
        return "0".to_owned();
    }
    let terms: Vec<String> = stack.iter().map(|m| if m.id == own { "Height".to_owned() } else { format!("Sheet.{}!Height", m.id) }).collect();
    terms.join("+")
}

/// The pins of the member `stack[index]` of a stack at `position` against shape `host`, which is `(width, height)` drawing units; `gap` stands between them at an outside place. `None` where there
/// is no such member.
pub(in crate::draw::data_graphic) fn pins(
    host: u32,
    shape: (f64, f64),
    position: Position,
    stack: &[Boxed],
    index: usize,
    gap: &Gap,
) -> Option<(Written, Written)> {
    let own = *stack.get(index)?;
    let before = stack.get(..index)?;
    let (a, c) = up(position.vertical);
    let way = way_up(position.vertical);
    let total: f64 = stack.iter().map(|m| m.height).sum();
    let above: f64 = before.iter().map(|m| m.height).sum();
    let y = format!(
        "{}({})*{}-({}){}{OWN_HALF}",
        pin_y_head(host, position.vertical),
        heights(stack, own.id),
        number_text(c),
        heights(before, own.id),
        gap_term(way, gap)
    );
    let x = pin_x(host, position.horizontal, shape.0, own.width, own.offset, gap);
    Some((x, (y, shape.1 * a + total * c - above - own.height * 0.5 + way * gap.length)))
}

// ---- an own position in the reference's form --------------------------------------------------------------------------

/// The pin across of an item at its own place `h`, in the reference's form: it refers only to the cells its place needs, so that the formula tells Left, Center and Right
/// apart. `shape` names the shape's width (`Sheet.4!Width`), `now` is `(that width, the item's width)`, `offset` how far the item stands to the right of its place, and `gap` the room at an
/// outside place. A formula of no text is a number: Left Edge, where the item stands on the edge itself.
pub(in crate::draw::data_graphic) fn own_across(shape: &str, now: (f64, f64), h: Horizontal, offset: f64, gap: &Gap) -> Written {
    let (wide, own) = now;
    let (text, value) = match h {
        Horizontal::FarLeft => ("Width*(-0.5)".to_owned(), -own * 0.5),
        Horizontal::LeftEdge => (String::new(), 0.0),
        Horizontal::Left => ("Width*0.5".to_owned(), own * 0.5),
        Horizontal::Center => (format!("{shape}*0.5"), wide * 0.5),
        Horizontal::Right => (format!("{shape}-Width*0.5"), wide - own * 0.5),
        Horizontal::RightEdge => (shape.to_owned(), wide),
        Horizontal::FarRight => (format!("{shape}+Width*0.5"), wide + own * 0.5),
    };
    let way = way_across(h);
    let text = if text.is_empty() { text } else { format!("{text}{}{}", gap_term(way, gap), plus(offset)) };
    (text, value + way * gap.length + offset)
}

/// The pin up of an item alone at its own place `v`, in the reference's form, `lift` above its place: it refers only to the cells its place needs. `shape` names the shape's
/// height (`Sheet.4!Height`) and `now` is `(that height, the item's height)`. A formula of no text is a number: Bottom Edge.
pub(in crate::draw::data_graphic) fn own_up(shape: &str, now: (f64, f64), v: Vertical, lift: f64, gap: &Gap) -> Written {
    let (high, own) = now;
    let (text, value) = match v {
        Vertical::Below => ("Height*(-0.5)".to_owned(), -own * 0.5),
        Vertical::BottomEdge => (String::new(), 0.0),
        Vertical::Bottom => ("Height*0.5".to_owned(), own * 0.5),
        Vertical::Middle => (format!("{shape}*0.5"), high * 0.5),
        Vertical::Top => (format!("{shape}-Height*0.5"), high - own * 0.5),
        Vertical::TopEdge => (shape.to_owned(), high),
        Vertical::Above => (format!("{shape}+Height*0.5"), high + own * 0.5),
    };
    let way = way_up(v);
    let text = if text.is_empty() { text } else { format!("{text}{}{}", gap_term(way, gap), plus(lift)) };
    (text, value + way * gap.length + lift)
}

/// The width of a Text callout whose Callout Width is 0, as a formula over the width of the shape it stands against, which `shape` names (`Sheet.4!Width`) and `now` is: that width where
/// both places are inside the shape (Left, Center or Right across, and Bottom, Middle or Top up), and else the larger of that and `least` (drawing units). What it gives now comes with it. The
/// reference gives Left with Above Shape; Below Shape, Top Edge and Bottom Edge are DiaCraft's by the far and edge places across.
pub(in crate::draw::data_graphic) fn callout_width(shape: &str, now: f64, at: Position, least: f64) -> Written {
    let across = matches!(at.horizontal, Horizontal::Left | Horizontal::Center | Horizontal::Right);
    let up = matches!(at.vertical, Vertical::Bottom | Vertical::Middle | Vertical::Top);
    if across && up { (shape.to_owned(), now) } else { (format!("MAX({shape},{} in)", number_text(least)), now.max(least)) }
}

/// The pin up `y` of an item moved `lift` drawing units up (down where below 0). The move stands before the end every pin up of ours has, which tells it from one a person set.
pub(in crate::draw::data_graphic) fn raised((formula, value): Written, lift: f64) -> Written {
    let moved = formula.strip_suffix(OWN_HALF).filter(|_| lift != 0.0).map(|head| format!("{head}{}{OWN_HALF}", plus(lift)));
    match moved {
        Some(moved) => (moved, value + lift),
        None => (formula, value),
    }
}

/// The box of the border round a stack at `position` against shape `host`: its pins and its size, `pad` drawing units wider on every side than the items, and the page's `outside` gap between the
/// stack and the shape at an outside place.
pub(in crate::draw::data_graphic) fn border(
    host: u32,
    shape: (f64, f64),
    position: Position,
    stack: &[Boxed],
    pad: f64,
    outside: &Gap,
) -> Option<[Written; 4]> {
    if stack.is_empty() {
        return None;
    }
    let widest = stack.iter().map(|m| m.width).fold(0.0_f64, f64::max);
    let total: f64 = stack.iter().map(|m| m.height).sum();
    let widths = stack.iter().map(|m| format!("Sheet.{}!Width", m.id)).collect::<Vec<_>>().join(",");
    let sum = stack.iter().map(|m| format!("Sheet.{}!Height", m.id)).collect::<Vec<_>>().join("+");
    let (a, b) = across(position.horizontal);
    let (d, c) = up(position.vertical);
    let (way_x, way_y) = (way_across(position.horizontal), way_up(position.vertical));
    let room = number_text(pad * 2.0);
    // Items moved by different offsets: the border reaches from the one moved least to the one moved most.
    let least = stack.iter().map(|m| m.offset).fold(f64::INFINITY, f64::min);
    let most = stack.iter().map(|m| m.offset).fold(f64::NEG_INFINITY, f64::max);
    let (middle, spread) = ((least + most) * 0.5, most - least);
    Some([
        (
            format!("Sheet.{host}!Width*{}+MAX({widths})*{}{}{}", share(a), share(b), gap_term(way_x, outside), plus(middle)),
            shape.0 * a + widest * b + way_x * outside.length + middle,
        ),
        (
            format!("Sheet.{host}!Height*{}+({sum})*{}-({sum})*0.5{}", number_text(d), number_text(c), gap_term(way_y, outside)),
            shape.1 * d + total * c - total * 0.5 + way_y * outside.length,
        ),
        (format!("MAX({widths}){}+{room} in", plus(spread)), widest + spread + pad * 2.0),
        (format!("{sum}+{room} in"), total + pad * 2.0),
    ])
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/draw/data_graphic/place/gap/tests.rs"]
mod tests;

#[cfg(any(test, kani))]
#[path = "../../../../../../unit-tests/crates/engine/src/draw/data_graphic/place/gap/fixtures.rs"]
mod fixtures;

#[cfg(kani)]
#[path = "../../../../../../kani-tests/crates/engine/src/draw/data_graphic/place/gap/kani_proofs.rs"]
mod kani_proofs;
