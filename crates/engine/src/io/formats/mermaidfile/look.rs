//! The styles of a flowchart as cells: the look that classes and styles ask for.

mod looks;

pub(super) use looks::Looks;

use diacraft_color::Rgba;
use diacraft_doc::{Cell, Section, Sheet};
use diacraft_mermaid::notes::class;
use diacraft_mermaid::{Notes, Paint, Style};
use diacraft_mxfile::style::colour::{self, Spec};
use diacraft_text::style;

use crate::graphpage::cells::{paint, points, put};
use crate::stencil::{plain, text_row};

/// The size of the letters of a drawing where no style gives another, in points: that of the masters of Basic Flowchart, which most nodes are.
const LETTERS: f64 = 8.0;

/// `LinePattern` of no line, and of one of dashes.
const NO_LINE: f64 = 0.0;
const DASHES: f64 = 2.0;

/// Sizes of letters closer than this are one, in points: a master holds its own in inches.
const SAME_SIZE: f64 = 1.0e-6;

/// What a style asks for of the drawing. `None` leaves what the shape or the connector has.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Look {
    /// `Some(None)` is no fill.
    fill: Option<Option<Rgba>>,
    /// `Some(None)` is no line.
    line: Option<Option<Rgba>>,
    /// In points. A line of no width is none.
    width: Option<f64>,
    is_dashed: Option<bool>,
    text: Option<Rgba>,
    is_bold: Option<bool>,
    is_italic: Option<bool>,
    /// The size of the letters, in points.
    letters: Option<f64>,
}

impl Look {
    fn of(style: &Style, notes: &mut Notes) -> Look {
        let mut colour = |text: &str| {
            let known = rgba(text);
            if known.is_none() {
                notes.add(class::COLOUR_UNKNOWN, text);
            }
            known
        };
        let mut paint = |paint: &Option<Paint>| match paint {
            None => None,
            Some(Paint::Nothing) => Some(None),
            Some(Paint::Colour(text)) => colour(text).map(Some),
        };
        let (fill, line) = (paint(&style.fill), paint(&style.stroke));
        Look {
            fill,
            line,
            width: style.stroke_width,
            is_dashed: style.is_dashed,
            text: style.colour.as_deref().and_then(colour),
            is_bold: style.is_bold,
            is_italic: style.is_italic,
            letters: style.letters,
        }
    }

    /// This look with what `later` asks for over it.
    fn under(self, later: Look) -> Look {
        Look {
            fill: later.fill.or(self.fill),
            line: later.line.or(self.line),
            width: later.width.or(self.width),
            is_dashed: later.is_dashed.or(self.is_dashed),
            text: later.text.or(self.text),
            is_bold: later.is_bold.or(self.is_bold),
            is_italic: later.is_italic.or(self.is_italic),
            letters: later.letters.or(self.letters),
        }
    }

    /// The width of the line, in points, where the look gives one.
    pub(super) fn width(&self) -> Option<f64> {
        self.width
    }

    /// The size of the letters, in points.
    pub(super) fn letters(&self) -> f64 {
        self.letters.unwrap_or(LETTERS)
    }

    /// The bits of the `Style` cell.
    pub(super) fn letter_style(&self) -> u8 {
        let bit = |is_on: Option<bool>, bit| if is_on == Some(true) { bit } else { 0 };
        bit(self.is_bold, style::BOLD) | bit(self.is_italic, style::ITALIC)
    }

    pub(super) fn write_fill(&self, sheet: &mut Sheet) {
        match self.fill {
            Some(Some(colour)) => {
                paint(sheet, ("FillForegnd", "FillForegndTrans"), colour);
                put(sheet, "FillPattern", plain(1.0));
            }
            Some(None) => put(sheet, "FillPattern", plain(0.0)),
            None => {}
        }
    }

    pub(super) fn write_line(&self, sheet: &mut Sheet) {
        if let Some(Some(colour)) = self.line {
            paint(sheet, ("LineColor", "LineColorTrans"), colour);
        }
        if let Some(width) = self.width.filter(|width| *width > 0.0) {
            put(sheet, "LineWeight", points(width));
        }
        if self.line == Some(None) || self.width == Some(0.0) {
            put(sheet, "LinePattern", plain(NO_LINE));
        } else if self.is_dashed == Some(true) {
            put(sheet, "LinePattern", plain(DASHES));
        }
    }

    /// Writes how the letters are set in the first `Character` row of a shape that has them `theirs` points large: what the look says of them, and their size where it is another.
    pub(super) fn write_letters(&self, sheet: &mut Sheet, theirs: f64) {
        let mut cells: Vec<(&str, Cell)> = Vec::new();
        if let Some(colour) = self.text {
            cells.push(("Color", crate::graphpage::cells::colour(colour)));
            if colour.a < u8::MAX {
                cells.push(("ColorTrans", plain(colour.transparency())));
            }
        }
        if self.is_bold.is_some() || self.is_italic.is_some() {
            cells.push(("Style", plain(f64::from(self.letter_style()))));
        }
        if (self.letters() - theirs).abs() > SAME_SIZE {
            cells.push(("Size", points(self.letters())));
        }
        if !cells.is_empty() {
            let mut characters = Section::new("Character", None);
            characters.rows.push(text_row("Character", 0, cells));
            sheet.push_section(std::sync::Arc::new(characters));
        }
    }
}

/// The colour `text` is in CSS. The words draw.io's styles add to it are no colour here.
fn rgba(text: &str) -> Option<Rgba> {
    match colour::parse(text)? {
        Spec::Colour(colour) => Some(Rgba::rgba(colour.r, colour.g, colour.b, colour.a)),
        _ => None,
    }
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/io/formats/mermaidfile/look/tests.rs"]
mod tests;
