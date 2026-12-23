//! The phases of making the automatic list style a bullet row asks for.

use crate::write::elements::frame::Editor;
use crate::write::markup::emit::Pfx;
use crate::write::markup::scan::Fam;
use crate::write::paragraphs::runs::ListSpec;
use crate::write::{WriteError, markup};

impl Editor<'_, '_> {
    /// The face of a bullet row's list style, and the prefixes of the part it is written in.
    pub(super) fn list_font(&mut self, spec: &ListSpec) -> Result<(Option<String>, Pfx), WriteError> {
        let font = match &spec.font {
            Some(family) => Some(self.face_name(family.trim().trim_matches(|c| c == '\'' || c == '"').trim())?),
            None => None,
        };
        let scope = self
            .book
            .as_ref()
            .and_then(|b| b.auto.as_ref())
            .map(|a| a.scope)
            .ok_or(WriteError::Unsupported("a part with no office:automatic-styles to put a new style in"))?;
        let pfx = Pfx::of(&mut self.scopes, scope, self.work);
        Ok((font, pfx))
    }

    /// The label's margin and indent of a bullet row's list style, and the level properties element that states them.
    pub(super) fn list_indents(&self, spec: &ListSpec, pfx: &Pfx, attributes: &mut u64) -> Result<String, WriteError> {
        let (t, st, fo) = (&pfx.text, &pfx.style, &pfx.fo);
        let unit = self.unit;
        let length = |inches: f64| markup::lengths::length_text(inches, unit).ok_or(WriteError::Unsupported("a length too large to write"));
        let mut align = String::new();
        if let Some(x) = spec.ind_first {
            align.push_str(&format!(" {fo}:text-indent=\"{}\"", length(x)?));
            *attributes += 1;
        }
        if let Some(x) = spec.ind_left {
            align.push_str(&format!(" {fo}:margin-left=\"{}\"", length(x)?));
            *attributes += 1;
        }
        let level = if align.is_empty() {
            String::new()
        } else {
            *attributes += 3;
            format!(
                "<{st}:list-level-properties {t}:list-level-position-and-space-mode=\"label-alignment\"><{st}:list-level-label-alignment {t}:label-followed-by=\"listtab\"{align}/></{st}:list-level-properties>"
            )
        };
        Ok(level)
    }

    /// The face and size attributes of a bullet row's list style, as its text properties element.
    pub(super) fn list_props(&self, spec: &ListSpec, font: Option<&str>, pfx: &Pfx, attributes: &mut u64) -> Result<String, WriteError> {
        let (st, fo) = (&pfx.style, &pfx.fo);
        let unit = self.unit;
        let length = |inches: f64| markup::lengths::length_text(inches, unit).ok_or(WriteError::Unsupported("a length too large to write"));
        let mut face = String::new();
        if let Some(f) = font {
            face.push_str(&format!(" {st}:font-name=\"{}\"", crate::write::splice::escape_value(f, b'"')));
            *attributes += 1;
        }
        if let Some(x) = spec.size {
            face.push_str(&format!(" {fo}:font-size=\"{}\"", length(x)?));
            *attributes += 1;
        }
        let text_props = if face.is_empty() { String::new() } else { format!("<{st}:text-properties{face}/>") };
        Ok(text_props)
    }

    /// The signature of a list style's content and its place in the part's index of list styles.
    pub(super) fn list_signature(&mut self, element_x: &str, key: &str) -> Result<(Option<String>, Option<String>), WriteError> {
        let signature = super::list_signature(element_x);
        let mut found_here = None;
        if let Some(signature) = &signature {
            self.index_list_styles()?;
            if let Some(found) = self.texts.list_index.as_ref().and_then(|m| m.get(signature)).cloned() {
                if let Some(book) = self.book.as_mut()
                    && let Some(i) = book.find_def(&found, Fam::List)
                {
                    book.add_reference(i);
                }
                self.texts.lists.try_reserve(1).map_err(|_| WriteError::Limit { what: "memory for the styles of a part", max: 0 })?;
                self.texts.lists.insert(key.to_owned(), found.clone());
                found_here = Some(found);
            }
        }
        Ok((signature, found_here))
    }
}
