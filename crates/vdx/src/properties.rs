//! The document's properties: the children of `DocumentProperties`.

use std::sync::Arc;

use diacraft_container::xml::El;
use diacraft_doc::{CustomProp, DocProps, Format, PROGRAM_PROPERTIES, RawAttrs};
use diacraft_sheetxml::price::{arc_str, block};

use crate::error::Error;
use crate::ns::Scope;
use crate::reader::Reader;
use crate::report::ELEMENT_UNKNOWN;
use crate::values::text_of;

/// The most custom properties that are read, a labelled choice: files hold a few.
const MAX_CUSTOM: usize = 4_096;

/// The children that tell of the writer's machine, or hold a picture of the drawing: ignored, as are the writer's own properties ([`PROGRAM_PROPERTIES`]).
const IGNORED: [&str; 3] = ["Template", "AlternateNames", "PreviewPicture"];

impl Reader<'_> {
    /// Reads `DocumentProperties` into the drawing's title and properties.
    pub(crate) fn properties(&mut self, el: &El, sc: &Scope) -> Result<(Option<Arc<str>>, DocProps), Error> {
        let mut title = None;
        let mut props = DocProps::default();
        let mut printed = None;
        for child in el.elements() {
            let Some((inside, _)) = self.known(sc, child)? else { continue };
            let local = child.local();
            let field = match local {
                "Title" => &mut title,
                "Subject" => &mut props.subject,
                "Creator" => &mut props.creator,
                "Manager" => &mut props.manager,
                "Company" => &mut props.company,
                "Category" => &mut props.category,
                "Keywords" => &mut props.keywords,
                "Desc" => &mut props.description,
                "HyperlinkBase" => &mut props.hyperlink_base,
                "TimeCreated" => &mut props.created,
                "TimeSaved" => &mut props.modified,
                "TimePrinted" => &mut printed,
                "CustomProps" => {
                    self.custom_properties(child, &inside, &mut props.custom)?;
                    continue;
                }
                ignored if IGNORED.contains(&ignored) || PROGRAM_PROPERTIES.contains(&ignored) => continue,
                _ => {
                    self.notes.note(ELEMENT_UNKNOWN, local);
                    continue;
                }
            };
            // The base of relative links is an address in an attribute: kept as text and never followed.
            let text = if local == "HyperlinkBase" { child.attr("href").unwrap_or_default().into() } else { text_of(child) };
            if text.is_empty() || field.is_some() {
                continue;
            }
            *field = Some(self.property_text(text, local)?);
        }
        // A drawing that was never printed says the time it was made.
        props.last_printed = printed.filter(|printed| props.created.as_ref() != Some(printed));
        Ok((title, props))
    }

    fn custom_properties(&mut self, el: &El, sc: &Scope, into: &mut Vec<CustomProp>) -> Result<(), Error> {
        for child in el.elements() {
            let Some(_) = self.ours(sc, child, "CustomProp")? else { continue };
            let Some(name) = child.attr("Name").filter(|name| !name.is_empty()) else { continue };
            if into.len() >= MAX_CUSTOM {
                return Err(Error::TooMuch { what: "custom properties", most: MAX_CUSTOM as u64 });
            }
            let written = child.attr("PropType").unwrap_or("string");
            let value_type = value_type(written).unwrap_or_else(|| {
                self.notes.bad_value("PropType", written);
                "vt:lpwstr"
            });
            let value = text_of(child);
            let value = match (value_type, value.trim()) {
                // The model writes a truth value as a word.
                ("vt:bool", "1") => "true".into(),
                ("vt:bool", "0") => "false".into(),
                _ => value,
            };
            self.sheets
                .take_bytes(block(std::mem::size_of::<CustomProp>()).saturating_add(arc_str(name.len())).saturating_add(arc_str(value_type.len())))?;
            let value = self.property_text(value, name)?;
            into.push(CustomProp { format: Format::Vsdx, name: Arc::from(name), value_type: Arc::from(value_type), value, raw: RawAttrs::new() });
        }
        Ok(())
    }

    fn property_text(&mut self, text: std::borrow::Cow<'_, str>, owner: &str) -> Result<Arc<str>, Error> {
        let text = self.cut_value(text, owner);
        self.sheets.take_bytes(arc_str(text.len()))?;
        Ok(Arc::from(text.as_ref()))
    }
}

/// The type of the model's value for a `PropType` word, in any letter case.
fn value_type(word: &str) -> Option<&'static str> {
    const TYPES: [(&str, &str); 4] = [("string", "vt:lpwstr"), ("boolean", "vt:bool"), ("date", "vt:filetime"), ("number", "vt:r8")];
    TYPES.iter().find(|(known, _)| word.eq_ignore_ascii_case(known)).map(|(_, kind)| *kind)
}
