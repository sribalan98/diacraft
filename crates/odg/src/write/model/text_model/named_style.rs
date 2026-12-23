//! The phases of writing a new automatic text or paragraph style with the names the file gave it.

use diacraft_doc::HeldStyleValue;

use super::{Foreign, Remainder};
use crate::read::values::names::Ns;
use crate::write::WriteError;
use crate::write::elements::frame::Editor;
use crate::write::markup::emit::Pfx;
use crate::write::markup::scan::Fam;
use crate::write::styling::stylemap::Op;
use crate::write::styling::styles::Written;

/// A text or paragraph style made, which the part does not hold yet.
pub(in crate::write) struct NamedStyle {
    /// The style's element.
    pub text: String,
    /// What the save's own check asks of it.
    written: Written,
}

/// The attributes a style's held values state, by namespace and local name and value.
pub(super) type HeldAttributes = Vec<(Ns, String, String)>;

impl Editor<'_, '_> {
    /// A new automatic style of `family` called `name`, with the attributes `ops` and the held values `held` (each of its attributes over the op that writes the same name). `source` is the name the file
    /// gave the style, which its kept remainder is found by (`name` itself for a style written under the file's name). `kept` is what the style's remainder holds, when the caller has asked for it already.
    ///
    /// **`None` when no style is made.** A style that would hold no property at all (what its held values state is under a prefix the writer does not spell, and no cell or remainder says anything)
    /// is no style and is not put in the part: the caller names none.
    pub(in crate::write) fn named_style(
        &mut self,
        family: Fam,
        (name, source): (&str, &str),
        ops: &[Op],
        held: &[&HeldStyleValue],
        kept: Option<Remainder>,
    ) -> Result<Option<NamedStyle>, WriteError> {
        let (word, element, prop) = if family == Fam::Text { ("text", "text-properties", 2) } else { ("paragraph", "paragraph-properties", 1) };
        let book = self.book.as_mut().ok_or(WriteError::Mismatch("a text style without the styles of the part"))?;
        let scope =
            book.auto.as_ref().map(|a| a.scope).ok_or(WriteError::Unsupported("a part with no office:automatic-styles to put a new style in"))?;
        let pfx = Pfx::of(&mut self.scopes, scope, self.work);
        let inner = pfx.without_declarations();
        let (mut extra, mut text_extra) = self.held_attributes(family, held)?;
        let (mut carriers, mut text_carriers) = self.held_font_forms(family, &mut extra, &mut text_extra);
        let (kept_ops, mut remainder) = self.kept_remainder(family, source, ops, &mut extra, &text_extra, kept)?;
        let mut wrote: Vec<(Ns, &'static str)> = Vec::new();
        let mut attrs = self.ctx().attributes(&inner, &kept_ops, &mut wrote)?;
        for (ns, local, value) in &extra {
            self.work.charge_attribute(self.limits)?;
            attrs.push_str(&inner.attr(*ns, local, value));
        }
        carriers.append(&mut remainder.same_foreign);
        text_carriers.append(&mut remainder.other_foreign);
        attrs.push_str(&self.foreign_attributes(&pfx, &carriers)?);
        let s = &pfx.style;
        let mut more = String::new();
        if !text_extra.is_empty() || !remainder.other.is_empty() || !text_carriers.is_empty() || !remainder.other_children.is_empty() {
            more.push_str(&format!("<{s}:text-properties"));
            for (ns, local, value) in text_extra.iter().chain(remainder.other.iter()) {
                self.work.charge_attribute(self.limits)?;
                more.push_str(&inner.attr(*ns, local, value));
            }
            more.push_str(&self.foreign_attributes(&pfx, &text_carriers)?);
            more.push_str(&closing(&format!("{s}:text-properties"), &remainder.other_children));
        }
        if attrs.is_empty() && more.is_empty() && remainder.same_children.is_empty() && !remainder.is_on_the_style() {
            return Ok(None);
        }
        let main = main_element(&format!("{s}:{element}"), &attrs, &remainder.same_children);
        let on_style = self.style_tag_rest(&pfx, remainder.parent.as_deref(), &remainder.own)?;
        let text = format!(
            "<{s}:style {s}:name=\"{}\" {s}:family=\"{word}\"{on_style}{}>{main}{more}{}</{s}:style>",
            crate::write::splice::escape_value(name, b'"'),
            pfx.declare,
            remainder.after
        );
        Ok(Some(NamedStyle { text, written: Written { name: name.to_owned(), family, attrs: wrote, prop } }))
    }

    /// Puts the style `made` in the part.
    pub(in crate::write) fn put_named_style(&mut self, made: NamedStyle) -> Result<(), WriteError> {
        self.put_style(made.text)?;
        let book = self.book.as_mut().ok_or(WriteError::Mismatch("a text style without the styles of the part"))?;
        book.written.push(made.written);
        Ok(())
    }

    /// Makes a style ([`Editor::named_style`]) and puts it in the part. Gives whether one was made.
    pub(in crate::write) fn make_named_style(
        &mut self,
        family: Fam,
        names: (&str, &str),
        ops: &[Op],
        held: &[&HeldStyleValue],
        kept: Option<Remainder>,
    ) -> Result<bool, WriteError> {
        let Some(made) = self.named_style(family, names, ops, held, kept)? else { return Ok(false) };
        self.put_named_style(made)?;
        Ok(true)
    }

    /// The held attributes by the namespace and local name they stand for: the standard's own prefixes of the two namespaces a properties element is written with. A paragraph style's text
    /// properties (the values of a group of the text) go on an element of their own.
    pub(super) fn held_attributes(&mut self, family: Fam, held: &[&HeldStyleValue]) -> Result<(HeldAttributes, HeldAttributes), WriteError> {
        let mut extra: HeldAttributes = Vec::new();
        let mut text_extra: HeldAttributes = Vec::new();
        for value in held {
            let target = if family == Fam::Paragraph && !value.group.is_paragraph() { &mut text_extra } else { &mut extra };
            for (key, text) in value.attrs.iter() {
                let Some((prefix, local)) = key.split_once(':') else { continue };
                let ns = match prefix {
                    "fo" => Ns::Fo,
                    "style" => Ns::Style,
                    _ => continue,
                };
                if !crate::write::markup::kept::is_qname(key) || crate::write::splice::has_bad_char(text) {
                    continue;
                }
                // A face is named by a face the part declares: the file's own name while it does, else the declared face of the family of the text.
                let text = if ns == Ns::Style && super::is_face_attribute(local) { self.declared_face_of(local, text)? } else { text.to_owned() };
                target.push((ns, local.to_owned(), text));
            }
        }
        Ok((extra, text_extra))
    }

    /// **A weight, a slant or a variant that ODF 1.4 lists no value for** is written as the value it lists nearest, and the value it had rides in DiaCraft's own attribute beside it, as
    /// the remainder's are: a statement a held value makes is the file's, and an earlier version of the standard took any text there.
    pub(super) fn held_font_forms(
        &mut self,
        family: Fam,
        extra: &mut [(Ns, String, String)],
        text_extra: &mut [(Ns, String, String)],
    ) -> (Vec<Foreign>, Vec<Foreign>) {
        let (mut carriers, mut text_carriers) = (Vec::new(), Vec::new());
        if !self.legacy {
            if family == Fam::Text {
                self.forms_1_4(extra, &mut carriers);
            }
            self.forms_1_4(text_extra, &mut text_carriers);
        }
        (carriers, text_carriers)
    }

    /// **What the file's style held that no cell reads** (its kept remainder, such as the sizes of the Asian and complex scripts): the attributes of its paragraph and text properties that neither a cell nor a held value writes, each on the element it was read from, as a graphic style's are.
    pub(super) fn kept_remainder(
        &mut self,
        family: Fam,
        source: &str,
        ops: &[Op],
        extra: &mut HeldAttributes,
        text_extra: &[(Ns, String, String)],
        kept: Option<Remainder>,
    ) -> Result<(Vec<Op>, Remainder), WriteError> {
        let kept_ops: Vec<Op> =
            ops.iter().filter(|o| !extra.iter().any(|(ns, local, _)| o.ns == *ns && o.local == local.as_str())).cloned().collect();
        let mut remainder = match kept {
            Some(kept) => kept,
            None => {
                let written: Vec<(Ns, String, String)> = extra.iter().chain(text_extra.iter()).cloned().collect();
                self.text_remainder(family, source, &kept_ops, &written)?
            }
        };
        extra.extend(std::mem::take(&mut remainder.same));
        Ok((kept_ops, remainder))
    }

    /// What the start tag of a style of the file says besides its name and its family: the parent it named and the attributes of its own element, as the file had them.
    pub(super) fn style_tag_rest(&mut self, pfx: &Pfx, parent: Option<&str>, own: &[Foreign]) -> Result<String, WriteError> {
        let mut text = String::new();
        if let Some(parent) = parent {
            self.work.charge_attribute(self.limits)?;
            text.push_str(&pfx.without_declarations().attr(Ns::Style, "parent-style-name", parent));
        }
        text.push_str(&self.foreign_attributes(pfx, own)?);
        Ok(text)
    }
}

/// The element of the properties the style is written with, `name`, with its attributes and the elements it held: none for a style that has neither (a paragraph style that stated text properties
/// alone, a style that says no more than its parent).
pub(super) fn main_element(name: &str, attrs: &str, children: &str) -> String {
    if attrs.is_empty() && children.is_empty() { String::new() } else { format!("<{name}{attrs}{}", closing(name, children)) }
}

/// The end of the start tag of the element `name`, its children and its end tag, or the end of an empty element.
pub(super) fn closing(name: &str, children: &str) -> String {
    if children.is_empty() { "/>".to_owned() } else { format!(">{children}</{name}>") }
}
