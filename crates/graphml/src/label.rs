//! Labels: their text, how it is set and where it stands.

mod html;
mod letters;

pub use letters::Letters;

use diacraft_color::Rgba;
use diacraft_container::text::turns_text_round;
use diacraft_container::xml::{El, Node};

use crate::budget::Budget;
use crate::error::Error;
use crate::limits::{MAX_LABEL_CHARS, MAX_SIZE};
use crate::look::Point;
use crate::notes::{Notes, class};
use crate::value::{colour, coordinate, flag, real, trimmed};

/// Families that name no face: the program that draws them puts the usual one of the computer there.
const USUAL_FAMILIES: [&str; 2] = ["Dialog", "SansSerif"];

/// Most characters of a family's name.
const MAX_FAMILY_CHARS: usize = 255;

/// What a line holds beside its characters.
const LINE_BYTES: usize = 24;

/// How the lines of a label stand.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Align {
    Left,
    #[default]
    Centre,
    Right,
}

/// How high a label stands in its node.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Level {
    Top,
    Middle,
    Bottom,
}

/// The label of a node or an edge.
#[derive(Clone, Debug, PartialEq)]
pub struct Label {
    /// Its paragraphs, with no line end in any. At least one holds a character.
    pub lines: Vec<String>,
    pub align: Align,
    /// Where the file puts it inside its node. `None` when it names no such place.
    pub level: Option<Level>,
    /// Where the middle of the label is from the middle of its node, in the file's units with y down, when the file puts it elsewhere than in the middle by a place of its own.
    pub middle: Option<Point>,
    /// `None` for a text the file gives no look.
    pub letters: Option<Letters>,
    pub hidden: bool,
    /// Whether its lines are broken to fit the width of the node. Any other label is as wide as its lines, beyond the node too.
    pub wraps: bool,
    pub background: Option<Rgba>,
}

/// What a label is of.
#[derive(Clone, Copy)]
pub(crate) struct Owner<'a> {
    /// Its id, for the notes.
    pub(crate) id: &'a str,
    pub(crate) is_node: bool,
    /// The size of a node the file gives a place.
    pub(crate) size: Option<(f64, f64)>,
}

/// Where a label stands by its node.
#[derive(Default)]
struct Place {
    align: Option<Align>,
    level: Option<Level>,
    middle: Option<Point>,
}

impl Label {
    /// The label of a node or an edge the file gives no look: a value, or the name of the node. `None` for a text with nothing to show.
    pub(crate) fn plain(text: &str, owner: &str, notes: &mut Notes) -> Option<Label> {
        Some(Label {
            lines: lines(text, owner, notes)?,
            align: Align::Centre,
            level: None,
            middle: None,
            letters: None,
            hidden: false,
            wraps: true,
            background: None,
        })
    }
}

/// The label of `owner` among its `labels`: the first that has a text. Each other one with a text is counted.
pub(crate) fn read(labels: &[&El], owner: Owner<'_>, notes: &mut Notes) -> Option<Label> {
    let mut found = None;
    for &el in labels {
        if el.attr("hasText").and_then(flag) == Some(false) || is_blank(el) {
            continue;
        }
        if found.is_some() {
            notes.add(class::LABEL_DROPPED, owner.id);
        } else {
            found = one(el, owner, notes);
        }
    }
    found
}

/// Charges what `label` holds.
pub(crate) fn hold(label: Option<&Label>, budget: &mut Budget) -> Result<(), Error> {
    let Some(label) = label else { return Ok(()) };
    let family = label.letters.as_ref().and_then(|letters| letters.family.as_ref()).map_or(0, String::len);
    budget.text(label.lines.iter().map(|line| line.len().saturating_add(LINE_BYTES)).fold(family, usize::saturating_add))
}

fn one(el: &El, owner: Owner<'_>, notes: &mut Notes) -> Option<Label> {
    let text = text(el);
    let text = if html::is_html(&text) {
        notes.add(class::LABEL_HTML_AS_TEXT, owner.id);
        html::text(&text)
    } else {
        text
    };
    let lines = lines(&text, owner.id, notes)?;
    let place = if owner.is_node { place(el, owner, notes) } else { Place::default() };
    count_lost(el, notes);
    Some(Label {
        lines,
        align: align(el, notes).or(place.align).unwrap_or_default(),
        level: place.level,
        middle: place.middle,
        letters: Some(letters(el, notes)),
        hidden: el.attr("visible").and_then(flag) == Some(false),
        wraps: matches!(el.attr("autoSizePolicy"), Some("node_width" | "node_size")),
        background: shown_colour(el, "backgroundColor", "hasBackgroundColor").and_then(|text| checked_colour("backgroundColor", text, notes)),
    })
}

/// The text of label `el`: its own runs, without the white space that only sets its child elements apart.
fn text(el: &El) -> String {
    runs(el).collect()
}

fn runs(el: &El) -> impl Iterator<Item = &str> {
    let mut after_element = false;
    el.children.iter().filter_map(move |node| {
        after_element |= matches!(node, Node::El(_));
        crate::text::run(node).filter(|text| !(after_element && trimmed(text).is_empty()))
    })
}

fn is_blank(el: &El) -> bool {
    runs(el).all(|run| trimmed(run).is_empty())
}

/// The paragraphs of `text`, which is cut at the most a label shows. `None` for a text of white space alone or of nothing once the characters that turn text round are
/// left out.
fn lines(text: &str, owner: &str, notes: &mut Notes) -> Option<Vec<String>> {
    if trimmed(text).is_empty() {
        return None;
    }
    let end = text.char_indices().nth(MAX_LABEL_CHARS).map(|(at, _)| at);
    if end.is_some() {
        notes.add(class::LABEL_CUT, owner);
    }
    let shown = text.get(..end.unwrap_or(text.len())).unwrap_or(text);
    let lines: Vec<String> = shown.split('\n').map(|line| line.chars().filter(|c| *c != '\r' && !turns_text_round(*c)).collect()).collect();
    (!lines.iter().all(String::is_empty)).then_some(lines)
}

/// Where the file puts the label of a node: at one of the places inside it, or where the label's own box is. One that is outside and gives no box is counted.
fn place(el: &El, owner: Owner<'_>, notes: &mut Notes) -> Place {
    match el.attr("modelName") {
        None | Some("internal") => {
            let Some(position) = el.attr("modelPosition") else { return Place::default() };
            let align = match position {
                "l" | "tl" | "bl" => Align::Left,
                "r" | "tr" | "br" => Align::Right,
                _ => Align::Centre,
            };
            let level = match position {
                "t" | "tl" | "tr" => Level::Top,
                "b" | "bl" | "br" => Level::Bottom,
                _ => Level::Middle,
            };
            Place { align: Some(align), level: Some(level), middle: None }
        }
        Some(model) => {
            let middle = owner.size.and_then(|size| middle(el, size));
            // What a place of this model means is in an element the format says nothing of, so a label with no box may well be in the middle.
            if middle.is_none() && model != "custom" {
                notes.add(class::LABEL_MOVED, owner.id);
            }
            // So near the middle of the node, a label is in it.
            const CENTRED: f64 = 1.0;
            Place { middle: middle.filter(|(x, y)| x.abs() > CENTRED || y.abs() > CENTRED), ..Place::default() }
        }
    }
}

/// The middle of the box of label `el`, whose corner is measured from that of a node of `size`, from the middle of the node. `None` for a label with no box.
fn middle(el: &El, size: (f64, f64)) -> Option<Point> {
    let number = |name: &str| coordinate(el.attr(name)?);
    let along = |corner: f64, length: f64, size: f64| corner + (length - size) * 0.5;
    Some((along(number("x")?, number("width")?, size.0), along(number("y")?, number("height")?, size.1)))
}

fn align(el: &El, notes: &mut Notes) -> Option<Align> {
    let name = el.attr("alignment")?;
    let found = match name {
        "left" => Some(Align::Left),
        "center" => Some(Align::Centre),
        "right" => Some(Align::Right),
        _ => None,
    };
    if found.is_none() {
        notes.invalid("alignment", name);
    }
    found
}

fn letters(el: &El, notes: &mut Notes) -> Letters {
    let size = el.attr("fontSize").and_then(|text| {
        let size = size(text);
        if size.is_none() {
            notes.invalid("fontSize", text);
        }
        size
    });
    let (bold, italic) = match el.attr("fontStyle") {
        None | Some("plain") => (false, false),
        Some("bold") => (true, false),
        Some("italic") => (false, true),
        Some("bolditalic") => (true, true),
        Some(name) => {
            notes.invalid("fontStyle", name);
            (false, false)
        }
    };
    let family = el.attr("fontFamily").filter(|name| !name.is_empty() && !USUAL_FAMILIES.contains(name)).and_then(|name| {
        let is_one = name.chars().count() <= MAX_FAMILY_CHARS && !name.chars().any(char::is_control);
        if !is_one {
            notes.invalid("fontFamily", name);
        }
        is_one.then(|| name.to_owned())
    });
    let colour = el.attr("textColor").and_then(|text| checked_colour("textColor", text, notes));
    Letters {
        family,
        size: size.unwrap_or(Letters::USUAL.size),
        bold,
        italic,
        underline: el.attr("underlinedText").and_then(flag) == Some(true),
        colour: colour.unwrap_or(Letters::USUAL.colour),
    }
}

/// A font size: above 0 and at most the largest.
fn size(text: &str) -> Option<f64> {
    real(trimmed(text)).filter(|size| *size > 0.0 && *size <= MAX_SIZE)
}

/// The colour attribute `name` of `el`, when it has one and `shown` does not say that it is not drawn.
fn shown_colour<'a>(el: &'a El, name: &str, shown: &str) -> Option<&'a str> {
    el.attr(name).filter(|_| el.attr(shown).and_then(flag) != Some(false))
}

/// The colour `text`, the value of attribute `name`. One that is none is counted.
pub(crate) fn checked_colour(name: &str, text: &str, notes: &mut Notes) -> Option<Rgba> {
    let found = colour(text);
    if found.is_none() {
        notes.invalid(name, text);
    }
    found
}

/// Counts what the drawing has no place for: the border of a label, its turn and its icon.
fn count_lost(el: &El, notes: &mut Notes) {
    if shown_colour(el, "lineColor", "hasLineColor").is_some() {
        notes.add(class::LABEL_STYLE_DROPPED, "lineColor");
    }
    if let Some(text) = el.attr("rotationAngle") {
        match real(trimmed(text)) {
            Some(angle) if angle % 360.0 == 0.0 => {}
            Some(_) => notes.add(class::LABEL_STYLE_DROPPED, "rotationAngle"),
            None => notes.invalid("rotationAngle", text),
        }
    }
    for name in ["icon", "image"] {
        if el.attr(name).is_some_and(|address| !address.is_empty()) {
            notes.add(class::LABEL_STYLE_DROPPED, name);
            notes.add(class::EXTERNAL_IGNORED, name);
        }
    }
    if el.attr("iconData").is_some_and(|name| !name.is_empty()) {
        notes.add(class::LABEL_STYLE_DROPPED, "iconData");
    }
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/graphml/src/label/tests.rs"]
mod tests;
