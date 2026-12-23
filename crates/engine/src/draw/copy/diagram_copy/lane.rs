//! A lane, written as draw.io's own `swimlane` (backwards): a two-dimensional shape whose text block is a heading along
//! one side of its box and whose shown outline is the box, the heading's box, the rest of the box or the line between them.

use std::f64::consts::{FRAC_PI_2, TAU};

use diacraft_doc::{ShapeType, SheetRef};
use diacraft_geom::kurbo::{Point, Rect, Size};
use diacraft_mxfile::write::number;

use super::PX;
use super::outline::{self, RowBudget, Section, Step};
use super::shape::{Mapper, Node, keeps_library_name};
use super::text::Block;
use crate::draw::read::{Pose, Reader};
use crate::draw::text_block_in_frame;

/// How near two lengths of the shape are the same, in drawing units: 0.01 px.
const NEAR: f64 = 0.01 / PX;

/// The most `Geometry` rows read to see whether a shape is a lane.
const MOST_ROWS: usize = 64;

/// The side of the box, in the shape's own frame, that the heading is along.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Side {
    Left,
    Top,
    Right,
    Bottom,
}

/// What a lane's cell says.
pub(super) struct Lane {
    pub side: Side,
    /// How thick the heading is, in drawing units.
    start: f64,
    header_filled: bool,
    body_filled: bool,
    /// Whether the header, the body or the line between them has a line.
    inner_line: bool,
    /// The alignment that the place of a heading longer than its side gives it.
    pub long: Option<&'static str>,
}

/// The heading of a lane: its side, its thickness and, when it is longer than the side, where it stands along it.
struct Heading {
    side: Side,
    start: f64,
    long: Option<&'static str>,
}

/// Whether a section has a fill and whether it has a line.
#[derive(Clone, Copy)]
struct Paints {
    filled: bool,
    lined: bool,
}

/// The lane that the shape at `node` is, its sections read as shown when it is `hidden`; `None` for one that is none. A library shape drawn under its name is none, and so is a heading
/// along the right side or the bottom of a shape that is no group, which draw.io has only as a mirrored cell.
pub(super) fn of(reader: &Reader<'_>, node: &Node, sheet: &SheetRef, hidden: bool) -> Option<Lane> {
    if reader.is_one_d(sheet) || keeps_library_name(reader, sheet) {
        return None;
    }
    let (w, h) = (reader.number(sheet, "Width"), reader.number(sheet, "Height"));
    if !(w > NEAR && h > NEAR && w.is_finite() && h.is_finite()) {
        return None;
    }
    let heading = heading(reader, node, sheet, (w, h))?;
    if matches!(heading.side, Side::Right | Side::Bottom) && !is_group(reader, node) {
        return None;
    }
    let budget = RowBudget::new(MOST_ROWS);
    let (sections, cut) = outline::shown_for(reader, sheet, &budget, hidden);
    if cut {
        return None;
    }
    let filled = reader.number(sheet, "FillPattern") != 0.0;
    let [whole, header, body, divider] = parts_of(&sections, (w, h), &heading, filled)?;
    let whole = whole.filter(|whole| whole.lined)?;
    if matches!(heading.side, Side::Top | Side::Bottom) && header.is_none() && body.is_none() && divider.is_none() {
        return None;
    }
    // The sections of one shape fill together by odd crossings.
    let header_filled = whole.filled != header.is_some_and(|part| part.filled);
    let body_filled = whole.filled != body.is_some_and(|part| part.filled);
    // `swimlane` has no key that reads back a filled body under an unfilled header.
    if body_filled && !header_filled {
        return None;
    }
    let inner_line = [header, body, divider].into_iter().flatten().any(|part| part.lined);
    Some(Lane { side: heading.side, start: heading.start, header_filled, body_filled, inner_line, long: heading.long })
}

fn is_group(reader: &Reader<'_>, node: &Node) -> bool {
    let grouped = reader.resolver().shape(node.at()).is_some_and(|shape| shape.kind == ShapeType::Group);
    grouped && reader.resolver().effective_members(node.at()).is_some_and(|members| !members.is_empty())
}

/// The heading the text block is, in the shape's own frame: at the left or the right, a quarter turned so that it reads from bottom to top with the cell's own turn taken off; at
/// the top or the bottom, level.
fn heading(reader: &Reader<'_>, node: &Node, sheet: &SheetRef, (w, h): (f64, f64)) -> Option<Heading> {
    let (flip_x, flip_y) = node.frame_flips(reader);
    let frame = Pose { pin: (0.0, 0.0), loc: (0.0, 0.0), angle: 0.0, flip_x, flip_y };
    let corners = text_block_in_frame(reader.resolver(), reader.worked(), sheet, &frame, (false, false));
    let [x0, y0, x1, y1] = corners.iter().fold([f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY], |[x0, y0, x1, y1], p| {
        [x0.min(p.0), y0.min(p.1), x1.max(p.0), y1.max(p.1)]
    });
    let angle = node.label_turn(reader, sheet);
    // Under one flip `TxtAngle` counts the other way round.
    let reading = if flip_x == flip_y { angle } else { (TAU - angle) % TAU };
    let upward = (reading - FRAC_PI_2).abs() < 1.0e-4;
    let level = angle.min(TAU - angle) < 1.0e-4;
    if !(upward || level) {
        return None;
    }
    // Along the side the heading is on, and across it.
    let (along, across, length, depth) = if upward { ((y0, y1), (x0, x1), h, w) } else { ((x0, x1), (y0, y1), w, h) };
    let start = across.1 - across.0;
    let long = along.1 - along.0 - length;
    if !(start > NEAR && start <= depth + NEAR && long >= -NEAR) {
        return None;
    }
    let near = |a: f64, b: f64| (a - b).abs() <= NEAR;
    let side = match upward {
        true if near(across.0, 0.0) => Side::Left,
        true if near(across.1, depth) => Side::Right,
        false if near(across.1, depth) => Side::Top,
        false if near(across.0, 0.0) => Side::Bottom,
        _ => return None,
    };
    if long <= NEAR {
        return near(along.0, 0.0).then_some(Heading { side, start, long: None });
    }
    // Its begin and its end as the block stands on the page with the cell's turn taken off: a flip along the side changes them over.
    let swapped = if upward { flip_y } else { flip_x };
    let word = |begins: bool| if begins != swapped { "left" } else { "right" };
    let place = if near((along.0 + along.1) / 2.0, length / 2.0) {
        "center"
    } else if near(along.0, 0.0) {
        word(true)
    } else if near(along.1, length) {
        word(false)
    } else {
        return None;
    };
    Some(Heading { side, start, long: Some(place) })
}

/// The boxes of a lane, in the shape's own frame: the whole box, the header and the body.
fn boxes(side: Side, (w, h): (f64, f64), start: f64) -> (Rect, Rect, Rect) {
    let whole = Rect::new(0.0, 0.0, w, h);
    let (header, body) = match side {
        Side::Left => (Rect::new(0.0, 0.0, start, h), Rect::new(start, 0.0, w, h)),
        Side::Right => (Rect::new(w - start, 0.0, w, h), Rect::new(0.0, 0.0, w - start, h)),
        Side::Top => (Rect::new(0.0, h - start, w, h), Rect::new(0.0, 0.0, w, h - start)),
        Side::Bottom => (Rect::new(0.0, 0.0, w, start), Rect::new(0.0, start, w, h)),
    };
    (whole, header, body)
}

/// Which of the four parts of a lane each shown section is: the whole box, the header, the body and the line between them, each once. `None` when some section is none of them.
fn parts_of(sections: &[Section], (w, h): (f64, f64), heading: &Heading, filled: bool) -> Option<[Option<Paints>; 4]> {
    let (whole, header, body) = boxes(heading.side, (w, h), heading.start);
    let same = |a: Rect, b: Rect| [a.x0 - b.x0, a.y0 - b.y0, a.x1 - b.x1, a.y1 - b.y1].iter().all(|d| d.abs() <= NEAR);
    // The line runs across the box where the header meets the body.
    let divider = match heading.side {
        Side::Left => Rect::new(header.x1, 0.0, header.x1, h),
        Side::Right => Rect::new(header.x0, 0.0, header.x0, h),
        Side::Top => Rect::new(0.0, header.y0, w, header.y0),
        Side::Bottom => Rect::new(0.0, header.y1, w, header.y1),
    };
    let mut found: [Option<Paints>; 4] = [None; 4];
    for section in sections {
        let steps = outline::walk(&section.rows, Size::new(w, h))?;
        let paints = Paints { filled: filled && !section.no_fill, lined: !section.no_line };
        let fits: [bool; 4] = match (rectangle(&steps), line(&steps)) {
            (Some(drawn), _) => [same(drawn, whole), same(drawn, header), same(drawn, body), false],
            (None, Some(drawn)) => [false, false, false, same(drawn, divider)],
            (None, None) => return None,
        };
        let (place, _) = found.iter_mut().zip(fits).find(|(held, fits)| *fits && held.is_none())?;
        *place = Some(paints);
    }
    Some(found)
}

/// The box of a section that is one closed run of four straight sides along the axes.
fn rectangle(steps: &[Step]) -> Option<Rect> {
    let [Step::Move(a), Step::Line(b), Step::Line(c), Step::Line(d), Step::Close] = steps else { return None };
    let corners = [*a, *b, *c, *d];
    let runs = |from: Point, to: Point| {
        let (across, up) = ((from.x - to.x).abs() > NEAR, (from.y - to.y).abs() > NEAR);
        (across != up).then_some(across)
    };
    let sides: Vec<bool> = corners.iter().zip(corners.iter().cycle().skip(1)).filter_map(|(from, to)| runs(*from, *to)).collect();
    let turns = sides.len() == 4 && sides.iter().zip(sides.iter().cycle().skip(1)).all(|(one, next)| one != next);
    turns.then(|| Rect::from_points(*a, *c))
}

/// The box of a section that is one straight line.
fn line(steps: &[Step]) -> Option<Rect> {
    let [Step::Move(a), Step::Line(b)] = steps else { return None };
    Some(Rect::from_points(*a, *b))
}

/// The keys that name the lane, first in its cell's style: `swimlane`, `horizontal=0` for a heading at a side, `startSize`, and the corners as a box's.
pub(super) fn keys(lane: &Lane, rounding: f64, style: &mut Vec<(&'static str, String)>) {
    let mut keys: Vec<(&'static str, String)> = vec![("swimlane", String::new())];
    if matches!(lane.side, Side::Left | Side::Right) {
        keys.push(("horizontal", "0".to_owned()));
    }
    keys.push(("startSize", number(lane.start * PX)));
    if rounding > 0.0 {
        keys.extend([("rounded", "1".to_owned()), ("absoluteArcSize", "1".to_owned()), ("arcSize", number(rounding * 2.0 * PX))]);
    } else {
        keys.push(("rounded", "0".to_owned()));
    }
    style.splice(0..0, keys);
}

/// The fill keys of the lane: the header's in `fillColor`, the same colour in `swimlaneFillColor` when the body is filled, and `swimlaneLine=0` when nothing inside the box has a line.
pub(super) fn fill(mapper: &mut Mapper<'_, '_>, sheet: &SheetRef, shape: &diacraft_doc::Shape, lane: &Lane, style: &mut Vec<(&'static str, String)>) {
    if lane.header_filled {
        mapper.fill(sheet, shape, &[], style);
    } else {
        style.push(("fillColor", "none".to_owned()));
    }
    let colour = style.iter().rev().find(|(key, _)| *key == "fillColor").map(|(_, value)| value.clone());
    if let Some(colour) = colour.filter(|_| lane.body_filled) {
        style.push(("swimlaneFillColor", colour));
    }
    if !lane.inner_line {
        style.push(("swimlaneLine", "0".to_owned()));
    }
}

/// Makes the text block of the shape at `node` the heading of its lane, if it is one: draw.io's `swimlane` has its title there, so the block says no place and no offset, and it is
/// not moved.
pub(super) fn title(reader: &Reader<'_>, node: &Node, sheet: &SheetRef, hidden: bool, blank: bool, block: &mut Block) {
    if let Some(lane) = of(reader, node, sheet, hidden) {
        (block.outside, block.inset, block.moved, block.quarter, block.heading) = (None, None, false, false, !blank);
        (block.unwrapped, block.aligned) = (lane.long.is_some(), lane.long);
    }
}

/// The flips, `(flipH, flipV)`, that the heading at the far side of a group gives its cell past the shape's own.
fn far_flips(reader: &Reader<'_>, sheet: &SheetRef, hidden: bool) -> (bool, bool) {
    let SheetRef::Shape(at) = sheet else { return (false, false) };
    let node = Node::of(at.clone());
    if !is_group(reader, &node) {
        return (false, false);
    }
    match of(reader, &node, sheet, hidden).map(|lane| lane.side) {
        Some(Side::Right) => (true, false),
        Some(Side::Bottom) => (false, true),
        _ => (false, false),
    }
}

/// What turns a share of the box, from the top left, into the share as the flips of a far heading leave it in the cell.
pub(super) fn far_mirror(reader: &Reader<'_>, sheet: &SheetRef, hidden: bool) -> impl Fn((f64, f64)) -> (f64, f64) + use<> {
    let (x, y) = far_flips(reader, sheet, hidden);
    move |(across, down)| (if x { 1.0 - across } else { across }, if y { 1.0 - down } else { down })
}

/// Adds the flips of a far heading to the flips the cell has: two flips of a kind take each other away.
pub(super) fn add_flips(lane: &Lane, style: &mut Vec<(&'static str, String)>) {
    let key = match lane.side {
        Side::Right => "flipH",
        Side::Bottom => "flipV",
        Side::Left | Side::Top => return,
    };
    match style.iter().position(|(held, _)| *held == key) {
        Some(at) => {
            style.remove(at);
        }
        None => style.push((key, "1".to_owned())),
    }
}
