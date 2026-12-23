//! A cell of the format: an element whose text is the value, with the formula, unit and error beside it.

use std::borrow::Cow;

use diacraft_container::xml::{El, Node};
use diacraft_doc::{INHERIT_MARKER, ValueKind, cell_info};

use crate::error::Error;
use crate::ns::{Scope, Space, enter};
use crate::reader::Reader;
use crate::report::{ELEMENT_UNKNOWN, TEXT_CUT};

/// The cells whose default unit is a string: with no `Unit` written, their text is kept as it is, and an empty one is the empty string.
const STRING_CELLS: [&str; 20] = [
    "Address",
    "BulletStr",
    "ButtonFace",
    "Comment",
    "Copyright",
    "Description",
    "ExtraInfo",
    "Frame",
    "HelpTopic",
    "Initials",
    "Label",
    "LayerMember",
    "Menu",
    "Name",
    "NameUniv",
    "Prompt",
    "ShapeKeywords",
    "SortKey",
    "SubAddress",
    "TagName",
];

/// The cells that hold a font's number here and its name in the model.
const FONT_CELLS: [&str; 4] = ["Font", "AsianFont", "ComplexScriptFont", "BulletFont"];

/// The one colour cell that counts the colours from 1, with 0 for no colour.
const COUNTS_FROM_ONE: &str = "TextBkgnd";

/// The element that may hold an add-on's XML in a cell.
const SOLUTION_XML: &str = "SolutionXML";

impl Reader<'_> {
    /// The scope of `child` when it is the element `local` of the vocabulary, or `None` once any other is counted as unknown.
    pub(crate) fn ours(&mut self, sc: &Scope, child: &El, local: &str) -> Result<Option<Scope>, Error> {
        let (inside, space) = enter(sc, child)?;
        if space.is_ours() && child.is(local) {
            return Ok(Some(inside));
        }
        self.notes.note(ELEMENT_UNKNOWN, child.local());
        Ok(None)
    }

    /// Whether `el` is a cell: it holds text. An element inside it makes it none, but for an add-on's XML and another program's, which are counted and
    /// the cell read without them.
    pub(crate) fn is_cell(&mut self, el: &El, sc: &Scope) -> Result<bool, Error> {
        let mut left_out: Vec<&str> = Vec::new();
        for child in el.elements() {
            let (_, space) = enter(sc, child)?;
            if space.is_ours() && !child.is(SOLUTION_XML) {
                self.notes.note(ELEMENT_UNKNOWN, el.local());
                return Ok(false);
            }
            left_out.push(child.local());
        }
        for local in left_out {
            self.notes.note(ELEMENT_UNKNOWN, local);
        }
        Ok(true)
    }

    /// The value and the formula the cell `name` of `section` (`None` directly under a sheet) has in the model. A formula that is only a
    /// whole number is the number looked up: where that gives a font's name or a colour of the file's table, the cell has it as its value and no formula,
    /// since a recalculation would give the number back. Any other cell is as written.
    pub(crate) fn model_cell<'t>(&mut self, el: &'t El, section: Option<&str>, name: &str) -> (Option<Cow<'t, str>>, Option<&'t str>) {
        let formula = el.attr("F");
        if let Some(found) = formula.and_then(whole).and_then(|number| self.looked_up(section, name, number)) {
            return (Some(Cow::Owned(found)), None);
        }
        (self.model_value(el, section, name), formula)
    }

    /// What the number of a formula that is only a number becomes in the cell `name`, when the look-up changes it: the font's name, or the colour of an
    /// entry the file changed.
    fn looked_up(&self, section: Option<&str>, name: &str, number: u32) -> Option<String> {
        if FONT_CELLS.contains(&name) {
            return self.fonts.named(name, number).map(|font| font.as_ref().to_owned());
        }
        if cell_info(section, name).kind != ValueKind::Color {
            return None;
        }
        let index = if name == COUNTS_FROM_ONE { number.checked_sub(1)? } else { number };
        self.palette.changed(index).map(|colour| colour.as_ref().to_owned())
    }

    /// The value of the cell `name` of `section` as the model holds it: a font's name for its number, and the colour an entry the file changed gives.
    fn model_value<'t>(&mut self, el: &'t El, section: Option<&str>, name: &str) -> Option<Cow<'t, str>> {
        let value = value(el, name)?;
        if FONT_CELLS.contains(&name) {
            return Some(Cow::Owned(self.font_name(name, &value).as_ref().to_owned()));
        }
        if cell_info(section, name).kind == ValueKind::Color
            && let Some(changed) = colour_index(name, &value).and_then(|index| self.palette.changed(index))
        {
            return Some(Cow::Owned(changed.as_ref().to_owned()));
        }
        Some(self.cut_value(value, name))
    }

    /// `value` cut at the limit of one string, and counted.
    pub(crate) fn cut_value<'t>(&mut self, value: Cow<'t, str>, owner: &str) -> Cow<'t, str> {
        if value.len() <= self.limits.text {
            return value;
        }
        self.notes.note(TEXT_CUT, owner);
        let mut end = self.limits.text;
        while !value.is_char_boundary(end) {
            end = end.saturating_sub(1);
        }
        Cow::Owned(value.get(..end).unwrap_or_default().to_owned())
    }

    /// The vocabulary `child` is in, and its scope: another program's element is counted.
    pub(crate) fn known(&mut self, sc: &Scope, child: &El) -> Result<Option<(Scope, Space)>, Error> {
        let (inside, space) = enter(sc, child)?;
        if space == Space::Foreign {
            self.notes.note(ELEMENT_UNKNOWN, child.local());
            return Ok(None);
        }
        Ok(Some((inside, space)))
    }
}

/// A whole number from 0 to 4294967295, with the blanks XML allows round it.
pub(crate) fn whole(text: &str) -> Option<u32> {
    let text = trim(text);
    // `parse` takes a sign too, and no index or ID has one.
    if text.starts_with('+') { None } else { text.parse().ok() }
}

/// `text` without the white space of XML at its ends.
fn trim(text: &str) -> &str {
    text.trim_matches([' ', '\t', '\r', '\n'])
}

/// The flag `name` of an element.
pub(crate) fn flag(el: &El, name: &str) -> bool {
    matches!(el.attr(name).map(trim), Some("1" | "true"))
}

/// The text of an element, with the parts of it joined only where there are several.
pub(crate) fn text_of(el: &El) -> Cow<'_, str> {
    match el.children.as_slice() {
        [] => Cow::Borrowed(""),
        [Node::Text(text) | Node::CData(text)] => Cow::Borrowed(text),
        _ => Cow::Owned(el.text()),
    }
}

/// The value a cell called `name` holds, by its text and its attributes: `None` for no value.
pub(crate) fn value<'t>(el: &'t El, name: &str) -> Option<Cow<'t, str>> {
    if el.attr("V") == Some("null") {
        return None;
    }
    let text = text_of(el);
    let string = match el.attr("Unit") {
        Some(unit) => unit == "STR",
        None => STRING_CELLS.contains(&name),
    };
    if string {
        // An element with no text is the empty string, unless it says that it has none or that it is inherited: an inherited cell with no text stands
        // for what its master holds.
        let none = el.attr("V").is_some() || el.attr("F") == Some(INHERIT_MARKER);
        return (!text.is_empty() || !none).then_some(text);
    }
    let inner = trim(&text);
    if inner.is_empty() {
        return None;
    }
    if inner.len() == text.len() || !is_number(inner) {
        return Some(text);
    }
    Some(Cow::Owned(inner.to_owned()))
}

/// Whether `text` is written as a number: digits, a sign, a point, an exponent.
fn is_number(text: &str) -> bool {
    text.bytes().all(|b| b.is_ascii_digit() || matches!(b, b'+' | b'-' | b'.' | b'e' | b'E')) && text.parse::<f64>().is_ok()
}

/// Whether the cell `name` holds no value or the number 0.
pub(crate) fn says_nothing(el: &El, name: &str) -> bool {
    value(el, name).is_none_or(|text| {
        let text = trim(&text);
        text.is_empty() || (is_number(text) && text.parse::<f64>().is_ok_and(|number| number == 0.0))
    })
}

/// Whether two elements hold one value for the cell `name`: as numbers where both are, else as text.
pub(crate) fn same_value(a: &El, b: &El, name: &str) -> bool {
    let (a, b) = (value(a, name), value(b, name));
    let number = |text: &Option<Cow<'_, str>>| text.as_deref().filter(|text| is_number(text)).and_then(|text| text.parse::<f64>().ok());
    match (number(&a), number(&b)) {
        (Some(a), Some(b)) => a == b,
        _ => a == b,
    }
}

/// The index of the colour table a cell's value names: the number itself, or one less in the cell that counts from 1.
fn colour_index(name: &str, value: &str) -> Option<u32> {
    let number = whole(value)?;
    if name == COUNTS_FROM_ONE { number.checked_sub(1) } else { Some(number) }
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/vdx/src/values/tests.rs"]
mod tests;
