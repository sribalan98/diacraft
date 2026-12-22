//! A shape's accessible title and description in the writer: `svg:title` and `svg:desc`,
//! made from the rows `visAltText` and `visAltDescription` of the shape's `User` section, in the place R48 gives them.
//!
//! A new shape is written with the elements of its effective texts ([`element`]; `.odg` has no masters). A shape of the file keeps an element while
//! its row is unchanged, and has it replaced, put in or taken out as the row changes (`Editor::alt_text`). On a shape the elements are its first
//! children, title first; on a frame they end the element; one already in the file takes the other beside it in the schema's order. The text is
//! escaped (`&`, `<`, `>`, a carriage return as its reference), every space and line break kept, and a character XML 1.0 cannot hold is refused in
//! words.
mod found;

use diacraft_doc::alt_text::{DESCRIPTION_ROW, TITLE_ROW};

use super::super::super::{WriteError, WriteWork};
use super::super::{WORDS_XML_CHAR, has_bad_char};
use crate::write::markup;
use found::Found;

/// What a save does to the title and the description of a shape of the file: for each, `None` leaves its element as it is, `Some(text)` writes it (an element is replaced or
/// made) and `Some("")` takes the element out.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct AltEdit {
    pub title: Option<String>,
    pub description: Option<String>,
}

impl AltEdit {
    /// Whether the edit changes nothing.
    pub(crate) fn is_empty(&self) -> bool {
        self.title.is_none() && self.description.is_none()
    }

    /// The most bytes of text the edit writes, for the charge made before it is.
    pub(crate) fn bytes(&self) -> usize {
        self.title.as_deref().map_or(0, str::len).saturating_add(self.description.as_deref().map_or(0, str::len))
    }

    /// Charges the work of writing the edit: a step, and the bytes by the writer's own charge for copied text.
    pub(crate) fn charge(&self, work: &mut WriteWork, limits: &crate::limits::Limits) -> Result<(), WriteError> {
        work.charge_steps(1)?;
        work.charge_copy(self.bytes(), limits)
    }
}

impl super::super::super::elements::frame::Editor<'_, '_> {
    /// Writes the title and the description of a shape of the file (see the module documentation): an element of a text that changed has its content replaced, a text that is now empty
    /// has its element taken out, and a text with no element has one put where the schema puts it. A shape written empty is opened for them.
    pub(crate) fn alt_text(&mut self, shape: &super::super::super::markup::scan::ScanShape, edit: &AltEdit) -> Result<(), WriteError> {
        let kids: Vec<super::super::super::markup::scan::Kid> =
            (shape.kids.0..shape.kids.1).filter_map(|i| self.kids.get(usize::try_from(i).ok()?).cloned()).collect();
        let found = Found::of(&kids);
        let made = self.made_alt(shape, edit, &found)?;
        // A shape written empty has no place to put an element in: its tag is opened, with the elements it needs and its end tag.
        if shape.end == shape.open.1 && shape.close_start == shape.open.1 {
            self.open_with(shape, &made);
            return Ok(());
        }
        for (desc, text) in [(false, &edit.title), (true, &edit.description)] {
            let Some(text) = text else { continue };
            match (found.of_kind(desc), text.is_empty()) {
                (Some((lead, end, _)), true) => self.splicer.remove(lead, end),
                (Some((_, _, between)), false) => self.splicer.replace(between.0, between.1, content(text)),
                (None, true) => {}
                (None, false) => {
                    if let Some((_, new)) = made.iter().find(|(d, _)| *d == desc) {
                        self.put_element(shape, &found, desc, new.clone());
                    }
                }
            }
        }
        Ok(())
    }

    /// The `svg:title` and `svg:desc` the edit makes for `shape`, each with whether it is the description: a text that is not empty and has no element (`found`). The edit is checked and
    /// charged.
    fn made_alt(&mut self, shape: &markup::scan::ScanShape, edit: &AltEdit, found: &Found) -> Result<Vec<(bool, String)>, WriteError> {
        edit.charge(self.work, self.limits)?;
        if [&edit.title, &edit.description].into_iter().flatten().any(|text| has_bad_char(text)) {
            return Err(WriteError::Unsupported(WORDS_XML_CHAR));
        }
        let pfx = super::super::super::markup::emit::Pfx::of(&mut self.scopes, shape.scope, self.work);
        let declare = svg_declaration(&pfx);
        Ok([(false, &edit.title), (true, &edit.description)]
            .into_iter()
            .filter_map(|(desc, text)| {
                let text = text.as_deref().filter(|t| !t.is_empty())?;
                found.of_kind(desc).is_none().then(|| {
                    let local = if desc { "desc" } else { "title" };
                    (desc, format!("<{p}:{local}{declare}>{}</{p}:{local}>", content(text), p = pfx.svg))
                })
            })
            .collect())
    }

    /// [`alt_text`](Self::alt_text) for a shape written empty whose tag is opened by another edit: the elements, which that edit puts first.
    pub(crate) fn first_alt(&mut self, shape: &super::super::super::markup::scan::ScanShape, edit: &AltEdit) -> Result<String, WriteError> {
        Ok(self.made_alt(shape, edit, &Found::of(&[]))?.into_iter().map(|(_, text)| text).collect())
    }

    /// Opens the tag of a shape written empty (`<draw:rect .../>`) round the elements `made`: the end of the tag is `>` and the end tag follows them. Nothing is done for none.
    pub(super) fn open_with(&mut self, shape: &super::super::super::markup::scan::ScanShape, made: &[(bool, String)]) {
        if made.is_empty() {
            return;
        }
        let head = self.bytes.get(shape.open.0 + 1..shape.open.1).unwrap_or_default();
        let name_len = head.iter().position(|b| b.is_ascii_whitespace() || matches!(b, b'/' | b'>')).unwrap_or(head.len());
        let qname = String::from_utf8_lossy(head.get(..name_len).unwrap_or_default()).into_owned();
        let all: String = made.iter().map(|(_, text)| text.as_str()).collect();
        self.splicer.replace(shape.open.1.saturating_sub(2), shape.open.1, format!(">{all}</{qname}>"));
    }

    /// Puts the new element `new` of the title (`desc` false) or the description of a shape that has none of that kind: a description after the title that stands, a title before the
    /// description that stands; with neither, a frame's go after its content and a shape's before everything else it holds (title first: the edits at one place keep the order they were made in).
    fn put_element(&mut self, shape: &super::super::super::markup::scan::ScanShape, found: &Found, desc: bool, new: String) {
        match (desc, found.title, found.description) {
            (true, Some((_, end, _)), _) => self.splicer.insert(end, new),
            (false, _, Some((lead, _, _))) => self.splicer.insert(lead, new),
            _ if shape.kind == super::super::super::markup::scan::Kind::Frame => self.splicer.insert(shape.close_start, new),
            _ => self.splicer.insert_first(shape.open.1, new),
        }
    }
}

/// The text as element content: the characters XML reserves are escaped, and a carriage return is written as its reference (a literal one reads as a line feed).
pub(crate) fn content(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '\r' => out.push_str("&#13;"),
            c => out.push(c),
        }
    }
    out
}

/// `<prefix:local>text</prefix:local>`, the text as [`content`] writes it. Refused for a text with a character XML 1.0 cannot hold.
pub(crate) fn element(prefix: &str, local: &str, text: &str) -> Result<String, WriteError> {
    if has_bad_char(text) {
        return Err(WriteError::Unsupported(WORDS_XML_CHAR));
    }
    Ok(format!("<{prefix}:{local}>{}</{prefix}:{local}>", content(text)))
}

/// The name of the element a row is written as: `title` for `visAltText`, `desc` for `visAltDescription`.
pub(crate) fn local_of_row(row: &str) -> Option<&'static str> {
    match row {
        TITLE_ROW => Some("title"),
        DESCRIPTION_ROW => Some("desc"),
        _ => None,
    }
}

/// The text of the sheet's own row `name` in any form (the value of its `Value` cell; an error is no text): `None` for a sheet with no such row.
fn own<'a>(sheet: &'a diacraft_doc::Sheet, name: &str) -> Option<&'a str> {
    let section = sheet.section(&diacraft_doc::SectionKey::new(diacraft_doc::alt_text::SECTION, None))?;
    let row = section.row(&diacraft_doc::RowKey::name(name)).filter(|row| !row.del)?;
    let cell = row.cells.get(diacraft_doc::alt_text::VALUE_CELL)?;
    Some(if cell.error.is_some() { "" } else { cell.value.as_ref().map_or("", diacraft_doc::Value::text) })
}

/// What a save writes of the title and the description of a shape of the file whose sheet changed from `old` to `new`: the text of each own row that is another, `""` for a row that is
/// gone. A text that is the same writes nothing, and an instance's master text it has no row for is not its to write (the element it was written with stands).
pub(crate) fn edit_of(old: &diacraft_doc::Sheet, new: &diacraft_doc::Sheet) -> Option<AltEdit> {
    let change = |name: &str| {
        let (was, now) = (own(old, name), own(new, name));
        (was != now).then(|| now.unwrap_or("").to_owned())
    };
    let edit = AltEdit { title: change(TITLE_ROW), description: change(DESCRIPTION_ROW) };
    (!edit.is_empty()).then_some(edit)
}

/// The sections without their rows of alt text in the form the files hold: what is compared to tell whether DiaCraft's data has to carry the `User` section (the title and the
/// description are the file's own markup). A section that has nothing else is none: its attributes and the nodes it keeps are something else, and a change of them is a change.
pub(crate) fn without_standard_rows(sections: &[std::sync::Arc<diacraft_doc::Section>]) -> Vec<std::sync::Arc<diacraft_doc::Section>> {
    let alt_row = |r: &std::sync::Arc<diacraft_doc::Row>| {
        r.name.as_deref().is_some_and(|n| local_of_row(n).is_some()) && diacraft_doc::alt_text::standard_text(r).is_some()
    };
    sections
        .iter()
        .filter_map(|s| {
            if !s.rows.iter().any(alt_row) {
                return Some(std::sync::Arc::clone(s));
            }
            let mut kept = diacraft_doc::Section::clone(s);
            kept.rows = s.rows.iter().filter(|r| !alt_row(r)).cloned().collect();
            let nothing =
                kept.rows.is_empty() && kept.cells.is_empty() && !kept.del && kept.ix.is_none() && kept.raw.is_empty() && kept.passthrough.is_empty();
            (!nothing).then(|| std::sync::Arc::new(kept))
        })
        .collect()
}

/// ` xmlns:svg1="..."`, the declaration of the writer's `svg` prefix among those it makes for an element put where the shape's scope is in force: empty when the prefix is bound already.
fn svg_declaration(pfx: &super::super::super::markup::emit::Pfx) -> String {
    let start = format!(" xmlns:{}=\"", pfx.svg);
    let Some(at) = pfx.declare.find(&start) else { return String::new() };
    let rest = pfx.declare.get(at..).unwrap_or_default();
    let end = rest.get(start.len()..).and_then(|r| r.find('"')).map_or(rest.len(), |k| start.len() + k + 1);
    rest.get(..end).unwrap_or_default().to_owned()
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/odg/src/write/splice/shapes/alt/tests.rs"]
mod tests;
