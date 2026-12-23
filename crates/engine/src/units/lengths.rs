//! The units a page's measurements show in, and what a number field takes and shows in them (
//! "Units and arithmetic in Size & Position"; `docs/commands/page.md`
//!
//! The page's measurement units are the `U` of its `DrawingScale`, and `V`
//! holds inches whatever `U` says, so choosing units changes how lengths read and nothing else. The codes are `U` values,
//! a unit of time counts a drawing inch as an elapsed day,
//! and the short names are the formula's short forms and the snap labels'. A
//! field takes units and the four operations with parentheses, a comma between values is refused, and a number with no
//! unit is in the field's unit ([`parse_length`]). Everything is held in inches; the window turns that into the drawing's units.

mod dim;
mod parser;

pub use dim::Dim;

use diacraft_units::{Measure, Unit, parse_unit};
use parser::Parser;

/// The Measurement units list, in its order.
pub const MEASURE_UNITS: [MeasureUnit; 20] = [
    entry("Inches", Unit::InchFine),
    entry("Feet and Inches", Unit::FeetInches),
    entry("Yards", Unit::Yard),
    entry("Miles", Unit::MileFine),
    entry("Inches (decimal)", Unit::Inch),
    entry("Feet (decimal)", Unit::Foot),
    entry("Miles (decimal)", Unit::Mile),
    entry("Millimeters", Unit::Millimetre),
    entry("Centimeters", Unit::Centimetre),
    entry("Meters", Unit::Metre),
    entry("Kilometers", Unit::Kilometre),
    entry("Picas", Unit::Pica),
    entry("Points", Unit::Point),
    entry("Ciceros", Unit::Cicero),
    entry("Didots", Unit::Didot),
    entry("Weeks", Unit::ElapsedWeek),
    entry("Days", Unit::ElapsedDay),
    entry("Hours", Unit::ElapsedHour),
    entry("Minutes", Unit::ElapsedMinute),
    entry("Seconds", Unit::ElapsedSecond),
];

/// The longest text a field is worked out from, in characters.
pub const MAX_CHARS: usize = 120;

/// The magnitude from which a number is shown with a power of ten.
const BIGGEST_PLAIN: f64 = 1.0e12;

/// One entry of Page Properties' Measurement units list: the words it shows and the unit it gives the page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MeasureUnit {
    /// The words the list shows: `Feet and Inches`.
    pub name: &'static str,
    /// The unit, whose code is the `U` the page's `DrawingScale` is given.
    pub unit: Unit,
}

#[derive(Clone, Debug, PartialEq)]
enum Token {
    Number(f64),
    Word(String),
    Plus,
    Minus,
    Star,
    Slash,
    Open,
    Close,
}

/// What a field reads a word as: the measures it takes, and what a plain number is.
#[derive(Clone, Copy, Debug)]
struct Field {
    dim: Dim,
    /// A unit of time is a word the field takes (its own unit is one).
    durations: bool,
}

impl Field {
    fn takes(self, unit: Unit) -> bool {
        match (self.dim, unit.measure()) {
            (Dim::Length, Measure::Length) => true,
            (Dim::Length, Measure::Duration) => self.durations,
            (Dim::Angle, Measure::Angle) => true,
            _ => false,
        }
    }
}

const fn entry(name: &'static str, unit: Unit) -> MeasureUnit {
    MeasureUnit { name, unit }
}

/// The entry of the list that is `unit`, if it is one of the twenty.
pub fn measure_unit(unit: Unit) -> Option<&'static MeasureUnit> {
    MEASURE_UNITS.iter().find(|m| m.unit == unit)
}

/// The entry a text names, in any case and with the spaces at its ends ignored: its `U` code (`IN_F`, `mm`, `ew`) or its words (`Feet and Inches`). `None` for anything else.
pub(crate) fn measure_unit_named(text: &str) -> Option<&'static MeasureUnit> {
    let text = text.trim();
    MEASURE_UNITS
        .iter()
        .find(|m| m.unit.code().eq_ignore_ascii_case(text))
        .or_else(|| MEASURE_UNITS.iter().find(|m| m.name.eq_ignore_ascii_case(text)))
}

/// Whether a page's measurements may show in `unit`: a length, or a unit of time.
pub fn shows_measurements(unit: Unit) -> bool {
    matches!(unit.measure(), Measure::Length | Measure::Duration)
}

/// The units a page's measurements show in, from the `U` text of its `DrawingScale`: the unit it names when that is a length or a unit of time, and the inch otherwise (a cell
/// with no `U`, or one that names an angle, holds inches).
pub fn page_unit(code: &str) -> Unit {
    parse_unit(code).filter(|u| shows_measurements(*u)).unwrap_or(Unit::Inch)
}

/// The drawing inches in one of the page's measurement unit (a day is an inch): a foot for feet and inches (whose number counts inches), as the grid's ladder
/// and a plain number typed count it; 1 for a unit with no factor.
pub fn inches_per_unit(unit: Unit) -> f64 {
    let per = if unit == Unit::FeetInches { 12.0 } else { unit.base_per_unit() };
    if per.is_finite() && per > 0.0 { per } else { 1.0 }
}

/// The unit a scale cell written in `unit` takes on a page whose `DrawingScale` is in `drawing` and whose `PageScale` is in `paper` (ours): an inch
/// or a mile is written in the fractional form (`IN_F`, `MI_F`) when the page is fractional, which its drawing side says when it is a form of the inch or the mile and its paper side
/// says otherwise (a page at 1/4" = 1' 0" has its drawing side in feet). So a scale chosen from the list, whose lengths are in plain inches, keeps a new US drawing in Inches.
pub fn scale_form(unit: Unit, drawing: Unit, paper: Unit) -> Unit {
    let decides = |u: Unit| matches!(u, Unit::Inch | Unit::InchFine | Unit::Mile | Unit::MileFine);
    let fractional = |u: Unit| matches!(u, Unit::InchFine | Unit::MileFine);
    let page_fractional = if decides(drawing) { fractional(drawing) } else { fractional(paper) };
    match unit {
        Unit::Inch if page_fractional => Unit::InchFine,
        Unit::Mile if page_fractional => Unit::MileFine,
        other => other,
    }
}

/// The unit the paper side of a page's scale takes when its measurement units become `units` (ours): the two forms of the inch, and of the
/// mile, are tied, so a paper side in one form follows units chosen in the other (Inches (decimal) on a page whose paper side is in fractional inches makes it decimal); a paper
/// side in any other unit, or units that are no inch or mile, leave it as it is (`None`).
pub(crate) fn tied_paper_unit(units: Unit, paper: Unit) -> Option<Unit> {
    let inch = |u: Unit| matches!(u, Unit::Inch | Unit::InchFine);
    let mile = |u: Unit| matches!(u, Unit::Mile | Unit::MileFine);
    ((inch(units) && inch(paper)) || (mile(units) && mile(paper))).then_some(units).filter(|u| *u != paper)
}

/// The unit a page's rulers write their numbers in (the project rule): the inch on a page in feet and inches, whose rulers count inches
/// (a ruler in feet, halved from an eighth of a foot, would write a number only every foot), the point and the didot for the compounds of picas and ciceros, and the
/// page's unit otherwise.
pub fn ruler_unit(unit: Unit) -> Unit {
    match unit {
        Unit::FeetInches => Unit::Inch,
        Unit::PicaPoints => Unit::Point,
        Unit::CiceroDidot => Unit::Didot,
        other => other,
    }
}

/// The short name a number is followed by in `unit`; for a unit the rule names none, its formula suffix in lower case, or
/// nothing. The fractional forms take their decimal unit's (`IN_F` is `in`).
pub fn short_name(unit: Unit) -> String {
    let name = match unit {
        Unit::Inch | Unit::InchFine => "in",
        Unit::Foot | Unit::FeetInches => "ft",
        Unit::Yard => "yd",
        Unit::Mile | Unit::MileFine => "mi",
        Unit::Millimetre => "mm",
        Unit::Centimetre => "cm",
        Unit::Metre => "m",
        Unit::Kilometre => "km",
        Unit::Point => "pt",
        Unit::Pica => "p",
        Unit::Cicero => "c",
        Unit::Didot => "d",
        Unit::ElapsedWeek => "ew.",
        Unit::ElapsedDay => "ed.",
        Unit::ElapsedHour => "eh.",
        Unit::ElapsedMinute => "em.",
        Unit::ElapsedSecond => "es.",
        other => return other.suffix().unwrap_or("").to_lowercase(),
    };
    name.to_owned()
}

fn tokens(text: &str) -> Result<Vec<Token>, String> {
    let chars: Vec<char> = text.chars().collect();
    let mut out = Vec::new();
    let mut at = 0;
    while let Some(c) = chars.get(at).copied() {
        match c {
            c if c.is_whitespace() => at += 1,
            ',' | ';' => return Err("A comma between values is not allowed. Write one value, with its unit or units: 1 ft. 5 in.".to_owned()),
            '+' => {
                out.push(Token::Plus);
                at += 1;
            }
            '-' | '\u{2212}' => {
                out.push(Token::Minus);
                at += 1;
            }
            '*' | '\u{d7}' => {
                out.push(Token::Star);
                at += 1;
            }
            '/' | '\u{f7}' => {
                out.push(Token::Slash);
                at += 1;
            }
            '(' => {
                out.push(Token::Open);
                at += 1;
            }
            ')' => {
                out.push(Token::Close);
                at += 1;
            }
            // The prime and the double prime (and the ASCII marks for them) are the foot and the inch.
            '\'' | '\u{2032}' => {
                out.push(Token::Word("ft".to_owned()));
                at += 1;
            }
            '"' | '\u{2033}' => {
                out.push(Token::Word("in".to_owned()));
                at += 1;
            }
            '\u{b0}' => {
                out.push(Token::Word("deg".to_owned()));
                at += 1;
            }
            c if c.is_ascii_digit() || c == '.' => {
                let start = at;
                while chars.get(at).is_some_and(|d| d.is_ascii_digit() || *d == '.') {
                    at += 1;
                }
                let literal: String = chars.get(start..at).unwrap_or_default().iter().collect();
                let n: f64 = literal.parse().map_err(|_| format!("`{literal}` is not a number."))?;
                if !n.is_finite() {
                    return Err(format!("`{literal}` is not a number."));
                }
                out.push(Token::Number(n));
            }
            c if c.is_alphabetic() => {
                let start = at;
                while chars.get(at).is_some_and(|d| d.is_alphabetic()) {
                    at += 1;
                }
                let mut word: String = chars.get(start..at).unwrap_or_default().iter().collect();
                // A unit may end in a full stop (`ft.`, `in.`, `ed.`): that stop is part of it.
                if chars.get(at) == Some(&'.') {
                    at += 1;
                }
                word.make_ascii_lowercase();
                out.push(Token::Word(word));
            }
            other => return Err(format!("`{other}` is not allowed in a measurement.")),
        }
    }
    Ok(out)
}

/// Works out what `text` says, in the base unit of `dim` (inches or degrees); a plain number is in `default`, the unit the field shows. The error is
/// words for the person.
///
/// The arithmetic is ours (only that the four operations work): a value is a number in the base unit with a dimension, 1
/// for a length or an angle and 0 for a plain number. A sum or a difference of a length and a plain number takes the plain number in the field's
/// unit; a product or a quotient of a length and a plain number is a length; a length times a length, and a plain number divided by a length, are
/// refused; a length over a length is a plain number. A quantity written `1 ft. 5 in.` (a number and a unit, then another number and a unit) is the
/// sum of the two.
fn evaluate(text: &str, dim: Dim, default: Unit) -> Result<f64, String> {
    if text.chars().count() > MAX_CHARS {
        return Err(format!("A measurement is at most {MAX_CHARS} characters."));
    }
    let tokens = tokens(text)?;
    if tokens.is_empty() {
        return Err("Type a value.".to_owned());
    }
    // A plain number on a page in feet and inches is feet.
    let default_factor = if default == Unit::FeetInches { 12.0 } else { default.to_internal(1.0) };
    let field = Field { dim, durations: default.measure() == Measure::Duration };
    let mut parser =
        Parser { tokens: &tokens, at: 0, field, default: if default_factor.is_finite() && default_factor > 0.0 { default_factor } else { 1.0 } };
    let value = parser.expression(0)?;
    if parser.at < tokens.len() {
        return Err(match tokens.get(parser.at) {
            Some(Token::Close) => "A parenthesis is closed that was not opened.".to_owned(),
            _ => "That is not a measurement. Check the operators and the units.".to_owned(),
        });
    }
    let number = if value.dimension == 0 { value.number * parser.default } else { value.number };
    if number.is_finite() { Ok(number) } else { Err("That value is too large.".to_owned()) }
}

/// A length typed in a field, in inches (the drawing's own, before the page's scale). A plain number is in `unit`, the unit the field shows; on a page in a unit of time a
/// duration is taken too, a day being an inch.
pub fn parse_length(text: &str, unit: Unit) -> Result<f64, String> {
    evaluate(text, Dim::Length, unit)
}

/// An angle typed in a field, in degrees. A plain number is in degrees.
pub fn parse_angle(text: &str) -> Result<f64, String> {
    evaluate(text, Dim::Angle, Unit::Degree).map(|base| Unit::Degree.from_internal(base))
}

/// A number the way a field shows it: at most four places, no trailing zeros.
pub fn number_text(n: f64) -> String {
    if !n.is_finite() {
        return "0".to_owned();
    }
    // A number this large (a coordinate a hostile file holds) is shown rounded, as `1.5e119`, not as a hundred digits.
    if n.abs() >= BIGGEST_PLAIN {
        let text = format!("{n:.4e}");
        return match text.split_once('e') {
            Some((mantissa, power)) => format!("{}e{power}", mantissa.trim_end_matches('0').trim_end_matches('.')),
            None => text,
        };
    }
    let rounded = (n * 1.0e4).round() / 1.0e4;
    let rounded = if rounded == 0.0 { 0.0 } else { rounded };
    let text = format!("{rounded:.4}");
    text.trim_end_matches('0').trim_end_matches('.').to_owned()
}

/// A length in inches as a field shows it, in `unit`: `2.5 in`, `3 ft. 6 in.`, `2 ew.`.
pub fn length_text(inches: f64, unit: Unit) -> String {
    if unit == Unit::FeetInches {
        return feet_inches_text(inches);
    }
    let name = short_name(unit);
    let value = number_text(unit.from_internal(inches));
    if name.is_empty() { value } else { format!("{value} {name}") }
}

/// A length in inches as whole feet and the inches left, to four places: `3 ft. 6 in.`. A length too large to count in feet shows in feet alone.
fn feet_inches_text(inches: f64) -> String {
    if !inches.is_finite() {
        return "0 ft. 0 in.".to_owned();
    }
    let magnitude = inches.abs();
    let feet = (magnitude / 12.0).floor();
    if feet >= BIGGEST_PLAIN {
        return format!("{} ft.", number_text(inches / 12.0));
    }
    let left = ((magnitude - feet * 12.0) * 1.0e4).round() / 1.0e4;
    // Inches that round up to a whole foot carry over.
    let (feet, left) = if left >= 12.0 { (feet + 1.0, 0.0) } else { (feet, left) };
    let sign = if inches < 0.0 && (feet > 0.0 || left > 0.0) { "-" } else { "" };
    format!("{sign}{} ft. {} in.", number_text(feet), number_text(left))
}

/// An angle in degrees as a field shows it, kept from 0 up to 360: `90 deg`. A turn of nothing is `0 deg`.
pub fn angle_text(degrees: f64) -> String {
    let d = if degrees.is_finite() { degrees.rem_euclid(360.0) } else { 0.0 };
    // A turn that is a hair short of a whole one (an angle kept as radians) reads as no turn.
    let d = if (360.0 - d).abs() < 1.0e-6 { 0.0 } else { d };
    format!("{} deg", number_text(d))
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/engine/src/units/lengths/tests.rs"]
mod tests;
