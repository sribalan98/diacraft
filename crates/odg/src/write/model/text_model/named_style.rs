//! The phases of writing a new automatic text or paragraph style with the names the file gave it.

use diacraft_doc::HeldStyleValue;

use super::{Foreign, Remainder};
use crate::read::values::names::Ns;
use crate::write::WriteError;
use crate::write::elements::frame::Editor;
use crate::write::markup::scan::Fam;
use crate::write::styling::stylemap::Op;

/// The attributes a style's held values state, by namespace and local name and value.
pub(super) type HeldAttributes = Vec<(Ns, String, String)>;

impl Editor<'_, '_> {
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

    /// **What the file's style held that no cell reads** (its kept remainder: the sizes of the Asian and complex scripts of 406 visits were found dropped with no
    /// word): the attributes of its paragraph and text properties that neither a cell nor a held value writes, each on the element it was read from, as a graphic style's are.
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
}

/// A paragraph style that stated text properties and no paragraph properties has no element of the paragraph properties.
pub(super) fn main_element(family: Fam, style: &str, element: &str, attrs: &str, more: &str) -> String {
    if family == Fam::Paragraph && attrs.is_empty() && !more.is_empty() { String::new() } else { format!("<{style}:{element}{attrs}/>") }
}
