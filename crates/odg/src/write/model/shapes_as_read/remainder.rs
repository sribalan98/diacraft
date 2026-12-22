//! The cached kept remainder of an automatic graphic style: its index and bindings, its attributes and its children.

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_doc::{RawElement, RawNode};
use diacraft_sort::SharedSort as _;

use super::{KeepAt, StyleKeep, attr_ns, local};
use crate::write::WriteError;
use crate::write::elements::shapes::Editor;
use crate::write::markup::emit::Pfx;
use crate::write::markup::kept::{Bindings, declare_into, declared_by};
use crate::write::splice::has_bad_char;
use crate::write::styling::styles::KeptAttrs;

/// What looking up the remainder of a style found: one already made, or the element and bindings its attributes and children are read from.
pub(super) struct CachedRemainder<'w> {
    pub(super) hit: Option<Arc<KeptAttrs>>,
    pub(super) found: Option<RemainderStart<'w>>,
}

/// The kept style element and bindings its attributes and children are read from, with what the remainder starts as.
pub(super) struct RemainderStart<'w> {
    pub(super) el: &'w RawElement,
    pub(super) pfx: Pfx,
    pub(super) bound: Bindings,
    pub(super) made: StyleKeep,
}

impl<'w> Editor<'_, 'w> {
    /// The cache checks and the index of the model's automatic graphic styles, the bindings of the content part and the setup of the style's remainder.
    pub(super) fn cached_remainder(&mut self, name: &str) -> Result<CachedRemainder<'w>, WriteError> {
        if let Some(made) = self.book.as_ref().and_then(|b| b.remainder_cache.get(name)) {
            return Ok(CachedRemainder { hit: Some(Arc::clone(made)), found: None });
        }
        let doc = self.doc;
        let Some(odf) = doc.ext.get().map(|d| &d.odf) else { return Ok(CachedRemainder { hit: None, found: None }) };
        if self.book.as_ref().is_some_and(|b| b.remainders.is_none()) {
            self.work.charge_steps(odf.styles.len().saturating_add(1))?;
            let mut index: HashMap<String, usize> = HashMap::new();
            for (at, kept) in odf.styles.iter().enumerate() {
                if kept.family.as_ref() == "auto:graphic" {
                    index.entry(kept.name.to_string()).or_insert(at);
                }
            }
            // Where a prefix a style kept is bound when the style does not declare it: the root of `content.xml` and the container of its automatic styles, as the file had them.
            let mut bound = Bindings::new();
            for key in ["content.xml", "content.xml/office:automatic-styles"] {
                if let Some((_, attrs)) = odf.roots.iter().find(|(n, _)| &**n == key) {
                    self.work.charge_steps(attrs.len())?;
                    declare_into(&mut bound, attrs.iter());
                }
            }
            if let Some(book) = self.book.as_mut() {
                book.remainders = Some(index);
                book.remainder_bound = Some(bound);
            }
        }
        let at = self.book.as_ref().and_then(|b| b.remainders.as_ref()).and_then(|m| m.get(name)).copied();
        let Some(kept) = at.and_then(|at| odf.styles.get(at)) else { return Ok(CachedRemainder { hit: None, found: None }) };
        let el = &kept.element;
        self.work.charge_steps(el.attrs.len().saturating_add(el.children.len()).saturating_add(1))?;
        let scope =
            self.book.as_ref().and_then(|b| b.auto.as_ref()).map(|a| a.scope).ok_or(WriteError::Unsupported("a part with no automatic styles"))?;
        let pfx = Pfx::of(&mut self.scopes, scope, self.work);
        let bound = self.book.as_ref().and_then(|b| b.remainder_bound.clone()).unwrap_or_default();
        let made = StyleKeep { complete: true, ..StyleKeep::default() };
        Ok(CachedRemainder { hit: None, found: Some(RemainderStart { el, pfx, bound, made }) })
    }

    /// The style's own attributes: its identity is written by the style, and a declaration is no attribute (it binds what the others use).
    pub(super) fn remainder_attributes(
        &mut self,
        made: &mut StyleKeep,
        el: &RawElement,
        pfx: &Pfx,
        bound: &Bindings,
    ) -> Result<Bindings, WriteError> {
        let mut own_bound = Bindings::new();
        declare_into(&mut own_bound, el.attrs.iter());
        for (k, v) in el.attrs.iter() {
            if declared_by(k).is_some() || matches!(local(k), "name" | "family" | "parent-style-name") {
                continue;
            }
            self.kept_attribute(made, KeepAt::Own, (k, v), [&own_bound, bound], pfx)?;
            Self::bound_rest(made)?;
        }
        Ok(own_bound)
    }

    /// The style's children: its properties and other elements written where they stood, with what its graphic properties keep and the rest of the style, bounded as each piece is made.
    pub(super) fn remainder_children(
        &mut self,
        mut made: StyleKeep,
        el: &RawElement,
        pfx: &Pfx,
        bound: &Bindings,
        own_bound: Bindings,
    ) -> Result<Arc<KeptAttrs>, WriteError> {
        let mut seen_graphic = false;
        for child in &el.children {
            let RawNode::Element(props) = child else {
                // A text, a comment or an instruction among the children has no place in the style written, unless it is blank.
                if !matches!(child, RawNode::Text(t) if t.trim().is_empty()) {
                    made.complete = false;
                }
                continue;
            };
            // The paragraph and the text properties are written after the graphic properties in ODF's order, and for each shape when a cell reads an attribute of one.
            let holder = super::style_holder(props, [&own_bound, bound], self.work)?;
            let text = holder == Some("text-properties");
            if (text || holder == Some("paragraph-properties")) && !made.rest.properties.iter().any(|kept| kept.text == text) {
                match self.kept_properties(props, text, [&own_bound, bound], pfx)? {
                    Some(kept) => made.rest.properties.push(kept),
                    None => made.complete = false,
                }
                Self::bound_rest(&made)?;
                continue;
            }
            if holder != Some("graphic-properties") || seen_graphic {
                // Another properties element, or any other child: written whole after the graphic properties.
                match self.style_element(props, [&own_bound, bound], pfx)? {
                    Some(text) => made.rest.after.push_str(&text),
                    None => made.complete = false,
                }
                Self::bound_rest(&made)?;
                continue;
            }
            seen_graphic = true;
            self.work.charge_steps(props.attrs.len().saturating_add(props.children.len()))?;
            let mut holder_bound = Bindings::new();
            declare_into(&mut holder_bound, props.attrs.iter());
            for (k, v) in props.attrs.iter() {
                if declared_by(k).is_some() {
                    continue;
                }
                match attr_ns(k) {
                    Some((ns, l)) if !has_bad_char(v) => {
                        // The bytes of the value are charged before they are copied, once for the style (the copy is shared by every shape that names it).
                        self.work.charge_copy(v.len().saturating_add(l.len()), self.limits)?;
                        made.attrs.push((ns, l.to_owned(), v.to_owned()));
                    }
                    Some(_) => made.complete = false,
                    None => self.kept_attribute(&mut made, KeepAt::Graphic, (k, v), [&holder_bound, &own_bound, bound], pfx)?,
                }
                Self::bound_rest(&made)?;
            }
            for inner in &props.children {
                match inner {
                    RawNode::Element(e) => match self.style_element(e, [&holder_bound, &own_bound, bound], pfx)? {
                        Some(text) => made.rest.graphic_children.push_str(&text),
                        None => made.complete = false,
                    },
                    RawNode::Text(t) if t.trim().is_empty() => {}
                    _ => made.complete = false,
                }
                Self::bound_rest(&made)?;
            }
        }
        made.rest.properties.shared_sort_by_key(|kept| kept.text);
        made.rest.own_bound = own_bound;
        Ok(Arc::new(KeptAttrs { attrs: made.attrs, complete: made.complete, rest: made.rest }))
    }
}
