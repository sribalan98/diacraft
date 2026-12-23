//! The colour table and the font tables, and what the numbers of cells mean by them.

mod fonts;
mod palette;

use std::sync::Arc;

use diacraft_color::{Rgba, fixed_color};
use diacraft_container::xml::El;
use diacraft_doc::{ColorEntry, FaceName, MAX_COLOR_ENTRIES, RawAttrs};
use diacraft_sheetxml::price::{arc_str, raw_attr_bytes};

use crate::error::Error;
use crate::ns::Scope;
use crate::reader::Reader;
use crate::report::FONT_UNKNOWN;
use crate::values::whole;

pub(crate) use fonts::Fonts;
pub(crate) use palette::Palette;

/// The first number of the colour table that the fixed palette does not name.
const FIRST_OWN_COLOUR: u32 = 24;

/// The most fonts the tables may hold, a labelled choice: files hold a few dozen.
const MAX_FONTS: usize = 65_536;

/// What an entry of either table costs beside its strings: its place in the model and in the lookup.
const ENTRY_BYTES: u64 = 192;

/// The attributes of a font the model's table has, beside its name.
const FACE_ATTRIBUTES: [&str; 4] = ["UnicodeRanges", "CharSets", "Panos", "Flags"];

/// What a number in a font cell names.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum FontOf {
    /// The font with this name.
    Named(Arc<str>),
    /// A 0 that names no font: the cell keeps the value 0, which is no font in the model either.
    Zero,
    /// A number other than 0 that neither table has.
    Unknown,
    /// Not a number: the value is a name already.
    Text,
}

impl Reader<'_> {
    /// Reads `Colors`: the entries from 24 on are the model's table, and those below it that differ from the fixed palette change the cells that name them.
    pub(crate) fn colours(&mut self, el: &El, sc: &Scope) -> Result<Vec<ColorEntry>, Error> {
        let mut table = Vec::new();
        for child in el.elements() {
            let Some(_) = self.ours(sc, child, "ColorEntry")? else { continue };
            let Some(ix) = child.attr("IX").and_then(whole) else {
                self.notes.bad_value("IX", child.attr("IX").unwrap_or_default());
                continue;
            };
            let written = child.attr("RGB").unwrap_or_default();
            let parsed = colour(written);
            if parsed.is_none() {
                self.notes.bad_value("RGB", written);
            }
            let rgb: Arc<str> = Arc::from(if parsed.is_some() { written } else { "#000000" });
            self.sheets.take_bytes(ENTRY_BYTES.saturating_add(arc_str(rgb.len())))?;
            if ix < FIRST_OWN_COLOUR {
                if fixed_color(i64::from(ix)) != Rgba::from_hex(&rgb) {
                    self.palette.changed.entry(ix).or_insert(rgb);
                }
                continue;
            }
            if table.len() >= MAX_COLOR_ENTRIES {
                return Err(Error::TooMuch { what: "colours", most: MAX_COLOR_ENTRIES as u64 });
            }
            table.push(ColorEntry { ix, rgb });
        }
        Ok(table)
    }

    /// Reads `FaceNames`: the model's font table, and the names of the numbers.
    pub(crate) fn faces(&mut self, el: &El, sc: &Scope) -> Result<Vec<FaceName>, Error> {
        self.fonts_in(el, sc, "FaceName", true)
    }

    /// Reads `Fonts`, the table of 2002. Its names stand for numbers the other table does not have, and it is the model's table in a file that has no other.
    pub(crate) fn old_fonts(&mut self, el: &El, sc: &Scope) -> Result<Vec<FaceName>, Error> {
        self.fonts_in(el, sc, "FontEntry", false)
    }

    fn fonts_in(&mut self, el: &El, sc: &Scope, local: &str, faces: bool) -> Result<Vec<FaceName>, Error> {
        let mut table = Vec::new();
        for child in el.elements() {
            let Some(_) = self.ours(sc, child, local)? else { continue };
            let Some(name) = child.attr("Name").filter(|name| !name.is_empty()) else { continue };
            if table.len() >= MAX_FONTS {
                return Err(Error::TooMuch { what: "fonts", most: MAX_FONTS as u64 });
            }
            let mut raw = RawAttrs::new();
            let mut bytes = ENTRY_BYTES.saturating_add(arc_str(name.len()));
            for attribute in FACE_ATTRIBUTES {
                if let Some(value) = child.attr(attribute) {
                    bytes = bytes.saturating_add(raw_attr_bytes(0, attribute.len(), value.len()));
                    raw.push(attribute, value);
                }
            }
            self.sheets.take_bytes(bytes)?;
            let name_u: Arc<str> = Arc::from(name);
            if let Some(id) = child.attr("ID").and_then(whole) {
                let names = if faces { &mut self.fonts.faces } else { &mut self.fonts.entries };
                names.entry(id).or_insert_with(|| Arc::clone(&name_u));
            }
            table.push(FaceName { name_u, raw, ext: Default::default() });
        }
        Ok(table)
    }

    /// The value the font cell `cell` holds in the model, for the value the file gives it: a number is looked up, and one that names nothing is the value
    /// 0 (never an empty value), counted unless it is 0.
    pub(crate) fn font_name(&mut self, cell: &str, value: &str) -> Arc<str> {
        match self.fonts.of(cell, value) {
            FontOf::Named(name) => name,
            FontOf::Zero => Arc::from("0"),
            FontOf::Unknown => {
                self.notes.note(FONT_UNKNOWN, value.trim());
                Arc::from("0")
            }
            FontOf::Text => Arc::from(value),
        }
    }
}

/// A colour as the table writes it: `#` and six hexadecimal digits.
fn colour(text: &str) -> Option<Rgba> {
    let digits = text.strip_prefix('#')?;
    (digits.len() == 6 && digits.bytes().all(|b| b.is_ascii_hexdigit())).then(|| Rgba::from_hex(text)).flatten()
}

#[cfg(test)]
#[path = "../../../unit-tests/crates/vdx/src/tables/tests.rs"]
mod tests;
