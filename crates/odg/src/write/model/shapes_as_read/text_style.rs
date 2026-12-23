//! The paragraph style a shape of a file names for its text by `draw:text-style-name`: written under that name, or one of its own, with what the shape's paragraph row says.

use std::sync::Arc;

use diacraft_doc::Sheet;

use crate::write::WriteError;
use crate::write::elements::shapes::{Editor, Parents};
use crate::write::markup::emit::Pfx;
use crate::write::markup::scan::Fam;
use crate::write::paragraphs::runs::Props;
use crate::write::styling::styles::{InPart, Written};

/// The attribute of a shape that names the paragraph style of its text.
const NAMED_BY: &str = "draw:text-style-name";

impl Editor<'_, '_> {
    /// The automatic paragraph style a shape of a file names for its text by `draw:text-style-name`, which is written among the attributes it kept, is **noted** here and written once at the
    /// end of the part by [`Editor::put_held_paragraphs`], with what the paragraph row of `sheet` says (a paragraph of the file that names the style has it written by the text writer by
    /// then). The shapes that name one style, say the same and have the same parents share it; a shape that differs takes a name of its own. A common style of the name is the one named: no
    /// automatic style is written in front of it. A save into a file leaves the file's styles as they are. `parents` are those of the shape's links (`Editor::parents_of`).
    pub(in crate::write) fn text_style_element(&mut self, sheet: &Sheet, parents: &Parents) -> Result<(), WriteError> {
        let Some(name) = self.kept.attrs.iter().find(|(n, _, _)| n == NAMED_BY).map(|(_, v, _)| v.clone()) else { return Ok(()) };
        self.work.charge_steps(1)?;
        if !self.work.model_path || self.commons.contains(&name) {
            return Ok(());
        }
        let props = self.first_row_props(sheet, true)?.unwrap_or_else(|| Arc::new(Props::nothing()));
        self.work.charge_copy(parents.graphic.iter().chain(&parents.text).map(String::len).sum(), self.limits)?;
        let key = (name.clone(), props.key.clone(), parents.clone());
        let known = self.book.as_ref().and_then(|book| book.held_paragraphs.names.get(&key).cloned());
        let written = match known {
            Some(written) => written,
            None => {
                // The file's style of the name, which the part holds as it was for the kept markup that names it, is the shape's while it says what the shape's row does.
                let in_part = self.row_in_part(&name, &props, parents)?;
                let book = self.book.as_mut().ok_or(WriteError::Mismatch("a new shape without the styles of the part"))?;
                if in_part == InPart::Same {
                    book.held_paragraphs.names.insert(key, name);
                    return Ok(());
                }
                let taken = in_part == InPart::Other || book.held_paragraphs.styles.contains_key(&name);
                let written = if taken { book.names.next(Fam::Paragraph) } else { name.clone() };
                book.names.avoid(std::slice::from_ref(&written));
                book.held_paragraphs.styles.insert(written.clone(), (name.clone(), props, parents.clone()));
                book.held_paragraphs.names.insert(key, written.clone());
                written
            }
        };
        if written != name
            && let Some(attr) = self.kept.attrs.iter_mut().find(|(n, _, _)| n == NAMED_BY)
        {
            attr.1 = written;
        }
        Ok(())
    }

    /// What the part holds of the paragraph style `name` beside the one that says `props` under the parent that `parents` give it: a style of another parent would give the shape another text
    /// link, so it is another style. (What the look leaves out of a style is counted when the style is written.)
    fn row_in_part(&mut self, name: &str, props: &Props, parents: &Parents) -> Result<InPart, WriteError> {
        if !self.holds_style(Fam::Paragraph, name) {
            return Ok(InPart::No);
        }
        let left = self.texts.style_attributes_left;
        let ops = self.style_ops_without(props, &[])?;
        let (kept, parent_stays) = self.remainder_of_text_link(name, &ops, parents)?;
        let made = self.named_style(Fam::Paragraph, (name, name), &ops, &[], Some(kept))?;
        self.texts.style_attributes_left = left;
        let in_part = self.paragraph_in_part(name, made.as_ref().map(|made| made.text.as_str()))?;
        Ok(if in_part == InPart::Same && !parent_stays { InPart::Other } else { in_part })
    }

    /// Writes the paragraph styles the shapes' `draw:text-style-name` names that no style of the text writer stands for (see [`Editor::text_style_element`]): each once, in the order of
    /// their names, with what its shapes' rows say and what the file's style of the name kept, empty when there is nothing of either. A name the text writer made a style under is left to it.
    pub(crate) fn put_held_paragraphs(&mut self) -> Result<(), WriteError> {
        let styles = match self.book.as_mut() {
            Some(book) => std::mem::take(&mut book.held_paragraphs.styles),
            None => return Ok(()),
        };
        for (name, (source, props, parents)) in styles {
            if self.work.written_styles.texts.contains(&(self.part, false, name.clone())) {
                continue;
            }
            self.work.charge_steps(1)?;
            let ops = self.style_ops_without(&props, &[])?;
            if self.make_style_of_text_link(&name, &source, &ops, &parents)? {
                continue;
            }
            let scope = self
                .book
                .as_ref()
                .and_then(|b| b.auto.as_ref())
                .map(|a| a.scope)
                .ok_or(WriteError::Unsupported("a part with no automatic styles"))?;
            let pfx = Pfx::of(&mut self.scopes, scope, self.work);
            self.put_style(format!(
                "<{0}:style {0}:name=\"{1}\" {0}:family=\"paragraph\"{2}/>",
                pfx.style,
                crate::write::splice::escape_value(&name, b'"'),
                pfx.declare
            ))?;
            let book = self.book.as_mut().ok_or(WriteError::Mismatch("a new shape without the styles of the part"))?;
            book.written.push(Written { name, family: Fam::Paragraph, attrs: Vec::new(), prop: 0 });
        }
        Ok(())
    }
}
