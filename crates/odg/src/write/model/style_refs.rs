//! The styles that a shape and a kept style name: their own, those of their text and those of the markup kept as the file had it.

use std::collections::HashMap;
use std::sync::Arc;

use diacraft_doc::{Kept, OdfParagraph, OdfShape, OdfText, Passthrough, Placed, RawAttrs, RawElement, RawNode, Shape};

use super::{MAX_DEPTH, node_total};
use crate::Limits;
use crate::read::kept::odfdoc::{OTHER, kind_named};
use crate::read::values::names::{Ns, ns_of_uri};
use crate::write::markup::kept::declared_by;
use crate::write::{WriteError, WriteWork};

/// Goes through the names of styles, in a fixed order, and gives each to `each` with the kind of the style ([`kind_named`]). What names a style that `each` gives another name is made again with
/// that name, and what names none is `None`. **A parent is not among them**: it is a common style.
///
/// Every shape, paragraph, run, element and attribute is a step, and every copy is charged before it is made. Markup deeper than [`MAX_DEPTH`], which no save writes, names nothing.
pub(super) struct References<'r> {
    /// The prefixes that the part the names are of binds.
    pub(super) bound: &'r Bound<'r>,
    pub(super) each: &'r mut dyn FnMut(&'static str, &str) -> NewName,
    pub(super) limits: &'r Limits,
    pub(super) work: &'r mut WriteWork,
}

/// The URI that each prefix is bound to, as the file has them: a copy takes the same for each prefix, however long its URI is.
pub(super) type Bound<'a> = HashMap<&'a str, &'a str>;

/// The name a style has instead of the one that is written: `None` for the same.
pub(super) type NewName = Option<Arc<str>>;

impl References<'_> {
    /// What `shape` holds, but not its members.
    pub(super) fn shape(&mut self, shape: &Shape) -> Result<Option<Shape>, WriteError> {
        self.work.charge_steps(1)?;
        let own = shape.ext.get().map(|data| self.own(&data.odf)).transpose()?.flatten();
        let text = shape.text.as_deref().and_then(|text| text.ext.get()).map(|data| self.text(&data.odf)).transpose()?.flatten();
        let foreign = shape.foreign.as_deref().and_then(|foreign| foreign.ext.get()).map(|data| self.kept(&data.odf)).transpose()?.flatten();
        if own.is_none() && text.is_none() && foreign.is_none() {
            return Ok(None);
        }
        let mut made = None;
        let shape = self.copied(&mut made, shape, 0)?;
        if let Some(own) = own {
            shape.ext.make_mut().odf = own;
        }
        if let (Some(odf), Some(text)) = (text, shape.text.as_mut()) {
            Arc::make_mut(text).ext.make_mut().odf = odf;
        }
        if let (Some(kept), Some(foreign)) = (foreign, shape.foreign.as_mut()) {
            Arc::make_mut(foreign).ext.make_mut().odf = kept;
        }
        Ok(made)
    }

    /// What the kept style `style` holds; `kind` is its kind.
    pub(super) fn style(&mut self, style: &RawElement, kind: &'static str) -> Result<Option<RawElement>, WriteError> {
        self.element(style, kind, self.bound, 1)
    }

    /// `made`, which is a copy of `from` when there is none yet. `more` is what it holds beside its own size.
    fn copied<'m, T: Clone>(&mut self, made: &'m mut Option<T>, from: &T, more: usize) -> Result<&'m mut T, WriteError> {
        if made.is_none() {
            self.work.charge_copy(size_of::<T>().saturating_add(more), self.limits)?;
        }
        Ok(made.get_or_insert_with(|| from.clone()))
    }

    /// A shape's own style and markup. (Its held values name definitions, which are the drawing's.)
    fn own(&mut self, odf: &OdfShape) -> Result<Option<OdfShape>, WriteError> {
        let mut made = None;
        if let Some(name) = odf.style_name.as_deref().and_then(|name| (self.each)("graphic", name)) {
            self.copied(&mut made, odf, 0)?.style_name = Some(name);
        }
        if let Some(kept) = self.kept(&odf.kept)? {
            self.copied(&mut made, odf, 0)?.kept = kept;
        }
        Ok(made)
    }

    fn text(&mut self, text: &OdfText) -> Result<Option<OdfText>, WriteError> {
        let size = text.paragraphs.len().saturating_mul(size_of::<OdfParagraph>());
        let mut made = None;
        if let Some(kept) = self.kept(&text.kept)? {
            self.copied(&mut made, text, size)?.kept = kept;
        }
        for (at, paragraph) in text.paragraphs.iter().enumerate() {
            if let Some(paragraph) = self.paragraph(paragraph)?
                && let Some(slot) = self.copied(&mut made, text, size)?.paragraphs.get_mut(at)
            {
                *slot = paragraph;
            }
        }
        Ok(made)
    }

    fn paragraph(&mut self, paragraph: &OdfParagraph) -> Result<Option<OdfParagraph>, WriteError> {
        let (runs, levels) = (paragraph.runs.len(), paragraph.levels.len());
        self.work.charge_steps(runs.saturating_add(levels).saturating_add(1))?;
        let size = size_of_val(paragraph.runs.as_slice()).saturating_add(size_of_val(paragraph.levels.as_slice()));
        let mut made = None;
        if let Some(name) = paragraph.style.name.as_deref().and_then(|name| (self.each)("paragraph", name)) {
            self.copied(&mut made, paragraph, size)?.style.name = Some(name);
        }
        if let Some(element) = self.shell(paragraph.element.as_deref())? {
            self.copied(&mut made, paragraph, size)?.element = Some(element);
        }
        for (at, run) in paragraph.runs.iter().enumerate() {
            let name = run.style.name.as_deref().and_then(|name| (self.each)("text", name));
            let element = self.shell(run.element.as_deref())?;
            if (name.is_some() || element.is_some())
                && let Some(slot) = self.copied(&mut made, paragraph, size)?.runs.get_mut(at)
            {
                slot.style.name = name.or_else(|| slot.style.name.take());
                slot.element = element.or_else(|| slot.element.take());
            }
        }
        for (at, level) in paragraph.levels.iter().enumerate() {
            let list = self.shell(level.list.as_deref())?;
            let item = self.shell(level.item.as_deref())?;
            if (list.is_some() || item.is_some())
                && let Some(slot) = self.copied(&mut made, paragraph, size)?.levels.get_mut(at)
            {
                slot.list = list.or_else(|| slot.list.take());
                slot.item = item.or_else(|| slot.item.take());
            }
        }
        Ok(made)
    }

    /// An element that the text holds without what is read of it.
    fn shell(&mut self, el: Option<&RawElement>) -> Result<Option<Arc<RawElement>>, WriteError> {
        let made = el.map(|el| self.element(el, OTHER, self.bound, 1)).transpose()?.flatten();
        Ok(made.map(Arc::new))
    }

    /// The attributes and children kept of an element of the drawing.
    fn kept(&mut self, kept: &Kept) -> Result<Option<Kept>, WriteError> {
        let mut made = None;
        if let Some(raw) = self.attrs((Ns::Draw, ""), &kept.raw, OTHER, self.bound)? {
            self.copied(&mut made, kept, 0)?.raw = raw;
        }
        let list = kept.kept.shared_list().map_or(&[][..], |list| list.as_slice());
        if let Some(nodes) = self.nodes(list, |placed| &placed.node, |placed, node| Placed { after: placed.after, node }, OTHER, self.bound, 1)? {
            self.copied(&mut made, kept, 0)?.kept = Passthrough::from_nodes(nodes);
        }
        Ok(made)
    }

    fn element(&mut self, el: &RawElement, holder: &'static str, outer: &Bound<'_>, depth: usize) -> Result<Option<RawElement>, WriteError> {
        if depth > MAX_DEPTH {
            return Ok(None);
        }
        let mut own: Option<Bound<'_>> = None;
        if el.attrs.iter().any(|(key, _)| declared_by(key).is_some()) {
            self.work.charge_steps(outer.len())?;
            declare(own.insert(outer.clone()), &el.attrs);
        }
        let bound = own.as_ref().unwrap_or(outer);
        let (prefix, local) = el.name.split_once(':').unwrap_or(("", &el.name));
        let attrs = self.attrs((namespace(bound, prefix), local), &el.attrs, holder, bound)?;
        let children = self.nodes(&el.children, |node| node, |_, node| node, holder, bound, depth.saturating_add(1))?;
        if attrs.is_none() && children.is_none() {
            return Ok(None);
        }
        let children = match children {
            Some(children) => children,
            None => el.children.iter().map(|node| self.copy_of(node)).collect::<Result<_, _>>()?,
        };
        Ok(Some(RawElement { name: Arc::clone(&el.name), attrs: attrs.unwrap_or_else(|| el.attrs.clone()), children }))
    }

    /// The nodes of `list`, when an element of them is made again: the others are copied, each once whatever its depth.
    fn nodes<T>(
        &mut self,
        list: &[T],
        node_of: impl Fn(&T) -> &RawNode,
        put: impl Fn(&T, RawNode) -> T,
        holder: &'static str,
        bound: &Bound<'_>,
        depth: usize,
    ) -> Result<Option<Vec<T>>, WriteError> {
        let mut made: Option<Vec<T>> = None;
        for (at, item) in list.iter().enumerate() {
            let changed = match node_of(item) {
                RawNode::Element(el) => self.element(el, holder, bound, depth)?,
                _ => None,
            };
            if changed.is_some() && made.is_none() {
                self.work.charge_copy(size_of_val(list), self.limits)?;
                made = Some(list.iter().take(at).map(|item| Ok(put(item, self.copy_of(node_of(item))?))).collect::<Result<_, WriteError>>()?);
            }
            if let Some(made) = &mut made {
                let node = match changed {
                    Some(el) => RawNode::Element(el),
                    None => self.copy_of(node_of(item))?,
                };
                made.push(put(item, node));
            }
        }
        Ok(made)
    }

    fn copy_of(&mut self, node: &RawNode) -> Result<RawNode, WriteError> {
        // (A tree too deep to count is past any budget.)
        self.work.charge_copy(node_total(node, usize::MAX).unwrap_or(usize::MAX), self.limits)?;
        Ok(node.clone())
    }

    /// The attributes `attrs` of the element `el`, which is in a style of the kind `holder`.
    fn attrs(&mut self, el: (Ns, &str), attrs: &RawAttrs, holder: &'static str, bound: &Bound<'_>) -> Result<Option<RawAttrs>, WriteError> {
        self.work.charge_steps(attrs.len().saturating_add(1))?;
        let new = |(key, value): (&str, &str)| match key.split_once(':') {
            None | Some(("xmlns", _) | (_, "parent-style-name")) => None,
            Some((prefix, local)) => kind_named(el, (namespace(bound, prefix), local), holder).and_then(|kind| (self.each)(kind, value)),
        };
        let names: Vec<NewName> = attrs.iter().map(new).collect();
        if names.iter().all(Option::is_none) {
            return Ok(None);
        }
        let size = attrs.iter().fold(0usize, |sum, (key, value)| sum.saturating_add(key.len()).saturating_add(value.len()));
        self.work.charge_copy(size, self.limits)?;
        Ok(Some(RawAttrs::from_pairs(attrs.iter().zip(&names).map(|((key, value), name)| (key, name.as_deref().unwrap_or(value))))))
    }
}

/// Puts the declarations among `attrs` into `bound`, over what it holds.
pub(super) fn declare<'a>(bound: &mut Bound<'a>, attrs: &'a RawAttrs) {
    bound.extend(attrs.iter().filter_map(|(key, uri)| Some((declared_by(key)?, uri))));
}

/// What `prefix` is bound to. The attributes of a shape are held under the usual prefixes, whatever the part binds.
fn namespace(bound: &Bound<'_>, prefix: &str) -> Ns {
    match bound.get(prefix) {
        Some(uri) => ns_of_uri(uri),
        None => match prefix {
            "draw" => Ns::Draw,
            "style" => Ns::Style,
            "text" => Ns::Text,
            _ => Ns::Other,
        },
    }
}
