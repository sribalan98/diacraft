//! A shape's accessible title and description (`docs/commands/review.md`): `svg:title` is the
//! row `visAltText` of the shape's `User` section and `svg:desc` the row `visAltDescription`.
//!
//! **What is read.** The first plain element of each kind among the shape's own children: character data and nothing else (no attribute, element,
//! comment or processing instruction), and at least one character. Its text is the row's `Value` as it is, with every space, line break and tab (
//! a title of spaces is a row of spaces, which R13 counts as no alt text), in the form the files hold (`diacraft_doc::alt_text::standard_row`).
//! **An element that is anything else stays kept markup**: an empty one, one with an attribute or a child, and the second of its kind. **An element
//! that became a row is not kept**: the writer makes it again from the row, so a row and its element cannot disagree. A shape whose style carries a
//! `User` section (DiaCraft's data) is read with that section over the rows the markup gave, and then [`Alt::reconcile`] lets the element's text
//! stand.

use std::sync::Arc;

use diacraft_container::xml::{El, Node};
use diacraft_doc::alt_text::{DESCRIPTION_ROW, SECTION, TITLE_ROW, standard_row};
use diacraft_doc::{Section, SectionKey, Sheet};

use crate::error::OdgError;
use crate::read::values::names::{Names, Ns};
use crate::read::{Reader, cost};

/// What the first plain `svg:title` and `svg:desc` among an element's children say.
#[derive(Default)]
pub(crate) struct Alt<'t> {
    pub title: Option<(&'t El, String)>,
    pub description: Option<(&'t El, String)>,
}

impl Alt<'_> {
    /// Whether `child` is one of the elements that became a row.
    pub(crate) fn took(&self, child: &El) -> bool {
        [&self.title, &self.description].into_iter().flatten().any(|(el, _)| std::ptr::eq(*el, child))
    }

    /// Whether there is nothing to give.
    pub(crate) fn is_empty(&self) -> bool {
        self.title.is_none() && self.description.is_none()
    }

    /// Adds the rows to the sheet's `User` section (made if the sheet has none), after the rows it has. Charged to the read.
    pub(crate) fn put(&self, r: &mut Reader, sheet: &mut Sheet) -> Result<(), OdgError> {
        if self.is_empty() {
            return Ok(());
        }
        let key = SectionKey::new(SECTION, None);
        if sheet.section(&key).is_none() {
            r.take_items(cost::ALT_SECTION)?;
            sheet.sections.push(Arc::new(Section::new(SECTION, None)));
        }
        for (name, text) in rows(self) {
            let Some(text) = text else { continue };
            r.take_items(cost::ALT_ROW)?;
            r.take_cells(2)?;
            r.take_bytes(text.len())?;
            let section = sheet.section_mut(&key).map_err(OdgError::Model)?;
            section.rows.push(Arc::new(standard_row(name, text)));
        }
        Ok(())
    }

    /// After DiaCraft's data was put over the rows: the element's text stands where the carried row holds another, since the element is what another
    /// program edits (LibreOffice keeps DiaCraft's attributes through an edit of a title), and an element another program took out empties the row. A
    /// carried section that has no row for a text the element holds is given it (a title added to a shape in another program, or by a save into the
    /// file, after the section was carried); a carried row whose element is gone is emptied; a row that says the element's text keeps the form it was
    /// carried in (a formula in a title). **No `User` section after DiaCraft's data is none to reconcile**: that is how a shape that takes its texts
    /// from its master is carried (`Gone`), and the elements it was written with are its master's.
    ///
    /// Returns the names of the rows a carried section lacked and was given: the text of one may be the one the shape's master gives it (`kept::master_alt`).
    pub(crate) fn reconcile(&self, r: &mut Reader, sheet: &mut Sheet) -> Result<Vec<&'static str>, OdgError> {
        let key = SectionKey::new(SECTION, None);
        let mut given = Vec::new();
        for (name, native) in rows(self) {
            let Some(section) = sheet.section(&key) else { return Ok(given) };
            let held = section.rows.iter().position(|row| row.name.as_deref() == Some(name));
            let have =
                held.and_then(|at| section.rows.get(at)).and_then(|row| row.cells.get("Value")).and_then(|c| c.value.as_ref()).map(|v| v.text());
            let want = native.unwrap_or("");
            if (held.is_none() && native.is_none()) || (held.is_some() && have.unwrap_or("") == want) {
                continue;
            }
            r.take_items(cost::ALT_ROW)?;
            r.take_cells(2)?;
            r.take_bytes(want.len())?;
            let section = sheet.section_mut(&key).map_err(OdgError::Model)?;
            let row = Arc::new(standard_row(name, want));
            match held.and_then(|at| section.rows.get_mut(at)) {
                Some(slot) => *slot = row,
                None => {
                    section.rows.push(row);
                    given.push(name);
                }
            }
        }
        Ok(given)
    }
}

/// A title's or description's text: character data and nothing else, non-empty, with only namespace declarations for attributes. The writer asks the same of a kept
/// element (`write/elements/shapes/left_out.rs`, `AltRows`): change both together.
fn title_text(el: &El) -> Option<String> {
    if el.attrs.iter().any(|(k, _)| k != "xmlns" && !k.starts_with("xmlns:")) {
        return None;
    }
    if !el.children.iter().all(|n| matches!(n, Node::Text(_) | Node::CData(_))) {
        return None;
    }
    let text = el.text();
    (!text.is_empty()).then_some(text)
}

/// The elements of `el`'s own children that are its title and its description.
pub(crate) fn find<'t>(names: &mut Names<'t>, el: &'t El) -> Alt<'t> {
    let mut alt = Alt::default();
    for child in el.elements() {
        let mark = names.enter(child);
        let which = match names.element(child) {
            (Ns::Svg, "title") => Some(true),
            (Ns::Svg, "desc") => Some(false),
            _ => None,
        };
        names.leave(mark);
        let Some(is_title) = which else { continue };
        let slot = if is_title { &mut alt.title } else { &mut alt.description };
        // The second of a kind (the schema allows one) and one that is not plain are kept as they were.
        if slot.is_some() {
            continue;
        }
        if let Some(text) = title_text(child) {
            *slot = Some((child, text));
        }
    }
    alt
}

/// The rows' texts, by row name.
fn rows<'a>(alt: &'a Alt<'_>) -> [(&'static str, Option<&'a str>); 2] {
    [(TITLE_ROW, alt.title.as_ref().map(|(_, t)| t.as_str())), (DESCRIPTION_ROW, alt.description.as_ref().map(|(_, t)| t.as_str()))]
}
