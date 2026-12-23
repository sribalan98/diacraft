//! What a kept automatic text or paragraph style holds that no cell reads, as the style is written with it: the attributes of its properties elements, its parent, its own attributes and the
//! elements it holds, each where it stood.

use std::sync::Arc;

use diacraft_doc::{RawElement, RawNode};

use super::Foreign;
use super::kept_style_at::KeptStyleAt;
use crate::read::values::names::Ns;
use crate::write::elements::frame::Editor;
use crate::write::elements::shapes::Parents;
use crate::write::markup::emit::Pfx;
use crate::write::markup::kept::{Bindings, declared_by, is_qname};
use crate::write::markup::scan::Fam;
use crate::write::splice::has_bad_char;
use crate::write::styling::stylemap::Op;
use crate::write::{WriteError, WriteWork};

/// What a kept text or paragraph style holds of its properties elements that no cell reads ([`Editor::text_remainder`]): the attributes of the element the style is written with, the ones
/// of a paragraph style's text properties (an element of their own), each in the namespaces the writer writes with a prefix of its own and in the namespaces it does not; the children of the two
/// elements; and what the style's own element holds: its parent, its attributes beyond its identity and its other children.
#[derive(Debug, Default)]
pub(in crate::write) struct Remainder {
    pub(super) same: Vec<(Ns, String, String)>,
    pub(super) other: Vec<(Ns, String, String)>,
    pub(super) same_foreign: Vec<Foreign>,
    pub(super) other_foreign: Vec<Foreign>,
    pub(super) same_children: String,
    pub(super) other_children: String,
    /// `style:parent-style-name`, when the package holds a common style of the name.
    pub(super) parent: Option<String>,
    pub(super) own: Vec<Foreign>,
    /// The children that are none of the two properties elements, as markup.
    pub(super) after: String,
}

impl Remainder {
    /// Whether the style holds nothing no cell reads that can be written.
    pub(super) fn is_empty(&self) -> bool {
        self.same.is_empty()
            && self.other.is_empty()
            && self.same_foreign.is_empty()
            && self.other_foreign.is_empty()
            && self.same_children.is_empty()
            && self.other_children.is_empty()
            && !self.is_on_the_style()
    }

    /// Whether the style's own element holds something: a style of no property is one all the same when it does.
    pub(super) fn is_on_the_style(&self) -> bool {
        self.parent.is_some() || !self.own.is_empty() || !self.after.is_empty()
    }
}

impl Editor<'_, '_> {
    /// [`Editor::make_named_style`] for the paragraph style a shape of a file names for its text, under the parent that [`Editor::remainder_of_text_link`] gives it.
    pub(in crate::write) fn make_style_of_text_link(&mut self, name: &str, source: &str, ops: &[Op], parents: &Parents) -> Result<bool, WriteError> {
        let (kept, _) = self.remainder_of_text_link(source, ops, parents)?;
        self.make_named_style(Fam::Paragraph, (name, source), ops, &[], Some(kept))
    }

    /// What the file's paragraph style `source` kept, under the parent the shape's links say (`parents`): the style sheet of its text link where that is not the one of its line and fill, else
    /// the parent the file's style had, if it is that one. Says beside it whether that is the parent the file's style had.
    pub(in crate::write) fn remainder_of_text_link(&mut self, source: &str, ops: &[Op], parents: &Parents) -> Result<(Remainder, bool), WriteError> {
        let mut kept = self.text_remainder(Fam::Paragraph, source, ops, &[])?;
        let of_file = kept.parent.take();
        kept.parent = parents.text.clone().or_else(|| of_file.clone().filter(|parent| parents.graphic.as_ref() == Some(parent)));
        let parent_stays = kept.parent == of_file;
        Ok((kept, parent_stays))
    }

    /// Whether the kept style `el` of the file, which stood under `root`, names a parent that the package made does not hold (a style sheet taken out of the drawing, or an automatic style, which the
    /// standard forbids) or that XML cannot hold: what the parent gave is then the cells' to say, and so is every group the file's style said it stated none of. A step for each attribute of a style
    /// that has more than the two every one has, its name and its family.
    pub(super) fn has_lost_its_parent(&mut self, el: &RawElement, root: &Arc<Bindings>) -> Result<bool, WriteError> {
        if el.attrs.len() <= 2 {
            return Ok(false);
        }
        self.work.charge_steps(el.attrs.len())?;
        let kept = KeptStyleAt::of(el, Arc::clone(root), false);
        Ok(kept.parent().is_some_and(|parent| has_bad_char(parent) || !self.commons.contains(parent)))
    }

    /// What the kept style holds beside the attributes of its properties elements, put in `out`: the parent, the style's own attributes and the elements. What cannot be written is counted in `left`
    /// (a parent the package does not hold, a name that is no qualified name, a value XML cannot hold, a prefix nothing binds, a text or a comment among the children). `holders` says which of the
    /// children are properties elements ([`super::remainder::remainder_attributes`]). The attributes and children are charged (`charge_remainder_walk`), and the bytes of each before they are copied.
    pub(super) fn rest_of_style(
        &mut self,
        family: Fam,
        (kept, holders): (&KeptStyleAt<'_>, &[Option<&str>]),
        out: &mut Remainder,
        left: &mut usize,
    ) -> Result<(), WriteError> {
        match kept.parent() {
            Some(parent) if !kept.orphan => {
                self.work.charge_copy(parent.len(), self.limits)?;
                out.parent = Some(parent.to_owned());
            }
            Some(_) => *left = left.saturating_add(1),
            None => {}
        }
        for (key, value) in kept.el.attrs.iter() {
            if declared_by(key).is_some() || matches!(kept.style_attribute(key), Some("name" | "display-name" | "family" | "parent-style-name")) {
                continue;
            }
            match own_attribute(kept, key, value, self.work, self.limits)? {
                Some(own) => out.own.push(own),
                None => *left = left.saturating_add(1),
            }
        }
        if kept.el.children.is_empty() {
            return Ok(());
        }
        let scope = self.book.as_ref().and_then(|b| b.auto.as_ref()).map(|a| a.scope);
        let scope = scope.ok_or(WriteError::Unsupported("a part with no office:automatic-styles to put a new style in"))?;
        let pfx = Pfx::of(&mut self.scopes, scope, self.work);
        let main = if family == Fam::Text { "text-properties" } else { "paragraph-properties" };
        for (at, child) in kept.el.children.iter().enumerate() {
            let RawNode::Element(child) = child else {
                *left = left.saturating_add(usize::from(!is_blank(child)));
                continue;
            };
            match holders.get(at).copied().flatten() {
                Some(holder) if holder == main => out.same_children.push_str(&self.children_of(child, kept, &pfx, left)?),
                Some("text-properties") => out.other_children.push_str(&self.children_of(child, kept, &pfx, left)?),
                _ => match self.style_element(child, [&kept.own, &*kept.root], &pfx)? {
                    Some(text) => out.after.push_str(&text),
                    None => *left = left.saturating_add(1),
                },
            }
        }
        Ok(())
    }

    /// The elements the properties element `holder` holds, as markup, each with a declaration of the prefixes it takes from outside it.
    fn children_of(&mut self, holder: &RawElement, kept: &KeptStyleAt<'_>, pfx: &Pfx, left: &mut usize) -> Result<String, WriteError> {
        let mut text = String::new();
        if holder.children.is_empty() {
            return Ok(text);
        }
        self.work.charge_steps(holder.children.len().saturating_add(holder.attrs.len()))?;
        let own = super::remainder::declared_bindings(&holder.attrs);
        for child in &holder.children {
            match child {
                RawNode::Element(child) => match self.style_element(child, [&own, &kept.own, &*kept.root], pfx)? {
                    Some(made) => text.push_str(&made),
                    None => *left = left.saturating_add(1),
                },
                other => *left = left.saturating_add(usize::from(!is_blank(other))),
            }
        }
        Ok(text)
    }
}

/// The attribute `key` of the style's own element with its namespace, or `None` when it cannot be written.
fn own_attribute(
    kept: &KeptStyleAt<'_>,
    key: &str,
    value: &str,
    work: &mut WriteWork,
    limits: &crate::Limits,
) -> Result<Option<Foreign>, WriteError> {
    if !is_qname(key) || has_bad_char(value) {
        return Ok(None);
    }
    let (prefix, local) = key.split_once(':').unwrap_or(("", key));
    // An attribute with no prefix is in no namespace, and needs no declaration.
    let uri = if prefix.is_empty() { Some("") } else { kept.uri(None, prefix) };
    let Some(uri) = uri else { return Ok(None) };
    work.charge_copy(key.len().saturating_add(value.len()), limits)?;
    Ok(Some(Foreign { prefix: prefix.to_owned(), uri: uri.to_owned(), local: local.to_owned(), value: value.to_owned() }))
}

/// Whether a node among the children is white space alone, which says nothing in a style.
fn is_blank(node: &RawNode) -> bool {
    matches!(node, RawNode::Text(text) if text.trim().is_empty())
}
