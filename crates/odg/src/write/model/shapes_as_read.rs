//! A shape of the model path written back as it was read.
//!
//! A shape the `.odg` reader made holds, in its `odf` slot, the element it was read from, its automatic style, the unit of each length no cell
//! spells, and the values its cells only approximate. While their stamps hold, it is written as read: its element ([`PLAIN`] kinds keep theirs while
//! the outline's stamp holds and the element can say the frame), its style name, its lengths in the file's units, a layer and a text style only where
//! the file had them. A held `draw:transform` is written as held, its last translation moved, while size and turn are unchanged. When a stamp fails,
//! the shape is written from its cells as a new shape is, but it keeps its style name while the style's cells are as they were; a held name is
//! written once, and a name two different styles would take goes fresh to the second ([`held_graphic_names`]).
mod args;
mod as_read;
mod now;
mod object_kind;
mod plain;
mod remainder;
mod style;

use std::collections::HashSet;

use diacraft_doc::{Document, HeldGroup, RawElement, RawNode, Shape, Sheet};

use crate::read::values::names::Ns;
use crate::read::values::units::{LenUnit, length};
use crate::read::{frame_read, transform_map, turn_beside_mirrors};
use crate::write::changes::compare::PageDiff;
use crate::write::elements::own::{self, Pose};
use crate::write::elements::shapes::{Editor, Element, Kind, NewShape, TierCtx, refuse, static_name, turn_and_flips};
use crate::write::elements::transform::{placing, translated};
use crate::write::markup::emit::Pfx;
use crate::write::markup::kept::{Bindings, own_binding};
use crate::write::markup::lengths::{length_text, same, unit_of_suffix, unit_of_word};
use crate::write::markup::scan::Fam;
use crate::write::splice::has_bad_char;
use crate::write::styling::stylemap::{GRAPHIC, Op, Val};
use crate::write::styling::styles::{KeptAttr, KeptAttrs, KeptRest, Written};
use crate::write::{WriteError, elements};
pub(crate) use args::HeadAttrs;
pub(crate) use as_read::AsRead;
use now::Now;
pub(crate) use object_kind::ObjectKind;

/// The words of the refusal of an automatic style that keeps more than a shape's kept markup may be.
const WORDS_KEPT_STYLE_BIG: &str = "an automatic style that keeps more than 1 MiB of the markup of the file it was read from beside what its cells say (its attributes and the elements kept whole)";

/// The elements of ODF's drawing namespace a shape is written back as when its outline is its element's own.
const PLAIN: [&str; 8] = ["rect", "ellipse", "circle", "regular-polygon", "polygon", "polyline", "path", "frame"];

/// What a kept style's remainder is made of while it is made ([`Editor::remainder_of`]).
#[derive(Default)]
struct StyleKeep {
    attrs: Vec<(Ns, String, String)>,
    complete: bool,
    rest: KeptRest,
}

/// The element of a kept style an attribute is written on.
#[derive(Clone, Copy)]
enum KeepAt {
    /// The `style:style` element.
    Own,
    /// Its graphic properties.
    Graphic,
}

/// Why a shape is not written as it was read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum NotRead {
    /// It holds no element: no `.odg` reader made it.
    NoElement,
    /// It holds this many names or values the writer does not write.
    Refused(usize),
}

/// How a frame the shape was read with compares with the one it has.
enum Was {
    Same,
    /// The size and the turn are as they were: the frame moved by this much on the page (inches, y down).
    Moved(f64, f64),
    Changed,
}

impl Editor<'_, '_> {
    /// `inches` as a length in `unit`.
    fn length_in(&self, inches: f64, unit: LenUnit) -> Result<String, WriteError> {
        length_text(inches, unit).ok_or(WriteError::Unsupported("a length too large to write"))
    }

    /// Whether the ends of a segment are where the file had them: the ends it was read with (and its transform) put on the page are the ends it has.
    pub(in crate::write) fn ends_as_read(&self, read: &AsRead, ends: [(f64, f64); 2]) -> bool {
        let Some(held) = read.frame1d.as_deref() else { return false };
        let Some(map) = transform_map(text_of(held, "draw:transform")) else { return false };
        let at = |x: &str, y: &str| map.apply(inches(held, x).unwrap_or(0.0), inches(held, y).unwrap_or(0.0));
        let (b, e) = (at("svg:x1", "svg:y1"), at("svg:x2", "svg:y2"));
        let page = |p: (f64, f64)| (p.0, self.height - p.1);
        let same_point = |a: (f64, f64), b: (f64, f64)| same(a.0, b.0) && same(a.1, b.1);
        same_point(b, page(ends[0])) && same_point(e, page(ends[1]))
    }

    /// The route attributes the file held (`svg:d`, `svg:viewBox`, `draw:line-skew`), as written.
    pub(in crate::write) fn held_route(&self, pfx: &Pfx, held: &[(String, String)]) -> Result<String, WriteError> {
        self.held_text(pfx, held, &mut Vec::new())
    }

    /// The lengths of a style written in the unit the cell they come from shows (`svg:stroke-width` in the unit of `LineWeight`, the paddings in those of the margins): a
    /// style length is in inches in the ops and goes by the page's unit otherwise, which would respell `1pt` as `0.035cm`. A cell with no unit a length can spell keeps the page's.
    pub(in crate::write) fn in_cell_units(&self, ops: Vec<Op>, sheet: &Sheet) -> Vec<Op> {
        ops.into_iter()
            .map(|op| {
                let cell = match (op.ns, op.local) {
                    (Ns::Svg, "stroke-width") => "LineWeight",
                    (Ns::Fo, "padding-top") => "TopMargin",
                    (Ns::Fo, "padding-bottom") => "BottomMargin",
                    (Ns::Fo, "padding-left") => "LeftMargin",
                    (Ns::Fo, "padding-right") => "RightMargin",
                    _ => return op,
                };
                match (&op.val, sheet.cell(cell).and_then(|c| c.unit.as_deref()).and_then(unit_of_word)) {
                    (crate::write::styling::stylemap::Val::Length(inches), Some(unit)) => match length_text(*inches, unit) {
                        Some(text) => Op { val: crate::write::styling::stylemap::Val::Text(text), ..op },
                        None => op,
                    },
                    _ => op,
                }
            })
            .collect()
    }

    /// What the file's automatic graphic style `name` kept that no cell reads and that is written with the style: the attributes of its graphic
    /// properties in ODF's namespaces ([`KeptAttrs::attrs`]) and **the rest of what it kept, each where it stood** ([`KeptAttrs::rest`]): the style's own attributes beyond its identity, the
    /// attributes of its graphic properties in other namespaces (with the declaration of their prefix), the children of its graphic properties, and its other children (the paragraph and text
    /// properties it held, a `style:map`). `complete` says that is all of what the model's kept style of the name holds; what cannot be written (a name that is no qualified name, a value XML
    /// cannot hold, a prefix whose namespace nothing says, a text or a comment among its children) is left out and the note counts the style. Counted before anything is made; **made once for
    /// a name**, and shared by every shape that names it.
    pub(in crate::write) fn remainder_of(&mut self, name: &str) -> Result<Option<std::sync::Arc<KeptAttrs>>, WriteError> {
        let cached = self.cached_remainder(name)?;
        if let Some(made) = cached.hit {
            return Ok(Some(made));
        }
        let Some(remainder::RemainderStart { el, pfx, bound, made }) = cached.found else { return Ok(None) };
        let mut made = made;
        let own_bound = self.remainder_attributes(&mut made, el, &pfx, &bound)?;
        let made = self.remainder_children(made, el, &pfx, &bound, own_bound)?;
        if let Some(book) = self.book.as_mut() {
            book.remainder_cache.insert(name.to_owned(), std::sync::Arc::clone(&made));
        }
        Ok(Some(made))
    }

    /// A style keeps no more beyond its graphic properties' attributes of ODF's namespaces than a shape's kept markup may be: past it the save is refused in words (checked as each piece is made, so
    /// that one that is past it is never walked to its end).
    fn bound_rest(made: &StyleKeep) -> Result<(), WriteError> {
        if made.rest.bytes() > crate::write::elements::shapes::MOST_KEPT_PER_SHAPE {
            return Err(WriteError::Unsupported(WORDS_KEPT_STYLE_BIG));
        }
        Ok(())
    }

    /// Takes one attribute `(name, value)` of a kept style into `made`, at `at`: one of ODF's own namespaces by the prefix the file spelled it with, any other by the namespace its prefix
    /// stands for in `bound` (the declarations where it stood, the nearest first). **An attribute that cannot be written is left out and the style is not complete**: a name that is no
    /// qualified name, a value XML cannot hold, a prefix nothing binds, or one the writer has for another namespace on the element it goes on.
    fn kept_attribute<'a>(
        &mut self,
        made: &mut StyleKeep,
        at: KeepAt,
        (name, value): (&str, &str),
        bound: impl IntoIterator<Item = &'a crate::write::markup::kept::Bindings>,
        pfx: &Pfx,
    ) -> Result<(), WriteError> {
        use crate::write::markup::kept::is_qname;
        let into = match at {
            KeepAt::Own => &mut made.rest.own,
            KeepAt::Graphic => &mut made.rest.graphic_foreign,
        };
        if !is_qname(name) || has_bad_char(value) {
            made.complete = false;
            return Ok(());
        }
        // The bytes of the value are charged before they are copied, once for the style.
        self.work.charge_copy(name.len().saturating_add(value.len()), self.limits)?;
        if let Some((ns, l)) = attr_ns(name) {
            into.push(KeptAttr::Odf(ns, l.to_owned(), value.to_owned()));
            return Ok(());
        }
        let (prefix, local) = name.split_once(':').unwrap_or(("", name));
        // An attribute with no prefix is in no namespace, and needs no declaration.
        if prefix.is_empty() {
            into.push(KeptAttr::Foreign { prefix: String::new(), uri: String::new(), local: local.to_owned(), value: value.to_owned() });
            return Ok(());
        }
        let uri = bound.into_iter().find_map(|b| b.get(prefix)).map(String::as_str).filter(|u| !u.is_empty());
        let writer = [
            (pfx.draw.as_str(), crate::write::markup::scan::DRAW_URI),
            (pfx.svg.as_str(), crate::write::markup::scan::SVG_URI),
            (pfx.fo.as_str(), crate::write::markup::scan::FO_URI),
            (pfx.style.as_str(), crate::write::markup::scan::STYLE_URI),
            (pfx.text.as_str(), crate::write::markup::scan::TEXT_URI),
            (crate::ext::names::PREFIX, crate::write::markup::scan::DIACRAFT_URI),
        ];
        match uri {
            // A prefix the writer has for another namespace on this element cannot be declared again.
            Some(uri) if writer.iter().any(|(p, u)| *p == prefix && *u != uri) => made.complete = false,
            Some(uri) => {
                into.push(KeptAttr::Foreign { prefix: prefix.to_owned(), uri: uri.to_owned(), local: local.to_owned(), value: value.to_owned() })
            }
            None => made.complete = false,
        }
        Ok(())
    }

    /// The text of the kept element `el` as it stands in the style, with a declaration for each prefix it uses and does not declare itself that the writer does not bind to the same namespace
    /// where the style is written; `None` when the namespace of a prefix is nowhere (the style is then not complete). **Bounded** to what a shape's kept markup may be, charged by what it walks
    /// and copies before it is made, and refused in words past the bound or for markup XML cannot hold.
    pub(in crate::write) fn style_element<'a>(
        &mut self,
        el: &RawElement,
        bound: impl IntoIterator<Item = &'a crate::write::markup::kept::Bindings> + Clone,
        pfx: &Pfx,
    ) -> Result<Option<String>, WriteError> {
        if !super::super::model::bounded_element(el, crate::write::elements::shapes::MOST_KEPT_PER_SHAPE) {
            return Err(WriteError::Unsupported(WORDS_KEPT_STYLE_BIG));
        }
        let Some(free) = crate::write::markup::kept::free_prefixes(el) else { return refuse(crate::write::splice::WORDS_XML_CHAR) };
        self.work.charge_steps(free.steps)?;
        let writer = [
            (pfx.draw.as_str(), crate::write::markup::scan::DRAW_URI),
            (pfx.svg.as_str(), crate::write::markup::scan::SVG_URI),
            (pfx.fo.as_str(), crate::write::markup::scan::FO_URI),
            (pfx.style.as_str(), crate::write::markup::scan::STYLE_URI),
            (pfx.text.as_str(), crate::write::markup::scan::TEXT_URI),
        ];
        let mut declare: Vec<(String, String)> = Vec::new();
        for prefix in &free.prefixes {
            // The default namespace of an element with no prefix is the one the file bound where it stood, when it bound one.
            let uri = bound.clone().into_iter().find_map(|b| b.get(prefix.as_str())).map(String::as_str);
            match uri {
                None if prefix.is_empty() => {}
                None => return Ok(None),
                Some(uri) if writer.iter().any(|(p, u)| p == prefix && *u == uri) => {}
                Some(uri) => declare.push((prefix.clone(), uri.to_owned())),
            }
        }
        let estimate = crate::write::model::element_total(el, elements::shapes::MOST_KEPT_PER_SHAPE).unwrap_or(elements::shapes::MOST_KEPT_PER_SHAPE);
        let declared = declare.iter().fold(0usize, |sum, (p, u)| sum.saturating_add(p.len()).saturating_add(u.len()).saturating_add(10));
        self.work.charge_copy(estimate.saturating_add(declared), self.limits)?;
        match crate::write::markup::kept::element_text(el, &declare) {
            Some(text) => Ok(Some(text)),
            None => refuse(crate::write::splice::WORDS_XML_CHAR),
        }
    }

    /// The unit the length attribute `attr` was written in: the unit the shape's `units` hold, else the one the cell `cell` shows, else the page's.
    fn unit_for(&self, read: Option<&AsRead>, attr: &str, sheet: &Sheet, cell: &str) -> LenUnit {
        read.and_then(|r| r.held_unit(attr)).or_else(|| sheet.cell(cell).and_then(|c| c.unit.as_deref()).and_then(unit_of_word)).unwrap_or(self.unit)
    }

    /// The attributes `held` gives as text under the writer's prefixes, each in the namespace its own prefix names, and what they say for the check of the bytes made.
    fn held_text(&self, pfx: &Pfx, held: &[(String, String)], wrote: &mut Vec<(Ns, &'static str)>) -> Result<String, WriteError> {
        let mut text = String::new();
        for (name, value) in held {
            let Some((ns, local)) = attr_ns(name) else { return Err(WriteError::Unsupported(crate::write::splice::WORDS_XML_CHAR)) };
            text.push_str(&pfx.attr_checked(ns, local, value)?);
            match (ns, local) {
                (Ns::Svg, "x" | "y" | "width" | "height" | "x1" | "y1" | "x2" | "y2") => wrote.push((Ns::Svg, static_name(local))),
                (Ns::Draw, "transform") => wrote.push((Ns::Draw, "transform")),
                _ => {}
            }
        }
        Ok(text)
    }

    /// The attributes of the frame of a 2-D shape (the corner it is placed by, its size and its transform) for the element of `read` or for a new shape (`read` is `None`): the frame the
    /// shape was read with while it is the frame it has, moved by what it moved, and otherwise written from the cells in the units the lengths were read in.
    pub(in crate::write) fn frame_attrs(
        &mut self,
        read: Option<&AsRead>,
        (sheet, pose, angle, flipped): (&Sheet, &Pose, f64, bool),
        pfx: &Pfx,
        wrote: &mut Vec<(Ns, &'static str)>,
    ) -> Result<String, WriteError> {
        let (w, h) = pose.size;
        let centre = pose.centre;
        let now = Now { centre, size: pose.size, angle, flipped };
        if let Some(held) = read.and_then(|r| r.frame2d.as_deref()) {
            match now.against(held, self.height) {
                Was::Same => return self.held_text(pfx, held, wrote),
                Was::Moved(dx, dy) => {
                    let mut moved: Vec<(String, String)> = Vec::with_capacity(held.len());
                    for (name, value) in held {
                        if name == "draw:transform" {
                            let text = translated(value, dx, dy, self.unit).ok_or(WriteError::Unsupported("a length too large to write"))?;
                            moved.push((name.clone(), text));
                        } else {
                            moved.push((name.clone(), value.clone()));
                        }
                    }
                    return self.held_text(pfx, &moved, wrote);
                }
                Was::Changed => {}
            }
        }
        let mut text = String::new();
        for (attr, cell, value) in [("svg:width", "Width", w), ("svg:height", "Height", h)] {
            let unit = self.unit_for(read, attr, sheet, cell);
            let local = local(attr);
            text.push_str(&pfx.attr(Ns::Svg, local, &self.length_in(value, unit)?));
            wrote.push((Ns::Svg, static_name(local)));
        }
        let top = self.height - centre.1;
        if !flipped && angle == 0.0 {
            for (attr, cell, value) in [("svg:x", "PinX", centre.0 - w / 2.0), ("svg:y", "PinY", top - h / 2.0)] {
                let unit = self.unit_for(read, attr, sheet, cell);
                let local = local(attr);
                text.push_str(&pfx.attr(Ns::Svg, local, &self.length_in(value, unit)?));
                wrote.push((Ns::Svg, static_name(local)));
            }
        } else {
            // **A frame that is flipped keeps its flip**: a plain element has no mirror of its own, so the flip a shape was read with, or was given, is in the transform (the reader's
            // `FlipY`), and a frame written with a turn or none would lose it.
            let unit = self.unit_for(read, "draw:transform", sheet, "PinX");
            let transform = placing(angle, (centre.0, top), (w, h), flipped, unit).ok_or(WriteError::Unsupported("a length too large to write"))?;
            text.push_str(&pfx.attr(Ns::Draw, "transform", &transform));
            wrote.push((Ns::Draw, "transform"));
        }
        Ok(text)
    }

    /// The ends of a segment (`svg:x1` to `svg:y2`): the ends as written while they are the ends the segment has, and otherwise the ends from the cells, each in the unit it was read in.
    pub(in crate::write) fn ends_attrs(
        &mut self,
        read: Option<&AsRead>,
        sheet: &Sheet,
        ends: [(f64, f64); 2],
        pfx: &Pfx,
        wrote: &mut Vec<(Ns, &'static str)>,
    ) -> Result<String, WriteError> {
        if let Some(read) = read
            && let Some(held) = read.frame1d.as_deref()
            && self.ends_as_read(read, ends)
        {
            return self.held_text(pfx, held, wrote);
        }
        let mut text = String::new();
        let values = [
            ("svg:x1", "BeginX", ends[0].0),
            ("svg:y1", "BeginY", self.height - ends[0].1),
            ("svg:x2", "EndX", ends[1].0),
            ("svg:y2", "EndY", self.height - ends[1].1),
        ];
        for (attr, cell, value) in values {
            let unit = self.unit_for(read, attr, sheet, cell);
            let local = local(attr);
            text.push_str(&pfx.attr(Ns::Svg, local, &self.length_in(value, unit)?));
            wrote.push((Ns::Svg, static_name(local)));
        }
        Ok(text)
    }

    /// The style ops of a shape read from a file that is written as a custom shape: **a plain element that becomes a custom shape keeps its frame**. LibreOffice fits a custom
    /// shape's frame to its text when the style says nothing of `draw:auto-grow-height`, and the style of a `draw:rect` or a `draw:ellipse` need say nothing: a flipped
    /// rectangle 56.69 pt tall was drawn 27.3 pt tall. It is a new custom shape: one that holds text, whose own style has no `draw:auto-grow-height` (one a
    /// parent has does not count), gets `false`. **A custom shape of the file keeps its style as it was** (adding it would change the frame of a shape nobody retyped).
    pub(in crate::write) fn frame_held(&mut self, read: &AsRead, holds_text: bool, mut ops: Vec<Op>) -> Result<Vec<Op>, WriteError> {
        const GROW: &str = "auto-grow-height";
        if !holds_text || read.element == "custom-shape" {
            return Ok(ops);
        }
        let own = match read.style.as_deref().filter(|name| !name.is_empty()) {
            Some(name) => self.remainder_of(name)?,
            None => None,
        };
        if !own.is_some_and(|kept| kept.attrs.iter().any(|(ns, local, _)| *ns == Ns::Draw && local == GROW)) {
            ops.push(Op { prop: GRAPHIC, ns: Ns::Draw, local: GROW, val: Val::Text("false".to_owned()) });
        }
        Ok(ops)
    }

    /// The names of the automatic styles of a shape written as a new one, **for a shape read from a file**: the style it named while it is as it was, one of its own otherwise, and none
    /// for a shape that named none and has nothing for one. Returns the graphic style's name, and the paragraph style's (`None` here: the shape's own `draw:text-style-name` is the
    /// file's, written with the attributes it kept, and the style it names is the text writer's).
    pub(in crate::write) fn graphic_style(
        &mut self,
        (read, shape): (Option<&AsRead>, &Shape),
        ops: Vec<Op>,
        dia: &[(String, String)],
        parent: Option<&str>,
    ) -> Result<Option<String>, WriteError> {
        let held = read.and_then(|r| r.style.as_deref());
        if held.is_none() && ops.is_empty() && dia.is_empty() && parent.is_none() {
            return Ok(None);
        }
        let name = match self.choose_style_name(held, &ops, dia, parent)? {
            style::StyleName::EmptyName => return Ok(Some(String::new())),
            style::StyleName::Continue(name) => name,
        };
        let kept = self.style_remainder(name.as_deref())?;
        let properties = self.shape_style_properties(shape, name.as_deref(), kept.as_deref())?;
        if let Some(held) = self.already_made_style(name.as_deref(), kept.as_deref(), &properties, &ops, dia, parent) {
            return Ok(Some(held));
        }
        let (rest, extra) = style::kept_style_attributes(kept.as_deref(), &ops);
        let write = style::StyleWrite { name, parent, ops: &ops, dia, extra, rest, properties: &properties };
        self.write_graphic_style(write)
    }

    /// Whether a connector modelled from an ODG already centres its text area.
    pub(in crate::write) fn kept_label_is_centered(&mut self, read: &AsRead) -> Result<bool, WriteError> {
        let Some(name) = read.style.as_deref() else { return Ok(false) };
        let Some(kept) = self.remainder_of(name)? else { return Ok(false) };
        self.work.charge_steps(kept.attrs.len())?;
        Ok(kept.attrs.iter().any(|(ns, local, value)| *ns == Ns::Draw && local == "textarea-horizontal-align" && value == "center"))
    }

    /// The automatic paragraph style a shape of a file names for its text by `draw:text-style-name`, which is written among the attributes it kept (the model writer does not make a name of its
    /// own for it), is **noted** here and written once at the end of the part by [`Editor::put_held_paragraphs`], empty: the shapes that name it share it, and what the style says
    /// beyond its name is the text writer's, which has written it by then when a paragraph of the file named it.
    pub(in crate::write) fn text_style_element(&mut self) -> Result<(), WriteError> {
        let Some(name) = self.kept.attrs.iter().find(|(n, _, _)| n == "draw:text-style-name").map(|(_, v, _)| v.clone()) else { return Ok(()) };
        self.work.charge_steps(1)?;
        let book = self.book.as_mut().ok_or(WriteError::Mismatch("a new shape without the styles of the part"))?;
        book.held_paragraphs.insert(name);
        Ok(())
    }

    /// Writes the paragraph styles the shapes' `draw:text-style-name` names that no style of the text writer stands for (see [`Editor::text_style_element`]): each once, empty, in the order of
    /// their names. A name the text writer made a style under is left to it.
    pub(crate) fn put_held_paragraphs(&mut self) -> Result<(), WriteError> {
        let names: Vec<String> = match self.book.as_mut() {
            Some(book) => std::mem::take(&mut book.held_paragraphs).into_iter().collect(),
            None => return Ok(()),
        };
        for name in names {
            if self.work.text_names_written.contains(&(false, name.clone())) {
                continue;
            }
            self.work.charge_steps(1)?;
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

    /// The start tag's first attributes of a shape: its style, its text style (a new shape's; the shape of a file keeps its own among the attributes it kept), its layer, its place in
    /// the page's order, its name and its ids, in the order the writer always wrote them.
    pub(in crate::write) fn head_attrs(&self, attrs: HeadAttrs<'_>) -> String {
        let HeadAttrs { n, pfx, styles: (graphic, paragraph, layer), z, id, wrote } = attrs;
        let mut tag = String::new();
        if let Some(graphic) = graphic {
            tag.push_str(&pfx.attr(Ns::Draw, "style-name", graphic));
        }
        if let Some(paragraph) = paragraph {
            tag.push_str(&pfx.attr(Ns::Draw, "text-style-name", paragraph));
        }
        if let Some(layer) = layer {
            tag.push_str(&pfx.attr(Ns::Draw, "layer", layer));
        }
        if let Some(z) = z {
            tag.push_str(&pfx.attr(Ns::Draw, "z-index", &z.to_string()));
            wrote.push((Ns::Draw, "z-index"));
        }
        if let Some(name) = n.shape.name_u.as_deref() {
            tag.push_str(&pfx.attr(Ns::Draw, "name", name));
        }
        if let Some(id) = id {
            if !self.legacy {
                tag.push_str(&format!(" xml:id=\"{id}\""));
            }
            tag.push_str(&pfx.attr(Ns::Draw, "id", id));
        }
        tag
    }

    /// What a new shape of the model path held when it was read, how many names and values of it the writer does not write (the note counts them), and the kind it is written as: a shape whose
    /// outline is its own element's, and as it was read, is written as that element ([`Kind::Plain`]).
    pub(in crate::write) fn as_read_kind(&mut self, n: &NewShape, kind: Kind) -> Result<(Option<AsRead>, usize, Kind), WriteError> {
        // Counted before anything is made, **by what is walked and cloned**: each held value, each of its attributes and kept nodes, the attributes and the children of the elements it keeps,
        // and each unit are a step (a shape with one held value of 100,000 attributes is 100,000 steps).
        // **A shape that holds the element of a callout, a dimension line or a 3-D scene is read in a save into the file as well**: a copy of one is written as that element again.
        let reads = self.work.model_path || writes_kept_markup(&n.shape);
        if reads && let Some(slot) = n.shape.ext.get() {
            self.work.charge_steps(walked(&slot.odf))?;
        }
        let (read, refused) = match (reads && n.shape.children.is_empty()).then(|| AsRead::of(&n.shape)) {
            Some(Ok(read)) => (Some(read), 0),
            Some(Err(NotRead::Refused(count))) => (None, count),
            _ => (None, 0),
        };
        let refused = if self.work.model_path { refused } else { 0 };
        // An object is written as its own element while its element says what the drawing holds ([`objects::object_fits`]), and as the stand-in a copy always wrote otherwise, which reads
        // nothing of the file.
        let (read, kind) = match read {
            Some(found) if found.object.is_some() && crate::write::elements::shapes::objects::object_fits(&found, n) => (Some(found), Kind::Object),
            Some(found) if found.object.is_some() => (None, kind),
            other => (other, kind),
        };
        let kind = match (&read, kind) {
            (Some(r), Kind::Custom) if self.writes_plain(r, n, &n.shape.sheet) => Kind::Plain,
            (_, kind) => kind,
        };
        // A save into the file reads nothing of the file for a shape it writes as a stand-in: it writes it as it always did.
        let read = if !self.work.model_path && !matches!(kind, Kind::Object | Kind::Plain) { None } else { read };
        Ok((read, refused, kind))
    }

    /// Whether the shape is written as the plain element it was read from: the outline is as it was read, and the frame is one the element says.
    pub(super) fn writes_plain(&self, read: &AsRead, n: &NewShape, sheet: &Sheet) -> bool {
        if !read.plain || !read.outline_holds || !PLAIN.contains(&read.element.as_str()) {
            return false;
        }
        let Some(pose) = own::pose_2d(sheet, &n.outer) else { return false };
        let Ok((angle, flip)) = turn_and_flips(sheet, &pose, n.outer_turn) else { return false };
        // A flip is the frame's own only when the file's transform flipped it and still does (the held frame is judged with it); a shape flipped since is written as a custom shape.
        let flipped_as_read = read.frame2d.as_deref().and_then(held_frame).is_some_and(|f| f.flipped);
        if (flip.0 || (flip.1 && !flipped_as_read)) && !text_box_keeps_element(read) {
            return false;
        }
        let by_centre = matches!(read.element.as_str(), "circle" | "ellipse") && read.centre.is_some();
        if by_centre && (angle != 0.0 || flip.1) {
            return false;
        }
        match read.element.as_str() {
            "polygon" | "polyline" => read.view_box.is_some() || !read.unread_outline.is_empty(),
            "path" => read.path.is_some(),
            _ => true,
        }
    }

    /// A plain shape written as the element it was read from (see the module documentation): `draw:rect`, `draw:ellipse`, `draw:circle`, `draw:regular-polygon`, `draw:polygon`,
    /// `draw:polyline`, `draw:path`, or a `draw:frame` that shows a text box.
    pub(in crate::write) fn plain_text(
        &mut self,
        n: &NewShape,
        diff: &PageDiff,
        pfx: &Pfx,
        (id, z): (Option<&str>, Option<i64>),
        tc: &TierCtx<'_>,
        read: &AsRead,
    ) -> Result<Element, WriteError> {
        let sheet = &*n.shape.sheet;
        let input = plain::PlainInput { n, diff, pfx, id, z, read, sheet };
        let frame = self.plain_shape_pose(&input)?;
        let built = self.plain_shape_head(&input, tc, &frame)?;
        self.plain_shape_element(&input, &frame, built)
    }

    /// The centre form of a circle or an ellipse: `svg:cx` and `svg:cy` and the radius or radii, as written while the shape is as it was read, and from the cells in the unit of `svg:cx`
    /// otherwise.
    fn centre_attrs(&mut self, read: &AsRead, held: &[(String, String)], sheet: &Sheet, pose: &Pose, pfx: &Pfx) -> Result<String, WriteError> {
        let (w, h) = pose.size;
        let (cx, cy) = (pose.centre.0, self.height - pose.centre.1);
        let read_at = (inches(held, "svg:cx"), inches(held, "svg:cy"));
        let radii = match (inches(held, "svg:r"), inches(held, "svg:rx"), inches(held, "svg:ry")) {
            (Some(r), _, _) => Some((r, r)),
            (None, Some(a), Some(b)) => Some((a, b)),
            _ => None,
        };
        if let ((Some(x), Some(y)), Some((rx, ry))) = (read_at, radii)
            && same(x, cx)
            && same(y, cy)
            && same(2.0 * rx, w)
            && same(2.0 * ry, h)
        {
            return self.held_text(pfx, held, &mut Vec::new());
        }
        let unit = unit_of_suffix(text_of(held, "svg:cx").map_or("", |t| t.get(t.len().saturating_sub(2)..).unwrap_or(""))).unwrap_or(self.unit);
        let _ = (read, sheet);
        let mut text = String::new();
        let mut put = |local: &str, value: f64| -> Result<(), WriteError> {
            text.push_str(&pfx.attr(Ns::Svg, local, &length_text(value, unit).ok_or(WriteError::Unsupported("a length too large to write"))?));
            Ok(())
        };
        put("cx", cx)?;
        put("cy", cy)?;
        if held.iter().any(|(k, _)| k == "svg:r") {
            if !same(w, h) {
                return Err(WriteError::Unsupported("a circle given by its centre resized to another height than width"));
            }
            put("r", w / 2.0)?;
        } else {
            put("rx", w / 2.0)?;
            put("ry", h / 2.0)?;
        }
        Ok(text)
    }
}

/// The local name of a name as written.
fn local(name: &str) -> &str {
    name.rsplit_once(':').map_or(name, |(_, l)| l)
}

/// The namespace of an attribute name the writer writes under its own prefix, and its local name: only the prefixes of ODF's own namespaces, and only a qualified name of XML Namespaces
/// (a name with a quote, a space or a `>` in it is none: it would write markup of its own). A name with any other prefix is none.
pub(in crate::write) fn attr_ns(name: &str) -> Option<(Ns, &str)> {
    if !crate::write::markup::kept::is_qname(name) {
        return None;
    }
    let (prefix, local) = name.split_once(':')?;
    let ns = match prefix {
        "draw" => Ns::Draw,
        "svg" => Ns::Svg,
        "fo" => Ns::Fo,
        "style" => Ns::Style,
        "text" => Ns::Text,
        _ => return None,
    };
    Some((ns, local))
}

/// The properties holder the shape's cells can describe. A foreign element with the same local name stays whole.
fn style_holder<'a>(element: &'a RawElement, bound: [&Bindings; 2], work: &mut crate::write::WriteWork) -> Result<Option<&'a str>, WriteError> {
    let (prefix, local) = element.name.split_once(':').unwrap_or(("", &element.name));
    if !matches!(local, "graphic-properties" | "paragraph-properties" | "text-properties") {
        return Ok(None);
    }
    work.charge_steps(element.attrs.len())?;
    let uri = own_binding(&element.attrs, prefix).or_else(|| bound.iter().find_map(|scope| scope.get(prefix).map(String::as_str)));
    Ok((uri == Some(crate::write::markup::scan::STYLE_URI)).then_some(local))
}

/// Whether `shape` holds the element of a callout, a dimension line or a 3-D scene among its held values: a look at its held values, which makes no record of them.
pub(crate) fn holds_object_element(shape: &Shape) -> bool {
    let Some(data) = shape.ext.get() else { return false };
    data.odf.held.iter().any(|h| {
        h.group == HeldGroup::Geometry
            && h.attrs.is_empty()
            && h.stamp.is_some()
            && h.kept.iter().any(|p| matches!(&p.node, RawNode::Element(e) if ObjectKind::of(local(&e.name)).is_some()))
    })
}

/// Whether `shape` holds the element of a text frame that holds more than its text box (an image map, a contour): a save into the file writes a duplicate of one as its frame again, with what it
/// kept, as it writes a callout, a dimension line and a scene.
pub(crate) fn holds_mapped_frame(shape: &Shape) -> bool {
    let Some(data) = shape.ext.get() else { return false };
    let frame = data.odf.held.iter().any(|h| {
        h.group == HeldGroup::Geometry
            && h.attrs.is_empty()
            && h.stamp.is_some()
            && h.kept.iter().any(|p| matches!(&p.node, RawNode::Element(e) if local(&e.name) == "frame"))
    });
    frame
        && data.odf.kept.kept.iter().any(
            |p| matches!(&p.node, RawNode::Element(e) if !matches!(local(&e.name), "event-listeners" | "glue-point" | "title" | "desc" | "text-box")),
        )
}

/// Whether `shape` keeps markup of its file that a save into the file writes again with it: the element of an object, or a text frame's image map or contour.
pub(crate) fn writes_kept_markup(shape: &Shape) -> bool {
    holds_object_element(shape) || holds_mapped_frame(shape)
}

/// Whether a text box is written as its own `draw:frame`, unflipped, with its flips in DiaCraft's data (the bullet on objects written again, item 2): it holds more than its
/// text box, and the frame the file had is not one its transform flips.
pub(in crate::write) fn text_box_keeps_element(read: &AsRead) -> bool {
    read.element == "frame" && read.more_than_text && !read.frame2d.as_deref().and_then(held_frame).is_some_and(|f| f.flipped)
}

/// Whether `shape` is a form control: it keeps the `draw:control` attribute that names its control, which no other shape keeps.
pub(in crate::write) fn is_form_control(shape: &Shape) -> bool {
    shape.ext.get().is_some_and(|data| data.odf.kept.raw.get("draw:control").is_some())
}

/// The names of the automatic graphic styles the shapes of the model hold, for the names a new style takes to avoid: a shape that must have a style of its own while another shape holds
/// the name it would be given is given another. Walks the pages' shapes and the members of groups with a stack of its own, a step for each shape.
pub(crate) fn held_graphic_names(doc: &Document, work: &mut crate::write::WriteWork) -> Result<Vec<(Fam, String)>, WriteError> {
    let mut names: HashSet<String> = HashSet::new();
    let mut out: Vec<(Fam, String)> = Vec::new();
    for page in doc.pages.iter() {
        let mut stack: Vec<&diacraft_doc::Shape> = page.shapes.iter().map(|s| &**s).collect();
        while let Some(shape) = stack.pop() {
            work.charge_steps(1)?;
            if let Some(odf) = shape.ext.get().map(|d| &d.odf) {
                if let Some(name) = odf.style_name.as_deref()
                    && names.insert(name.to_owned())
                {
                    out.push((Fam::Graphic, name.to_owned()));
                }
                if let Some(name) = odf.kept.raw.get("draw:text-style-name")
                    && names.insert(name.to_owned())
                {
                    out.push((Fam::Paragraph, name.to_owned()));
                }
            }
            stack.extend(shape.children.iter().map(|c| &**c));
        }
    }
    Ok(out)
}

/// The inches of the attribute `name` among `held`, when it is there and reads as a length.
fn inches(held: &[(String, String)], name: &str) -> Option<f64> {
    held.iter().find(|(k, _)| k == name).and_then(|(_, v)| length(v)).map(|l| l.inches)
}

fn text_of<'a>(held: &'a [(String, String)], name: &str) -> Option<&'a str> {
    held.iter().find(|(k, _)| k == name).map(|(_, v)| v.as_str())
}

/// **The turn and the flips the reader gave the shape when it read its file**, from what the file said: the turn of its `draw:transform` (none when it had none), whether that
/// transform flips the frame, and the mirrors of its geometry (`mirrors`: `draw:mirror-horizontal`, `draw:mirror-vertical`, `(false, false)` for a shape that has none). Each of them is the
/// reader's (`custom_geometry`, `turn_beside_mirrors`): `Angle` is the transform's turn, and minus it beside exactly one mirror; `FlipX` is the horizontal mirror, and `FlipY` the vertical one
/// unless the transform flips the frame as well, which the two undo.
///
/// The place of a glue point a `draw:glue-point` element gave was worked out in that turn and those flips (LibreOffice places such an element in the page's axes): an element is still the
/// row it made only while the shape has them.
pub(in crate::write) fn place_as_read(read: &AsRead, mirrors: (bool, bool)) -> (f64, (bool, bool)) {
    let frame = read.frame2d.as_deref().and_then(held_frame);
    let (turn, flipped) = frame.map_or((0.0, false), |f| (f.angle, f.flipped));
    (turn_beside_mirrors(turn, mirrors.0, mirrors.1), (mirrors.0, mirrors.1 != flipped))
}

/// The size (inches) of the frame a shape was read with, when its element had a transform: the one held value that says it.
pub(in crate::write) fn size_as_read(read: &AsRead) -> Option<(f64, f64)> {
    read.frame2d.as_deref().and_then(held_frame).map(|f| f.size)
}

/// The frame a held `Frame2d` value gives, as the reader reads it.
fn held_frame(held: &[(String, String)]) -> Option<crate::read::FrameRead> {
    let get = |name: &str| inches(held, name).unwrap_or(0.0);
    frame_read(get("svg:x"), get("svg:y"), get("svg:width"), get("svg:height"), text_of(held, "draw:transform"))
}

/// What reading a shape's held values walks and clones, in steps (see [`Editor::as_read_kind`]): the units, and for each held value one, its attributes, its kept nodes and the attributes and the
/// children of each element it keeps.
fn walked(odf: &diacraft_doc::OdfShape) -> usize {
    let mut steps = 1usize.saturating_add(odf.units.len());
    for h in &odf.held {
        steps = steps.saturating_add(1).saturating_add(h.attrs.len()).saturating_add(h.kept.len());
        for placed in h.kept.iter() {
            if let RawNode::Element(el) = &placed.node {
                steps = steps.saturating_add(el.attrs.len()).saturating_add(el.children.len());
            }
        }
    }
    steps
}

/// Whether a picture's entry name, as the file named it, is one a package of ours may be written with: a relative name of the entries the reader finds a picture by, with no `.` or `..`
/// segment and no character a name cannot hold, and none of the entries the writer makes itself, nor the name a flat drawing's inline picture has (it is no entry's).
pub(crate) fn entry_name_ok(name: &str) -> bool {
    // A picture read from a flat drawing is named by no entry (`office:binary-data`): it is written under a name of the writer's own.
    !name.is_empty()
        && name != crate::package::picturetype::INLINE_PART
        && name.len() <= 1024
        && !name.starts_with('/')
        && !name.contains('\\')
        && !name.chars().any(char::is_control)
        && name.split('/').all(|segment| !segment.is_empty() && segment != "." && segment != "..")
        && !matches!(name, "mimetype" | "content.xml" | "styles.xml" | "meta.xml" | "settings.xml")
        && !name.starts_with("META-INF/")
        && !name.starts_with("DiaCraft/")
}

/// The attributes the `draw:image` of a picture of a file had (its link type, its MIME type), as written, for the element written back: those under the `xlink` prefix as they are (the
/// element declares it), and those of ODF's drawing namespace under the writer's own prefix; any other prefix has no place and is left out.
///
/// **A name that is no qualified name, or a value with a character XML does not allow, is left out and counted** (the second of the pair): the name is written into the element's own tag, and
/// a name with a quote, a space or a `>` in it would put markup of its own there.
pub(in crate::write) fn image_attrs(shape: &Shape, pfx: &Pfx) -> (String, usize) {
    let Some(foreign) = shape.foreign.as_deref() else { return (String::new(), 0) };
    let Some(held) = foreign.ext.get() else { return (String::new(), 0) };
    let mut text = String::new();
    let mut left = 0usize;
    for (name, value) in held.odf.raw.iter() {
        if !crate::write::markup::kept::is_qname(name) || has_bad_char(value) {
            left += 1;
            continue;
        }
        if let Some(local) = name.strip_prefix("xlink:") {
            if local != "href" {
                text.push_str(&format!(" xlink:{local}=\"{}\"", crate::write::splice::escape_value(value, b'"')));
            }
        } else if let Some((Ns::Draw, local)) = attr_ns(name) {
            text.push_str(&pfx.attr(Ns::Draw, local, value));
        } else {
            left += 1;
        }
    }
    (text, left)
}

/// Whether the `draw:type` a connector was read with (`None`: none was written) says what the route cells now say, `ShapeRouteStyle` and `ConLineRouteExt`: the reader's own map of the
/// type to the two cells (`read::connectors::route_cells`).
pub(crate) fn type_agrees(held: Option<&str>, (style, ext): (Option<f64>, Option<f64>)) -> bool {
    let (want_style, want_ext) = route_of_type(held);
    (style == Some(want_style) && ext == Some(want_ext)) || (held.is_none() && style.is_none() && ext.is_none())
}

/// The cells `ShapeRouteStyle` and `ConLineRouteExt` the reader makes of the `draw:type` of a connector (`None`: it wrote none): `standard` and any type the standard does not define give
/// (1, 1), `line` and `lines` (2, 1) and `curve` (1, 2), as `read::connectors::route_cells` does.
pub(crate) fn route_of_type(draw_type: Option<&str>) -> (f64, f64) {
    match draw_type {
        None | Some("standard") => (1.0, 1.0),
        Some("line" | "lines") => (2.0, 1.0),
        Some("curve") => (1.0, 2.0),
        Some(_) => (1.0, 1.0),
    }
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/write/model/shapes_as_read/tests.rs"]
mod tests;
