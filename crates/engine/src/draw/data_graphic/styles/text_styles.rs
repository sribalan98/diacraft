//! The Text styles of the reference besides the Text callout: the Details each lists, and DiaCraft's drawing of each.
//! The Text callout is `callout`'s, and a style's label and value are laid out as its are.
//!
//! The drawings are ours: the reference's are not described, and DiaCraft's looks are its own. One drawing for each name, inside the item's
//! box, at the item's place, as the table of `docs/commands/data.md`, "Text styles", lists them; the pictures left of the words are `icons`'. What
//! the settings do is in the same section (the offset of a Heading is `settings::offset_amount`).

mod icons;
mod paint;
mod room;
mod shapes;

use self::icons::Icon;
use self::paint::Paint;
use self::room::Room;
use crate::draw::data_graphic::board::{Board, line_of};
use crate::draw::data_graphic::build::{Part, UNITS_PER_INCH};
use crate::draw::data_graphic::definition::Item;
use crate::draw::data_graphic::settings::{self, Detail, TEXT_CALLOUT, Takes};
use crate::draw::data_graphic::{FIELD_PART, Linked, TAG_PART, callout};
use crate::draw::decor::Ink;
use crate::stencil::number_text;

// ---- the Details ----------------------------------------------------------------------------------------------------------------

// The rows of the Text callout, by their places in its table.
const SHOW: Detail = TEXT_CALLOUT[0];
const FORMAT: Detail = TEXT_CALLOUT[1];
const SIZE: Detail = TEXT_CALLOUT[2];
const POSITION: Detail = TEXT_CALLOUT[3];
const LABEL: Detail = TEXT_CALLOUT[4];
const LABEL_SIZE: Detail = TEXT_CALLOUT[5];
const BORDER: Detail = TEXT_CALLOUT[6];
const FILL: Detail = TEXT_CALLOUT[7];
const OFFSET: Detail = TEXT_CALLOUT[8];
const WIDTH: Detail = TEXT_CALLOUT[9];

const LENGTH: Detail =
    Detail { row: "msvCalloutPropValueLength", caption: "Value Length", takes: Takes::Number, editor: "Number", choices: &[], default: "1" };

const ACROSS: Detail = Detail {
    row: "msvCalloutPropHorizontalOffset",
    caption: "Horizontal Offset",
    takes: Takes::List,
    editor: "List",
    choices: &["Left", "None", "Right"],
    default: "None",
};

const UP: Detail = Detail {
    row: "msvCalloutPropVerticalOffset",
    caption: "Vertical Offset",
    takes: Takes::List,
    editor: "List",
    choices: &["Up", "None", "Down"],
    default: "None",
};

/// The rows of the Text styles that the Text callout does not have.
pub(in crate::draw::data_graphic) const OWN_ROWS: [Detail; 3] = [LENGTH, ACROSS, UP];

/// Mobile, Email, Phone, Location, Dollar, Euro, Date and Currency callout and Icon callout 1 to 4.
const PICTURE: [Detail; 10] = [SHOW, FORMAT, SIZE, LABEL, starting(LABEL_SIZE, "6 pt"), BORDER, FILL, OFFSET, WIDTH, starting(POSITION, "Not Shown")];

/// Time callout: as the other pictures, with a value size that is read without its unit.
const TIME: [Detail; 10] =
    [SHOW, FORMAT, starting(SIZE, "6"), LABEL, starting(LABEL_SIZE, "6 pt"), BORDER, FILL, OFFSET, WIDTH, starting(POSITION, "Not Shown")];

/// Text callout 2.
const MARKED: [Detail; 8] = [SHOW, FORMAT, SIZE, LABEL, LABEL_SIZE, OFFSET, WIDTH, POSITION];
/// Text callout 3.
const TINTED: [Detail; 10] = [SHOW, FORMAT, SIZE, POSITION, LABEL, LABEL_SIZE, starting(BORDER, "None"), starting(FILL, "Filled"), OFFSET, WIDTH];
/// Value label.
const PILL: [Detail; 8] = [SHOW, FORMAT, SIZE, LABEL, LABEL_SIZE, OFFSET, WIDTH, starting(POSITION, "Not Shown")];
/// Bubble callout.
const BUBBLE: [Detail; 10] = [SHOW, FORMAT, SIZE, LABEL, LABEL_SIZE, OFFSET, WIDTH, POSITION, starting(BORDER, "None"), starting(FILL, "Filled")];
/// Oval callout.
const OVAL: [Detail; 10] = [FORMAT, SIZE, OFFSET, starting(BORDER, "None"), starting(FILL, "Filled"), SHOW, POSITION, LABEL, LABEL_SIZE, WIDTH];
/// Circle callout and Triangle callout.
const ROUND: [Detail; 6] = [FORMAT, SIZE, OFFSET, starting(BORDER, "None"), starting(FILL, "Filled"), LENGTH];

const HEADING_1: [Detail; 7] =
    [FORMAT, SIZE, starting(ACROSS, "Left"), starting(BORDER, "None"), starting(FILL, "Filled"), WIDTH, starting(UP, "Up")];

const HEADING_2: [Detail; 7] = [FORMAT, SIZE, ACROSS, BORDER, FILL, WIDTH, UP];
const HEADING_3: [Detail; 7] = [FORMAT, SIZE, ACROSS, starting(BORDER, "None"), starting(FILL, "Filled"), WIDTH, UP];

// ---- drawing --------------------------------------------------------------------------------------------------------------------

/// The narrowest the words of a style are, in units.
const LEAST_WORDS: f64 = 24.0;
/// The units of a bubble's height that are its tail.
const TAIL: f64 = 5.0;

// ---- the styles -----------------------------------------------------------------------------------------------------------------

/// What a style draws with its words.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Style {
    /// A picture left of the words.
    Picture(Icon),
    /// Text callout 2: a bar at the left.
    Marked,
    /// Text callout 3: a tinted box.
    Tinted,
    /// Value label.
    Pill,
    Bubble,
    Oval,
    Circle,
    Triangle,
    /// Heading 1, 2 and 3.
    Heading(u8),
}

impl Style {
    /// The style called `name`; `None` for the Text callout, for Sail Tag and for any other.
    fn of(name: &str) -> Option<Style> {
        Some(match name {
            "Bubble callout" => Style::Bubble,
            "Circle callout" => Style::Circle,
            "Currency callout" => Style::Picture(Icon::Currency),
            "Date callout" => Style::Picture(Icon::Date),
            "Dollar callout" => Style::Picture(Icon::Dollar),
            "Email callout" => Style::Picture(Icon::Email),
            "Euro callout" => Style::Picture(Icon::Euro),
            "Heading 1" => Style::Heading(1),
            "Heading 2" => Style::Heading(2),
            "Heading 3" => Style::Heading(3),
            "Icon callout 1" => Style::Picture(Icon::Dot),
            "Icon callout 2" => Style::Picture(Icon::Square),
            "Icon callout 3" => Style::Picture(Icon::Diamond),
            "Icon callout 4" => Style::Picture(Icon::Star),
            "Location callout" => Style::Picture(Icon::Pin),
            "Mobile callout" => Style::Picture(Icon::Mobile),
            "Oval callout" => Style::Oval,
            "Phone callout" => Style::Picture(Icon::Phone),
            "Text callout 2" => Style::Marked,
            "Text callout 3" => Style::Tinted,
            "Time callout" => Style::Picture(Icon::Clock),
            "Triangle callout" => Style::Triangle,
            "Value label" => Style::Pill,
            _ => return None,
        })
    }

    fn details(self) -> &'static [Detail] {
        match self {
            Style::Picture(Icon::Clock) => &TIME,
            Style::Picture(_) => &PICTURE,
            Style::Marked => &MARKED,
            Style::Tinted => &TINTED,
            Style::Pill => &PILL,
            Style::Bubble => &BUBBLE,
            Style::Oval => &OVAL,
            Style::Circle | Style::Triangle => &ROUND,
            Style::Heading(1) => &HEADING_1,
            Style::Heading(2) => &HEADING_2,
            Style::Heading(_) => &HEADING_3,
        }
    }

    /// Whether the style lists a label: a style that does not draws the value alone.
    fn has_label(self) -> bool {
        !matches!(self, Style::Circle | Style::Triangle | Style::Heading(_))
    }
}

/// A row that starts with another value.
const fn starting(detail: Detail, default: &'static str) -> Detail {
    Detail { default, ..detail }
}

/// Whether the Text style `style` is drawn here, or by the Text callout.
pub(in crate::draw::data_graphic) fn draws(style: &str) -> bool {
    style == "Text callout" || Style::of(style).is_some()
}

/// The Details a new item of the style `style` has; none for a style that is not one of these.
pub(in crate::draw::data_graphic) fn table(style: &str) -> &'static [Detail] {
    Style::of(style).map_or(&[], Style::details)
}

/// What the Details list shows for the value of the setting `name` of a Text item: `[Default]` for a label that takes its field's name, as the measurement read it.
pub fn shown_detail<'a>(name: &str, value: &'a str) -> &'a str {
    if name.eq_ignore_ascii_case(LABEL.caption) && value.eq_ignore_ascii_case(LABEL.default) { "[Default]" } else { value }
}

/// Which way a setting that is one of `[nothing, plus, minus]` moves its item, in steps of [`settings::offset_amount`]: 1 for `plus`, -1 for `minus`, else 0.
fn step(item: &Item, name: &str, [plus, minus]: [&str; 2]) -> f64 {
    let said = settings::choice(item, name, &["None", plus, minus]);
    if said == plus {
        1.0
    } else if said == minus {
        -1.0
    } else {
        0.0
    }
}

/// Which way the item stands from its place up and down, in steps of [`settings::offset_amount`] (1 above it, -1 under it): a Heading's Vertical Offset.
pub(in crate::draw::data_graphic) fn lift(item: &Item) -> f64 {
    match Style::of(&item.style) {
        Some(Style::Heading(_)) => step(item, UP.caption, ["Up", "Down"]),
        _ => 0.0,
    }
}

/// The side of the square a picture is drawn in, for a value of `points`.
fn picture_side(points: f64) -> f64 {
    (line_of(points) + 3.0).max(14.0)
}

/// The room of a style `width` units wide whose picture, if it has one, is `side` across.
fn room(style: Style, width: f64, side: f64) -> Room {
    match style {
        Style::Picture(_) => Room::new(side + 4.0, 1.0, 0.0, 1.0),
        Style::Marked => Room::new(6.0, 0.0, 0.0, 0.0),
        Style::Tinted => Room::new(3.0, 1.0, 3.0, 1.0),
        Style::Pill => Room::new(7.0, 1.0, 7.0, 1.0),
        Style::Bubble => Room::new(4.0, 2.0, 4.0, 2.0 + TAIL),
        Style::Oval => Room::new(width * 0.12, 5.0, width * 0.12, 5.0),
        Style::Circle | Style::Triangle => Room::new(0.0, 0.0, 0.0, 0.0),
        Style::Heading(_) => Room::new(5.0, 2.0, 4.0, 3.0),
    }
}

/// The item whose Text callout is the words of `item` in a style: its label and value, `width` units wide, with no line and no fill.
fn words_of(style: Style, item: &Item, width: f64) -> Item {
    let mut details = vec![
        (WIDTH.caption.to_owned(), format!("{} in", number_text(width / UNITS_PER_INCH))),
        (BORDER.caption.to_owned(), "None".to_owned()),
        (FILL.caption.to_owned(), "None".to_owned()),
    ];
    let mut kept = vec![SIZE.caption, FORMAT.caption];
    if style.has_label() {
        kept.extend([SHOW.caption, POSITION.caption, LABEL.caption, LABEL_SIZE.caption]);
    } else {
        details.push((POSITION.caption.to_owned(), "Not Shown".to_owned()));
    }
    details.extend(kept.iter().filter_map(|name| settings::text(item, name).map(|v| ((*name).to_owned(), v.to_owned()))));
    Item { details, ..item.clone() }
}

/// The Text item `item`: `name` is what its field is called, `tag` the formula and picture its value is shown by, `linked` what it reads.
pub(in crate::draw::data_graphic) fn draw(item: &Item, name: &str, tag: (String, Option<String>), linked: Linked) -> Board {
    match Style::of(&item.style) {
        None => callout::draw(item, name, tag, linked),
        Some(style @ (Style::Circle | Style::Triangle)) => badge(style, item, name, tag, linked),
        Some(style) => beside(style, item, name, tag, linked),
    }
}

/// A rectangle of the whole item filled with `ink`.
fn ground((width, height): (f64, f64), ink: Ink) -> Part {
    Part::new("fill", (0.0, 0.0, width, height)).rectangle().fill(ink)
}

/// The bar at the left of an item `height` high.
fn mark(height: f64, ink: Ink) -> Part {
    Part::new("mark", (0.0, 0.0, 3.0, height)).rectangle().fill(ink)
}

/// What a style draws under its words, in an item of `size`. A picture stands at `picture`: its top left corner and its side.
fn under(style: Style, size: (f64, f64), paint: Paint, picture: ((f64, f64), f64)) -> Vec<Part> {
    let tinted = |ink: Ink| paint.filled.then(|| ground(size, ink));
    match style {
        Style::Picture(icon) => tinted(Ink::Paper).into_iter().chain(icons::parts(icon, picture.0, picture.1)).collect(),
        Style::Marked => vec![mark(size.1, Ink::Teal)],
        Style::Tinted => tinted(Ink::Mist).into_iter().collect(),
        Style::Pill => vec![shapes::pill(size).fill(Ink::Mist)],
        Style::Bubble => vec![shapes::painted(shapes::bubble(size, TAIL), paint.filled, paint.outlined)],
        Style::Oval => vec![shapes::painted(shapes::oval(size), paint.filled, paint.outlined)],
        Style::Heading(1) => tinted(Ink::Teal).into_iter().collect(),
        Style::Heading(2) => tinted(Ink::Paper).into_iter().collect(),
        Style::Heading(_) => tinted(Ink::Mist).into_iter().chain([mark(size.1, Ink::Rust)]).collect(),
        Style::Circle | Style::Triangle => Vec::new(),
    }
}

/// The line under an item, or round it, that its Border Type asks for. A bubble and an oval take the line round them on their own shape.
fn border(style: Style, (width, height): (f64, f64), paint: Paint) -> Option<Part> {
    let all = Part::new("border", (0.0, 0.0, width, height));
    let heading = matches!(style, Style::Heading(_));
    if paint.underlined {
        let (ink, weight) = if heading { (Ink::Teal, 2.5) } else { (Ink::Black, 1.0) };
        return Some(all.line((0.0, height), (width, height)).stroke(ink, weight));
    }
    let shaped = matches!(style, Style::Bubble | Style::Oval | Style::Circle | Style::Triangle);
    (paint.outlined && !shaped).then(|| all.rectangle().stroke(if heading { Ink::Teal } else { Ink::Black }, 1.0))
}

/// The label and the value `words` moved by `shift`, as the style writes them.
fn written(style: Style, paint: Paint, words: Vec<Part>, shift: (f64, f64)) -> impl Iterator<Item = Part> {
    // Pale letters on the solid band of the first heading.
    let pale = style == Style::Heading(1) && paint.filled;
    // A value that stands alone in a pill, a bubble or an oval stands in its middle.
    let alone = matches!(style, Style::Pill | Style::Bubble | Style::Oval) && !words.iter().any(|p| p.name == "label");
    words.into_iter().filter(|p| p.name != FIELD_PART).map(move |mut part| {
        part.frame.0 += shift.0;
        part.frame.1 += shift.1;
        let part = if pale { part.inked(Ink::Paper) } else { part };
        if alone { part.aligned(1) } else { part }
    })
}

/// A style whose words are a Text callout's, with the style's shapes round them.
fn beside(style: Style, item: &Item, name: &str, tag: (String, Option<String>), linked: Linked) -> Board {
    let asked = callout::width_of(item);
    let side = picture_side(settings::points(item, SIZE.caption, 8.0));
    let room = room(style, asked, side);
    let words_wide = (asked - room.left - room.right).max(LEAST_WORDS);
    let width = words_wide + room.left + room.right;
    let mut board = callout::draw(&words_of(style, item, words_wide), name, tag, linked);
    let words_high = board.size.1;
    let inner = if matches!(style, Style::Picture(_)) { words_high.max(side) } else { words_high };
    let size = (width, inner + room.top + room.foot);
    let paint = Paint::of(item);

    let mut parts = vec![Part::new(FIELD_PART, (0.0, 0.0, size.0, size.1)).rectangle()];
    parts.extend(under(style, size, paint, ((1.0, room.top + (inner - side) * 0.5), side)));
    // The paper of a data graphic is white, not the pale ink of the designs.
    if parts.iter().any(|p| p.name == "fill" && p.fill == Some(Ink::Paper)) {
        board.white.push("fill");
    }
    let words = std::mem::take(&mut board.parts);
    parts.extend(written(style, paint, words, (room.left, room.top + (inner - words_high) * 0.5)));
    parts.extend(border(style, size, paint));

    board.size = size;
    board.parts = parts;
    board.way = match style {
        Style::Heading(_) => step(item, ACROSS.caption, ["Right", "Left"]),
        _ => settings::callout_way(item),
    };
    board
}

/// Circle callout and Triangle callout: the value alone, in the middle of a shape.
fn badge(style: Style, item: &Item, name: &str, tag: (String, Option<String>), linked: Linked) -> Board {
    let line = line_of(settings::points(item, SIZE.caption, 8.0));
    let length =
        settings::text(item, LENGTH.caption).and_then(diacraft_calc::parse_decimal).filter(|n| n.is_finite()).map_or(1.0, |n| n.clamp(1.0, 10.0));
    let side = line + 14.0;
    let triangle = style == Style::Triangle;
    let (width, height) = if triangle { ((side + 10.0) * length, side + 4.0) } else { (side * length, side) };
    let mut board = callout::draw(&words_of(style, item, LEAST_WORDS), name, tag, linked);
    let all = (0.0, 0.0, width, height);
    let shape = if triangle { shapes::triangle((width, height)) } else { shapes::oval((width, height)) };
    let paint = Paint::of(item);
    let mut parts = vec![Part::new(FIELD_PART, all).rectangle(), shapes::painted(shape, paint.filled, paint.outlined)];
    // The value: in the middle of a circle, low in a triangle, where it is widest.
    let frame =
        if triangle { (width * 0.2, height - line - 3.0, width * 0.6, line) } else { (width * 0.1, (height - line) * 0.5, width * 0.8, line) };
    if let Some(mut value) = std::mem::take(&mut board.parts).into_iter().find(|p| p.name == TAG_PART) {
        value.frame = frame;
        // The geometry of the part is the shares of its frame, so a new frame moves and sizes it whole.
        parts.push(value.aligned(1));
    }
    parts.extend(border(style, (width, height), paint));
    board.size = (width, height);
    board.parts = parts;
    board.way = settings::callout_way(item);
    board
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/draw/data_graphic/styles/text_styles/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../../kani-tests/crates/engine/src/draw/data_graphic/styles/text_styles/kani_proofs.rs"]
mod kani_proofs;
