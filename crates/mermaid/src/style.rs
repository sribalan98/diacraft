//! Style lists: `property:value` pairs as in CSS, with a comma between two.

use crate::limits::{LETTER_POINTS, MAX_COLOUR_BYTES, MAX_LINE_POINTS};
use crate::notes::{Notes, class};

/// A colour a style asks for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Paint {
    /// `none` or `transparent`.
    Nothing,
    /// A CSS colour as it is written. Whether it is one is for whoever draws it.
    Colour(String),
}

/// What a style asks for. `None` is a property it does not name.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Style {
    pub fill: Option<Paint>,
    pub stroke: Option<Paint>,
    /// The width of the line, in points.
    pub stroke_width: Option<f64>,
    /// Whether the line is dashed.
    pub is_dashed: Option<bool>,
    /// The colour of the text.
    pub colour: Option<String>,
    pub is_bold: Option<bool>,
    pub is_italic: Option<bool>,
    /// The size of the letters, in points.
    pub letters: Option<f64>,
}

impl Style {
    /// Reads `list`. A property or a value that is not read is counted by the property's name.
    pub(crate) fn read(list: &str, notes: &mut Notes) -> Style {
        let mut style = Style::default();
        for pair in pairs(list) {
            let (name, value) = pair.split_once(':').unwrap_or((&pair, ""));
            let (name, value) = (name.trim().to_ascii_lowercase(), value.trim());
            if !(name.is_empty() && value.is_empty()) && style.set(&name, value).is_none() {
                notes.add(class::STYLE_UNSUPPORTED, &name);
            }
        }
        style
    }

    /// Takes one property. `None` when the property or its value is not read.
    fn set(&mut self, name: &str, value: &str) -> Option<()> {
        match name {
            "fill" => self.fill = Some(paint(value)?),
            "stroke" => self.stroke = Some(paint(value)?),
            "color" => self.colour = Some(colour(value)?),
            "stroke-width" => self.stroke_width = Some(points(value).filter(|width| *width <= MAX_LINE_POINTS)?),
            "stroke-dasharray" => self.is_dashed = Some(!matches!(filled(value)?, "0" | "none")),
            "font-size" => self.letters = Some(points(value).filter(|size| LETTER_POINTS.contains(size))?),
            "font-weight" => self.is_bold = Some(is_bold(value)?),
            "font-style" => {
                self.is_italic = Some(match value {
                    "italic" | "oblique" => true,
                    "normal" => false,
                    _ => return None,
                });
            }
            _ => return None,
        }
        Some(())
    }

    /// Takes every property that `later` names.
    pub(crate) fn take(&mut self, later: Style) {
        let Style { fill, stroke, stroke_width, is_dashed, colour, is_bold, is_italic, letters } = later;
        self.fill = fill.or(self.fill.take());
        self.stroke = stroke.or(self.stroke.take());
        self.stroke_width = stroke_width.or(self.stroke_width);
        self.is_dashed = is_dashed.or(self.is_dashed);
        self.colour = colour.or(self.colour.take());
        self.is_bold = is_bold.or(self.is_bold);
        self.is_italic = is_italic.or(self.is_italic);
        self.letters = letters.or(self.letters);
    }
}

/// The pairs of `list`: what stands between its commas, but for a comma in brackets and one after a backslash, which is part of a value.
fn pairs(list: &str) -> Vec<String> {
    let mut all = vec![String::new()];
    let mut depth = 0_usize;
    let mut chars = list.chars().peekable();
    while let Some(c) = chars.next() {
        match c {
            '(' => depth = depth.saturating_add(1),
            ')' => depth = depth.saturating_sub(1),
            _ => {}
        }
        if c == ',' && depth == 0 {
            all.push(String::new());
        } else if let Some(pair) = all.last_mut() {
            pair.push(if c == '\\' { chars.next_if_eq(&',').unwrap_or(c) } else { c });
        }
    }
    all
}

/// `value`, unless it is empty.
fn filled(value: &str) -> Option<&str> {
    Some(value).filter(|value| !value.is_empty())
}

/// `value`, when it can be a colour: no colour is longer than the most a style is copied with, once for each of many links.
fn colour(value: &str) -> Option<String> {
    filled(value).filter(|value| value.len() <= MAX_COLOUR_BYTES).map(str::to_owned)
}

fn paint(value: &str) -> Option<Paint> {
    let is_nothing = value.eq_ignore_ascii_case("none") || value.eq_ignore_ascii_case("transparent");
    if is_nothing { Some(Paint::Nothing) } else { colour(value).map(Paint::Colour) }
}

fn is_bold(value: &str) -> Option<bool> {
    match value {
        "bold" => Some(true),
        "normal" => Some(false),
        _ => value.parse::<u16>().ok().filter(|weight| (1..=1_000).contains(weight)).map(|weight| weight >= 600),
    }
}

/// A CSS pixel is 1/96 inch, and a point 1/72.
fn pixels_to_points(pixels: f64) -> f64 {
    pixels * 0.75
}

/// A length in points: a number of pixels, with `px` or nothing after it, or of points with `pt`. `None` for another unit and for a number below 0 or past any.
fn points(value: &str) -> Option<f64> {
    let (number, in_points) = match value.strip_suffix("pt") {
        Some(number) => (number, true),
        None => (value.strip_suffix("px").unwrap_or(value), false),
    };
    let number = number.trim_end();
    if !number.starts_with(|c: char| c.is_ascii_digit() || c == '.') {
        return None;
    }
    let number = number.parse::<f64>().ok().filter(|number| number.is_finite())?;
    Some(if in_points { number } else { pixels_to_points(number) })
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/mermaid/src/style/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../kani-tests/crates/mermaid/src/style/kani_proofs.rs"]
mod kani_proofs;
