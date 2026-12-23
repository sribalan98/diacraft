//! The phases of writing the graphic style of a shape read from a file.

use std::sync::Arc;

use diacraft_doc::Shape;

use crate::read::values::names::Ns;
use crate::write::WriteError;
use crate::write::elements::shapes::Editor;
use crate::write::markup::scan::Fam;
use crate::write::styling::stylemap::Op;
use crate::write::styling::styles::{InPart, KeptAttrs, KeptRest, Written};

/// The name choice of a graphic style: the empty name written as it was, or the name it continues with.
pub(super) enum StyleName {
    EmptyName,
    Continue(Option<String>),
}

/// What a graphic style is made from after its cells' attributes and what the file's style kept.
pub(super) struct StyleWrite<'a> {
    pub(super) name: Option<String>,
    pub(super) parent: Option<&'a str>,
    pub(super) ops: &'a [Op],
    pub(super) dia: &'a [(String, String)],
    pub(super) extra: Vec<(Ns, &'a str, &'a str)>,
    pub(super) rest: Option<&'a KeptRest>,
    pub(super) properties: &'a [Arc<str>],
}

impl Editor<'_, '_> {
    /// `draw:style-name=""` names no style: the attribute is written as the file had it, and no style is made for it.
    pub(super) fn choose_style_name(&mut self, held: Option<&str>, ops: &[Op], dia: &[(String, String)], parent: Option<&str>) -> StyleName {
        if held == Some("") && ops.is_empty() && dia.is_empty() && parent.is_none() {
            return StyleName::EmptyName;
        }
        // A name a common style has is that style's: the shape's automatic style takes another, or it would stand in front of the style it names as its parent.
        let held = held.filter(|name| !name.is_empty() && !self.commons.contains(*name));
        self.note_markers(ops);
        StyleName::Continue(held.map(str::to_owned))
    }

    /// What the file's style kept that no cell reads (the attributes of its graphic properties): made once for the name, and every style made for the shape has it (a clone of it included).
    pub(super) fn style_remainder(&mut self, name: Option<&str>) -> Result<Option<Arc<KeptAttrs>>, WriteError> {
        match name {
            Some(held) => self.remainder_of(held),
            None => Ok(None),
        }
    }

    /// Its paragraph and text properties, as this shape's cells say them.
    pub(super) fn shape_style_properties(
        &mut self,
        shape: &Shape,
        name: Option<&str>,
        kept: Option<&KeptAttrs>,
    ) -> Result<Vec<Arc<str>>, WriteError> {
        match (name, kept) {
            (Some(held), Some(kept)) => self.style_properties(shape, held, &kept.rest),
            _ => Ok(Vec::new()),
        }
    }

    /// A shape that names a style already made, with the same inputs, names it: no byte is copied for it. The names whose kept remainder was written completely are noted.
    pub(super) fn already_made_style(
        &mut self,
        name: Option<&str>,
        kept: Option<&KeptAttrs>,
        properties: &[Arc<str>],
        ops: &[Op],
        dia: &[(String, String)],
        parent: Option<&str>,
    ) -> Option<String> {
        if let Some(held) = name
            && self
                .book
                .as_ref()
                .and_then(|b| b.held_inputs.get(held))
                .is_some_and(|(p, o, d, q)| p.as_deref() == parent && o.as_slice() == ops && d.as_slice() == dia && q.as_slice() == properties)
        {
            return Some(held.to_owned());
        }
        if let (Some(held), true) = (name, kept.is_none_or(|k| k.complete)) {
            self.work.written_styles.graphics.insert((self.part, held.to_owned()));
        }
        None
    }

    /// Joined for a style that is made, which charges the copy, and written under the file's name or a fresh one.
    pub(super) fn write_graphic_style(&mut self, write: StyleWrite<'_>) -> Result<Option<String>, WriteError> {
        let StyleWrite { mut name, parent, ops, dia, extra, rest, properties } = write;
        let joined = properties.concat();
        let mut attrs = Vec::new();
        if let Some(held) = &name {
            // The file's name is written once, for the style the shape has; a shape whose style differs from the one written under it takes a name of its own. So does one whose style
            // differs from the file's, which the part holds as it was for the kept markup that names it.
            let text = self.new_style_with(held, parent, ops, (&extra, rest, &joined), dia, &mut attrs)?;
            let in_part = self.in_part(Fam::Graphic, held, &text)?;
            let book = self.book.as_mut().ok_or(WriteError::Mismatch("a new shape without the styles of the part"))?;
            match book.held_styles.get(held) {
                Some(done) if *done == text => return Ok(Some(held.clone())),
                Some(_) => name = None,
                // A save into the file holds the name already (its style is the file's): the shape takes a style of its own, with the same kept properties.
                None if !self.work.model_path || in_part == InPart::Other => name = None,
                None => {
                    book.held_inputs.insert(held.clone(), (parent.map(str::to_owned), ops.to_vec(), dia.to_vec(), properties.to_vec()));
                    book.held_styles.insert(held.clone(), text.clone());
                    if in_part == InPart::Same {
                        return Ok(Some(held.clone()));
                    }
                    self.put_style(text)?;
                    let book = self.book.as_mut().ok_or(WriteError::Mismatch("a new shape without the styles of the part"))?;
                    book.written.push(Written { name: held.clone(), family: Fam::Graphic, attrs, prop: 0 });
                    return Ok(Some(held.clone()));
                }
            }
        }
        let book = self.book.as_mut().ok_or(WriteError::Mismatch("a new shape without the styles of the part"))?;
        let fresh = book.names.next(Fam::Graphic);
        debug_assert!(name.is_none());
        let mut attrs = Vec::new();
        let text = self.new_style_with(&fresh, parent, ops, (&extra, rest, &joined), dia, &mut attrs)?;
        self.put_style(text)?;
        let book = self.book.as_mut().ok_or(WriteError::Mismatch("a new shape without the styles of the part"))?;
        book.written.push(Written { name: fresh.clone(), family: Fam::Graphic, attrs, prop: 0 });
        Ok(Some(fresh))
    }
}

/// The attributes a cell writes are the cell's; the others are the kept ones (borrowed: nothing is copied here).
pub(super) fn kept_style_attributes<'a>(kept: Option<&'a KeptAttrs>, ops: &[Op]) -> (Option<&'a KeptRest>, Vec<(Ns, &'a str, &'a str)>) {
    let rest = kept.map(|k| &k.rest);
    let extra: Vec<(Ns, &str, &str)> = kept
        .map(|k| {
            k.attrs
                .iter()
                .filter(|(ns, l, _)| !ops.iter().any(|o| o.ns == *ns && o.local == l.as_str()))
                .map(|(ns, l, v)| (*ns, l.as_str(), v.as_str()))
                .collect()
        })
        .unwrap_or_default();
    (rest, extra)
}
