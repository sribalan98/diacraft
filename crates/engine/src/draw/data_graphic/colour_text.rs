//! The text of a `visDGColorItem` row, read and written.
//!
//! * **The text** is the item's number in decimal digits, the field between single quotes, one character, `A` or `0`, and two tables, `D0` (the unique-value rows) and
//!   `R0` (the range rows), each tag once, **the table of the method in use first**. A unique-value row is `('value',fill,text)` and a range row `('lo','hi',fill,text)`, the parts
//!   separated by a comma. A colour is `u` (none), `'Theme(RGB(r, g, b))'` or `'RGB(r,g,b)'`.
//! * **The reader** takes both table orders and optional spaces after commas. A text in another form (another character, a tag missing or given twice, a bound that
//!   is not a number, an unknown colour form, an open bracket or quote, trailing text, a value that holds a quote) is not read whole. At most [`MAX_ASSIGNMENTS`] rows in a table.
//! * **The writer** writes a colour as the reference does: none as `u`, the THEME of an RGB colour as it is held, and a `#rrggbb` (a colour picked in the palette, a
//!   theme colour picked, a colour given to a command) as the RGB colour of its value. A value or a bound that holds a quote, a bound that is no number, or a colour that is none of these (a
//!   `theme:` word of the commands, which follows the theme as an RGB colour would not) has no such text, and DiaCraft's own rows hold the item.

use diacraft_doc::MAX_NAME_CHARS;

use super::colour::theme_of_rgb;
use super::definition::{Assignment, ColoringMethod, Item, MAX_ASSIGNMENTS, MAX_FIELD_CHARS, MAX_VALUE_CHARS, Matches};
use crate::formatting::Rgb;

/// The two characters that follow the field.
pub(super) const TEXT_FIELD: char = 'A';
pub(super) const NUMBER_FIELD: char = '0';

/// A `visDGColorItem` text read whole: the item's number and field, the character that follows the field, the method of the table that comes first, and the rows of both tables.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct Read {
    pub number: u32,
    pub field: String,
    pub character: char,
    pub method: ColoringMethod,
    pub rows: Vec<Assignment>,
    pub other: Vec<Assignment>,
}

/// What is left of a text still to be read.
struct Cursor<'t>(&'t str);

impl<'t> Cursor<'t> {
    fn eat(&mut self, text: &str) -> bool {
        match self.0.strip_prefix(text) {
            Some(rest) => {
                self.0 = rest;
                true
            }
            None => false,
        }
    }

    fn spaces(&mut self) {
        self.0 = self.0.trim_start_matches(' ');
    }

    /// A text between single quotes, with no quote in it.
    fn quoted(&mut self) -> Option<&'t str> {
        let inner = self.0.strip_prefix('\'')?;
        let (text, rest) = super::saved::up_to(inner, "'")?;
        self.0 = rest;
        Some(text)
    }

    /// A comma and the spaces after it.
    fn comma(&mut self) -> bool {
        let found = self.eat(",");
        self.spaces();
        found
    }
}

/// The three numbers of the inside of `RGB(r, g, b)`.
pub(super) fn three(inner: &str) -> Option<(u8, u8, u8)> {
    let mut parts = inner.split(',').map(|part| part.trim().parse::<u8>().ok());
    let (r, g, b) = (parts.next()??, parts.next()??, parts.next()??);
    parts.next().is_none().then_some((r, g, b))
}

/// The numbers of `RGB(r, g, b)`, with or without spaces and in any letter case.
fn rgb_of(text: &str) -> Option<(u8, u8, u8)> {
    let lower = text.trim().to_ascii_lowercase();
    three(lower.strip_prefix("rgb(")?.strip_suffix(')')?)
}

/// A colour of the text, as the model holds it: `u` is none (the empty text), the THEME of an RGB colour is kept as the file's form with a comma and a space, and an RGB colour is `#rrggbb`.
fn colour(cursor: &mut Cursor<'_>) -> Option<String> {
    if cursor.eat("u") {
        return Some(String::new());
    }
    let inner = cursor.quoted()?;
    if inner.chars().count() > MAX_NAME_CHARS {
        return None;
    }
    if let Some((r, g, b)) = theme_of_rgb(inner) {
        return Some(format!("Theme(RGB({r}, {g}, {b}))"));
    }
    let (r, g, b) = rgb_of(inner)?;
    Some(Rgb(r, g, b).hex())
}

fn number(text: &str) -> bool {
    diacraft_calc::parse_decimal(text.trim()).is_some_and(f64::is_finite)
}

/// The rows of one table, from after its tag: each a bracket of `parts` parts.
fn table_rows(cursor: &mut Cursor<'_>, ranges: bool) -> Option<Vec<Assignment>> {
    let mut out = Vec::new();
    while cursor.eat("(") {
        if out.len() >= MAX_ASSIGNMENTS {
            return None;
        }
        cursor.spaces();
        let first = cursor.quoted()?;
        let matches = if ranges {
            if !cursor.comma() {
                return None;
            }
            let second = cursor.quoted()?;
            if !number(first) || !number(second) || first.chars().count() > MAX_VALUE_CHARS || second.chars().count() > MAX_VALUE_CHARS {
                return None;
            }
            Matches::Range { from: first.to_owned(), to: second.to_owned() }
        } else {
            if first.chars().count() > MAX_VALUE_CHARS {
                return None;
            }
            Matches::Value(first.to_owned())
        };
        if !cursor.comma() {
            return None;
        }
        let fill = colour(cursor)?;
        if !cursor.comma() {
            return None;
        }
        let text = colour(cursor)?;
        cursor.spaces();
        if !cursor.eat(")") {
            return None;
        }
        out.push(Assignment { matches, fill, text_color: (!text.is_empty()).then_some(text) });
    }
    Some(out)
}

/// The text of a `visDGColorItem` row, read whole; `None` where it is not in the form.
pub(super) fn parse(text: &str) -> Option<Read> {
    let digits = text.find(|c: char| !c.is_ascii_digit()).filter(|n| (1..=10).contains(n))?;
    let number = super::saved::item_number(text.get(..digits)?)?;
    let mut cursor = Cursor(text.get(digits..)?);
    let field = cursor.quoted()?;
    if !super::saved::is_braced(field) || field.chars().count() > MAX_FIELD_CHARS {
        return None;
    }
    let character = if cursor.eat("A") {
        TEXT_FIELD
    } else if cursor.eat("0") {
        NUMBER_FIELD
    } else {
        return None;
    };
    let mut tables: Vec<(ColoringMethod, Vec<Assignment>)> = Vec::new();
    while !cursor.0.is_empty() {
        let method = if cursor.eat("D0") {
            ColoringMethod::Unique
        } else if cursor.eat("R0") {
            ColoringMethod::Range
        } else {
            return None;
        };
        if tables.iter().any(|(m, _)| *m == method) || tables.len() == 2 {
            return None;
        }
        let found = table_rows(&mut cursor, method == ColoringMethod::Range)?;
        tables.push((method, found));
    }
    let mut tables = tables.into_iter();
    let (method, rows) = tables.next()?;
    let (_, other) = tables.next()?;
    Some(Read { number, field: field.to_owned(), character, method, rows, other })
}

// ---- writing -------------------------------------------------------------------------------------------------------------------

/// The text of a colour: `u` for none, the THEME of an RGB colour as it is held, else the RGB colour of a `#rrggbb`; `None` for any other word.
fn colour_text(word: &str) -> Option<String> {
    let word = word.trim();
    if word.is_empty() {
        return Some("u".to_owned());
    }
    if let Some((r, g, b)) = theme_of_rgb(word) {
        return Some(format!("'Theme(RGB({r}, {g}, {b}))'"));
    }
    let Rgb(r, g, b) = Rgb::parse(word)?;
    Some(format!("'RGB({r},{g},{b})'"))
}

/// A table: its tag and its rows. `None` where a row has no such text.
fn table(rows: &[Assignment], ranges: bool) -> Option<String> {
    let mut out = String::from(if ranges { "R0" } else { "D0" });
    for row in rows.iter().take(MAX_ASSIGNMENTS) {
        let fill = colour_text(&row.fill)?;
        let text = colour_text(row.text_color.as_deref().filter(|c| !c.eq_ignore_ascii_case("default")).unwrap_or_default())?;
        match (&row.matches, ranges) {
            (Matches::Value(v), false) if !v.contains('\'') => out.push_str(&format!("('{v}',{fill},{text})")),
            (Matches::Range { from, to }, true) if !from.contains('\'') && !to.contains('\'') && number(from) && number(to) => {
                out.push_str(&format!("('{from}','{to}',{fill},{text})"));
            }
            _ => return None,
        }
    }
    Some(out)
}

/// The text of the `visDGColorItem` row of a Color by Value item, with `character` after its field: its table first by the method it uses and the other table after it.
/// `None` for an item the text cannot hold, which DiaCraft's own rows hold.
pub(super) fn write(item: &Item, character: char) -> Option<String> {
    let simple = item.tag.is_empty()
        && super::saved::is_braced(&item.field)
        && !item.field.contains('\'')
        && !item.assignments.is_empty()
        && item.assignments.len() <= MAX_ASSIGNMENTS
        && item.other_assignments.len() <= MAX_ASSIGNMENTS
        && (1..=super::saved::MAX_NUMBER).contains(&item.number);
    if !simple {
        return None;
    }
    let ranges = item.coloring == ColoringMethod::Range;
    let (first, second) = (table(&item.assignments, ranges)?, table(&item.other_assignments, !ranges)?);
    Some(format!("{}'{}'{character}{first}{second}", item.number, item.field))
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/draw/data_graphic/colour_text/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../kani-tests/crates/engine/src/draw/data_graphic/colour_text/kani_proofs.rs"]
mod kani_proofs;
