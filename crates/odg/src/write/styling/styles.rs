//! The automatic styles of a save: a restyle writes into the shape's own automatic style, **cloning it first when other elements use it**, makes a
//! new one when the shape names a common style or none, takes out the styles no element names after the save, and renames nothing.
//!
//! What names a style is found by one pass of the part ([`style_book::count_refs`]). A clone goes after the original under the next free name
//! ([`Names`]); a new style sets only the edited properties and goes at the end of `office:automatic-styles`. An orphan is a style that something
//! named before the save and nothing names after it; a style nothing named in the file as it was is the file's own and is not touched.
//!
//! **Cost**: the references are found in one pass and kept sorted, a delete takes the references inside the unit it removes by two searches, a clone
//! costs the style's own bytes, and the orphans are found in one walk of the styles: linear in the part, counted ([`WriteWork`]).
mod ctx;
mod kept_attr;
mod kept_rest;
mod merged;
mod names;
mod restyle;
mod style_book;

use diacraft_container::Work;
use diacraft_container::xml_scan::{AttrSpan, TagKind, scan_tags, tag_attributes};

use super::stylemap::{GRAPHIC, Op, StyleEdit, Val, ops_for};
use crate::limits::Limits;
use crate::read::values::names::Ns;
use crate::write::elements::frame::Editor;
use crate::write::markup::emit::Pfx;
use crate::write::markup::scan::{Fam, ScanShape, StyleDef};
use crate::write::splice::attrs::TagEdit;
use crate::write::{WriteError, WriteWork};
use crate::write::{elements, splice, splice::Splicer};
pub(crate) use ctx::Ctx;
pub(crate) use kept_attr::KeptAttr;
pub(crate) use kept_rest::{KeptProperties, KeptRest, ReadAttribute, SaidElement};
pub(crate) use names::Names;
pub(crate) use style_book::{KeptAttrs, Said, StyleBook};

/// A new style the save made, for the check of the bytes made: its name, its family and the attributes written on it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Written {
    pub name: String,
    pub family: Fam,
    pub attrs: Vec<(Ns, &'static str)>,
    /// The properties element the attributes are on: 0 graphic, 1 paragraph, 2 text.
    pub prop: usize,
}

/// What the extension attributes of an automatic style hold: the pairs as the file has them, what they say, and the items the decode of them took.
pub(crate) struct HeldDia {
    pub pairs: Vec<(String, String)>,
    pub tier2: crate::ext::payload::Tier2,
    pub items: u64,
}

/// What a new graphic style takes of the one the file held: the attributes of its graphic properties that no cell writes, the rest of what it kept, and the text of its paragraph and text
/// properties as written for the shape.
pub(crate) type KeptParts<'a> = (&'a [(Ns, &'a str, &'a str)], Option<&'a KeptRest>, &'a str);

/// What an edit gives a shape's style to carry: the attributes of the extension, and what they say (which the check of the bytes made reads the file back against).
type MergedDia = (Vec<(String, String)>, crate::ext::payload::Tier2);

impl Editor<'_, '_> {
    pub(crate) fn ctx(&mut self) -> Ctx<'_> {
        Ctx { scopes: &mut self.scopes, work: &mut *self.work, limits: self.limits, unit: self.unit }
    }

    fn book_mut(&mut self) -> Result<&mut StyleBook, WriteError> {
        self.book.as_mut().ok_or(WriteError::Mismatch("a restyle without the styles of the part"))
    }

    fn def_of(&self, i: usize) -> Result<StyleDef, WriteError> {
        self.book.as_ref().and_then(|b| b.defs.get(i)).cloned().ok_or(WriteError::Mismatch("a style that is not in the part"))
    }

    /// Whether the shape's own automatic graphic style states `style:mirror`.
    pub(crate) fn own_style_mirrors(&mut self, shape: &ScanShape) -> Result<bool, WriteError> {
        let tag = TagEdit::new(self.bytes, shape.open, shape.scope, self.work)?;
        let name = tag.find(&mut self.scopes, Ns::Draw, "style-name", self.work).map(|at| tag.text(at));
        let held = name.as_deref().and_then(|n| self.book.as_ref().and_then(|b| b.graphic(n)));
        let Some(i) = held else { return Ok(false) };
        let Some(props) = self.def_of(i)?.props.first().copied().flatten() else { return Ok(false) };
        let style = TagEdit::untracked(self.bytes, props.open, props.scope, self.work)?;
        Ok(style.find(&mut self.scopes, Ns::Style, "mirror", self.work).is_some())
    }

    /// Restyles the shape whose element is `shape` (see the module documentation).
    ///
    /// `grow`: the shape is a custom shape that holds text after a retext, and its style gets `draw:auto-grow-height="false"` when it has none, so
    /// that LibreOffice keeps the frame the model holds and does not fit it to the text (R48 of the shapes document, and the retext row of R9 in the
    /// ownership one). It goes into the style by the same rules as any other attribute: where the shape alone names the style, in the style; in a
    /// copy where others name it too; in a new style on the shape's common style or on none.
    pub(crate) fn restyle(
        &mut self,
        shape: &ScanShape,
        edit: &StyleEdit,
        grow: bool,
        tier2: Option<&elements::own::Tier2Edit>,
        page_at: usize,
        extra: Vec<Op>,
    ) -> Result<Option<std::sync::Arc<crate::ext::payload::Tier2>>, WriteError> {
        restyle::restyle(self, shape, edit, grow, tier2, page_at, extra)
    }

    /// The shadow the style at `held` says once `ops` are written to it, as the cells the reader makes of it.
    fn shadow_after(&mut self, held: Option<usize>, ops: &[Op]) -> Result<diacraft_doc::Sheet, WriteError> {
        let mut said: Vec<Op> = Vec::new();
        if let Some(i) = held {
            let def = self.def_of(i)?;
            if let Some(props) = def.props.first().copied().flatten() {
                let tag = TagEdit::untracked(self.bytes, props.open, props.scope, self.work)?;
                for local in ["shadow", "shadow-color", "shadow-opacity", "shadow-offset-x", "shadow-offset-y"] {
                    if let Some(at) = tag.find(&mut self.scopes, Ns::Draw, local, self.work) {
                        said.push(Op { prop: GRAPHIC, ns: Ns::Draw, local, val: Val::Text(tag.text(at)) });
                    }
                }
            }
        }
        said.extend(ops.iter().filter(|o| o.prop == GRAPHIC).cloned());
        Ok(super::shadow::markup_cells(&said))
    }

    /// The attributes of DiaCraft's extension the writer owns on the properties of the automatic style at `held`, as local names and values.
    fn owned_dia(&mut self, held: Option<usize>) -> Result<Vec<(String, String)>, WriteError> {
        let Some(i) = held else { return Ok(Vec::new()) };
        let def = self.def_of(i)?;
        let Some(props) = def.props.first().copied().flatten() else { return Ok(Vec::new()) };
        let tag = TagEdit::untracked(self.bytes, props.open, props.scope, self.work)?;
        let held = tag.in_namespace(&mut self.scopes, Ns::Diacraft, self.work);
        Ok(held
            .into_iter()
            .filter(|(_, local)| crate::ext::names::owned(local) && local != crate::ext::names::VERSION_ATTR)
            .map(|(at, local)| (local, tag.text(at)))
            .collect())
    }

    /// What the extension attributes of the style at `held` carry, decoded once for the whole save: a style that many shapes name is read from the file and decoded
    /// the first time, and each use of it after that takes a copy. Every use, the first included, is charged what the decode took,
    /// against the one budget of items the save's decodes share ([`WriteWork::charge_tier2`]), and the decode is given what is left of that budget.
    fn held_dia(&mut self, held: Option<usize>) -> Result<std::sync::Arc<HeldDia>, WriteError> {
        if let Some(i) = held
            && let Some(hit) = self.book.as_ref().and_then(|b| b.tier2.get(&i)).map(std::sync::Arc::clone)
        {
            self.work.charge_tier2(hit.items, self.limits)?;
            return Ok(hit);
        }
        let pairs = self.owned_dia(held)?;
        let (tier2, items) = if pairs.is_empty() {
            (crate::ext::payload::Tier2::default(), 0)
        } else {
            self.work.tier2_decodes = self.work.tier2_decodes.saturating_add(1);
            let room = self.work.tier2_room(self.limits);
            crate::ext::payload::decode_free(self.limits, room, &pairs).map_err(WriteError::Original)?
        };
        self.work.charge_tier2(items, self.limits)?;
        let made = std::sync::Arc::new(HeldDia { pairs, tier2, items });
        if let Some(i) = held
            && let Some(book) = self.book.as_mut()
        {
            book.tier2.insert(i, std::sync::Arc::clone(&made));
        }
        Ok(made)
    }

    /// What DiaCraft's extension carries of a shape after an edit, when it is not what the shape's style carries now: the tier 2 the style holds, refreshed from
    /// the model (a carried pose, text, name or link follows the model: a move of a shape whose pin is not its centre, or a retext of a carried text, would
    /// otherwise be read back as it was), with the cells, sections and removals the edit adds. `None` when nothing is to be written.
    ///
    /// The work is linear in what the style, the model and the edit hold: the sections of each are indexed by their keys once and looked up in the index, the
    /// removals are taken out in one pass over a set, and every loop is charged to the save's steps before it runs (a `find` or an `any` in a
    /// loop is a pass for each turn of it, and is not counted).
    fn merged_dia(
        &mut self,
        held: Option<usize>,
        t: &elements::own::Tier2Edit,
        page_at: usize,
        shadow: Option<&diacraft_doc::Sheet>,
    ) -> Result<Option<MergedDia>, WriteError> {
        let Some(was) = merged::before(self, held, t, shadow)? else { return Ok(None) };
        let mut t1 = was.tier2.clone();
        merged::stale(self, &mut t1, t)?;
        merged::follow(self, &mut t1, t, was.pairs.is_empty())?;
        merged::shadow_cells(self, &mut t1, t, shadow)?;
        merged::glue(self, &mut t1, t)?;
        let restated = merged::extrude_and_restamp(self, &mut t1, t, &was, shadow)?;
        merged::fingerprints(self, &mut t1, t, &was, &restated, page_at)?;
        merged::encoded(self, t1, t, &was)
    }

    /// What the save does to the native outline the fingerprints of the outline stand for: nothing, the path of a custom shape (as the plan wrote it), or something whose
    /// output is not known here.
    fn outline_now(t: &elements::own::Tier2Edit) -> crate::ext::tier3::OutlineNow {
        use crate::ext::tier3::OutlineNow;
        match t.outline {
            elements::own::OutlineWrite::No => OutlineNow::File,
            elements::own::OutlineWrite::Path | elements::own::OutlineWrite::Other => OutlineNow::Unknown,
            elements::own::OutlineWrite::Whole(fp) => OutlineNow::Whole(fp),
            // Only a custom shape's path is a part of an outline whose other parts are the file's.
            elements::own::OutlineWrite::Written(path) => {
                if t.natives.as_ref().and_then(|n| n.outline).is_some_and(|o| o.kind == crate::ext::fingerprint::OutlineKind::Custom) {
                    OutlineNow::Path(path)
                } else {
                    OutlineNow::Unknown
                }
            }
        }
    }

    /// The names and widths of the markers of DiaCraft's own that the automatic style at `i` names (`draw:marker-start`, `-end`), written again for the line weight
    /// `edit` sets, for each end whose own cells the edit does not change (those are written by their own ops): the band class, and so the marker, follows the weight.
    fn marker_widths_after_weight(&mut self, i: usize, edit: &StyleEdit) -> Result<Vec<Op>, WriteError> {
        let mut out: Vec<Op> = Vec::new();
        if !edit.changes.iter().any(|(c, _)| *c == "LineWeight") {
            return Ok(out);
        }
        let def = self.def_of(i)?;
        let Some(props) = def.props.first().copied().flatten() else { return Ok(out) };
        let tag = TagEdit::untracked(self.bytes, props.open, props.scope, self.work)?;
        let line = |name: &str| edit.line.iter().find(|(n, _)| *n == name).map(|(_, v)| *v);
        for (arrow, size, marker, width) in
            [("BeginArrow", "BeginArrowSize", "marker-start", "marker-start-width"), ("EndArrow", "EndArrowSize", "marker-end", "marker-end-width")]
        {
            if edit.changes.iter().any(|(c, _)| *c == arrow || *c == size) {
                continue;
            }
            let Some(at) = tag.find(&mut self.scopes, Ns::Draw, marker, self.work) else { continue };
            let Some(own) = splice::styles::markers::key_of(&tag.text(at)) else { continue };
            // The weight and the size class are asked for only here, where a marker of DiaCraft's own is named: a weight no end can be written on is no fault of a
            // line that has none. A refusal is returned: a marker left with the name and the width of the old weight would read back as another band.
            let weight_pt = splice::styles::markers::weight_pt(line("LineWeight")).map_err(WriteError::Unsupported)?;
            let class = splice::styles::markers::class_of_cell(line(size)).map_err(WriteError::Unsupported)?;
            // The band class changes with the weight, so the marker is named again with its width (the marker is the number and the band class).
            let plan = splice::styles::markers::plan(own.number, class, weight_pt).map_err(WriteError::Unsupported)?;
            out.try_reserve(2).map_err(|_| starved("the markers of a style", out.len()))?;
            out.push(Op { prop: GRAPHIC, ns: Ns::Draw, local: marker, val: Val::Text(plan.key.name()) });
            out.push(Op { prop: GRAPHIC, ns: Ns::Draw, local: width, val: Val::Text(splice::styles::markers::points_text(plan.width)) });
        }
        Ok(out)
    }

    /// The dash of DiaCraft's own that the automatic style at `i` names (`draw:stroke-dash`), named again for the cap `edit` sets: the form of a dash follows the cap, a flat
    /// cap drawing each mark a weight longer and each gap a weight shorter, so a cap that changes beside a dash the edit does not write again renames it. Nothing for an edit that sets the
    /// pattern too (its own ops name the dash), a style that names no dash of DiaCraft's own (another make's lengths are the file's, and the pattern is worked out from them as they are),
    /// and a cap that leaves the form as it was.
    fn dash_after_cap(&mut self, i: usize, edit: &StyleEdit) -> Result<Vec<Op>, WriteError> {
        let mut out: Vec<Op> = Vec::new();
        let sets = |name: &str| edit.changes.iter().any(|(c, _)| *c == name);
        if !sets("LineCap") || sets("LinePattern") {
            return Ok(out);
        }
        let def = self.def_of(i)?;
        let Some(props) = def.props.first().copied().flatten() else { return Ok(out) };
        let tag = TagEdit::untracked(self.bytes, props.open, props.scope, self.work)?;
        let Some(at) = tag.find(&mut self.scopes, Ns::Draw, "stroke-dash", self.work) else { return Ok(out) };
        let Some(own) = super::dash::DashKey::of_name(&tag.text(at)) else { return Ok(out) };
        let now = super::dash::DashKey { flat: edit.cap_is_flat(), ..own };
        if now != own {
            out.try_reserve(1).map_err(|_| starved("the dash of a style", 0))?;
            out.push(Op { prop: GRAPHIC, ns: Ns::Draw, local: "stroke-dash", val: Val::Text(now.name()) });
        }
        Ok(out)
    }

    /// Notes the line ends the `ops` name a marker of DiaCraft's own for: their elements are added to `office:styles` (`markers.rs`).
    pub(crate) fn note_markers(&mut self, ops: &[Op]) {
        for o in ops {
            // The line ends, the gradient and the hatch a fill names, and the dash a line names: each of DiaCraft's own name is added to `office:styles` when the file lacks it.
            if let (
                Ns::Draw,
                "marker-start" | "marker-end" | "fill-gradient-name" | "fill-hatch-name" | "stroke-dash" | "fill-image-name",
                Val::Text(t),
            ) = (o.ns, o.local, &o.val)
                && let Some(def) = splice::styles::markers::Def::of_name(t)
            {
                self.markers.insert(def);
            }
        }
    }

    /// Records a style the save made: what the check of the bytes made looks for.
    fn noted(&mut self, name: &str, attrs: Vec<(Ns, &'static str)>) -> Result<(), WriteError> {
        self.book_mut()?.written.push(Written { name: name.to_owned(), family: Fam::Graphic, attrs, prop: 0 });
        Ok(())
    }

    /// Points the shape at the style `name`: `draw:style-name` in its place, or added.
    fn name_style(&mut self, tag: &mut TagEdit<'_>, at: Option<usize>, name: &str) -> Result<(), WriteError> {
        self.work.charge_attribute(self.limits)?;
        match at {
            Some(at) => tag.set(&mut self.splicer, at, name),
            None => tag.add(&mut self.splicer, &mut self.scopes, self.work, Ns::Draw, "style-name", name),
        }
    }

    /// Makes the parent of the style `def` the one `parent` says (`Some(None)` takes it out): `style:parent-style-name` set, added or removed on its start tag.
    fn set_parent(&mut self, def: &StyleDef, parent: Option<&Option<String>>) -> Result<(), WriteError> {
        let Some(parent) = parent else { return Ok(()) };
        let source = self.bytes;
        let mut tag = TagEdit::untracked(source, def.open, def.scope, self.work)?;
        let mut splicer = std::mem::replace(&mut self.splicer, Splicer::new(&[]));
        let done = self.write_parent(&mut tag, &mut splicer, parent.as_deref());
        self.splicer = splicer;
        done
    }

    /// Writes `style:parent-style-name` on the start tag `tag` as `parent` says: its value set (or left, when it is the same), added, or removed for none.
    fn write_parent(&mut self, tag: &mut TagEdit<'_>, splicer: &mut Splicer<'_>, parent: Option<&str>) -> Result<(), WriteError> {
        let at = tag.find(&mut self.scopes, Ns::Style, "parent-style-name", self.work);
        match (at, parent) {
            (Some(at), Some(name)) => {
                if tag.text(at) != name {
                    self.work.charge_attribute(self.limits)?;
                    tag.set(splicer, at, name)?;
                }
            }
            (Some(at), None) => {
                self.work.charge_attribute(self.limits)?;
                tag.remove(splicer, at)?;
            }
            (None, Some(name)) => {
                self.work.charge_attribute(self.limits)?;
                tag.add(splicer, &mut self.scopes, self.work, Ns::Style, "parent-style-name", name)?;
            }
            (None, None) => {}
        }
        Ok(())
    }

    /// Edits the style `def` where it stands: its graphic properties, or a new element for them when it has none.
    fn edit_in_place(&mut self, def: &StyleDef, ops: &[Op], dia: Option<&[(String, String)]>) -> Result<(), WriteError> {
        let mut wrote = Vec::new();
        let source = self.bytes;
        match def.props.first().copied().flatten() {
            Some(props) => {
                let mut tag = TagEdit::untracked(source, props.open, props.scope, self.work)?;
                let mut ctx = Ctx { scopes: &mut self.scopes, work: &mut *self.work, limits: self.limits, unit: self.unit };
                ctx.write_ops(&mut tag, &mut self.splicer, ops, &mut wrote)?;
                if let Some(attrs) = dia {
                    ctx.write_dia(&mut tag, &mut self.splicer, attrs)?;
                }
            }
            None => {
                let ext = self.extension_attributes(def.scope, dia.unwrap_or(&[]))?;
                let element = self.ctx().props_element(def.scope, ops, &ext, &mut wrote)?;
                if def.empty {
                    // `<style:style .../>`: its last two bytes are `/>`.
                    self.splicer.replace(def.open.1.saturating_sub(2), def.open.1, format!(">{element}</{}>", def.qname));
                } else {
                    self.splicer.insert(def.close_start, element);
                }
            }
        }
        Ok(())
    }

    /// The text of a copy of the style `def` under the name `name`, with `ops` made in its graphic properties.
    fn clone_style(
        &mut self,
        def: &StyleDef,
        name: &str,
        ops: &[Op],
        dia: Option<&[(String, String)]>,
        parent: Option<&Option<String>>,
        wrote: &mut Vec<(Ns, &'static str)>,
    ) -> Result<String, WriteError> {
        let source = self.bytes.get(def.lead..def.end).ok_or(WriteError::Mismatch("a style that is not in the part"))?;
        let shift = |p: (usize, usize)| (p.0.saturating_sub(def.lead), p.1.saturating_sub(def.lead));
        let mut sub = Splicer::new(source);
        let name_at = shift(def.name_value);
        sub.replace(name_at.0, name_at.1, splice::escape_value(name, b'"'));
        if let Some(parent) = parent {
            let mut tag = TagEdit::untracked(source, shift(def.open), def.scope, self.work)?;
            self.write_parent(&mut tag, &mut sub, parent.as_deref())?;
        }
        match def.props.first().copied().flatten() {
            Some(props) => {
                let mut tag = TagEdit::untracked(source, shift(props.open), props.scope, self.work)?;
                self.ctx().write_ops(&mut tag, &mut sub, ops, wrote)?;
                if let Some(attrs) = dia {
                    self.ctx().write_dia(&mut tag, &mut sub, attrs)?;
                }
            }
            None => {
                let ext = self.extension_attributes(def.scope, dia.unwrap_or(&[]))?;
                let element = self.ctx().props_element(def.scope, ops, &ext, wrote)?;
                if def.empty {
                    let open = shift(def.open);
                    sub.replace(open.1.saturating_sub(2), open.1, format!(">{element}</{}>", def.qname));
                } else {
                    sub.insert(def.close_start.saturating_sub(def.lead), element);
                }
            }
        }
        let made = sub.apply(self.work, self.limits)?;
        String::from_utf8(made).map_err(|_| WriteError::Mismatch("a style that is not text"))
    }

    /// Makes `ops` in the properties element of kind `prop` (1 a paragraph's, 2 a text's) of the automatic text or paragraph style `def` **where it stands** (a
    /// style is cloned only when another paragraph or run names it, and no style is renamed), the attributes it writes noted in `wrote`. A style with no such element
    /// is given one holding what `ops` write. Gives whether any edit was made: `ops` that change nothing of the style are none, and no edit is made for them.
    pub(crate) fn edit_text_style_in_place(
        &mut self,
        def: &StyleDef,
        prop: usize,
        ops: &[Op],
        wrote: &mut Vec<(Ns, &'static str)>,
    ) -> Result<bool, WriteError> {
        let before = self.splicer.edits_len();
        let source = self.bytes;
        match def.props.get(prop).copied().flatten() {
            Some(props) => {
                let mut tag = TagEdit::untracked(source, props.open, props.scope, self.work)?;
                let mut ctx = Ctx { scopes: &mut self.scopes, work: &mut *self.work, limits: self.limits, unit: self.unit };
                ctx.write_ops(&mut tag, &mut self.splicer, ops, wrote)?;
            }
            None => {
                let element = if prop == 1 { "paragraph-properties" } else { "text-properties" };
                let pfx = Pfx::of(&mut self.scopes, def.scope, self.work);
                let attrs = self.ctx().attributes(&pfx, ops, wrote)?;
                if !attrs.is_empty() {
                    let element = format!("<{}:{element}{}{attrs}/>", pfx.style, pfx.declare);
                    self.work.charge_copy(element.len(), self.limits)?;
                    if def.empty {
                        self.splicer.replace(def.open.1.saturating_sub(2), def.open.1, format!(">{element}</{}>", def.qname));
                    } else {
                        self.splicer.insert(def.close_start, element);
                    }
                }
            }
        }
        Ok(self.splicer.edits_len() != before)
    }

    /// The items a copy of the style `def` holds: the events of its element (an element, a text, a comment each) and its attributes, counted by one scan of its bytes,
    /// **made once for a style** however many copies are made of it. An upper bound of what the reader counts for it (elements, attributes, texts and the rest, each one).
    pub(crate) fn style_items(&mut self, def: &StyleDef) -> Result<u64, WriteError> {
        if let Some(items) = self.texts.items.get(&def.open.0) {
            return Ok(*items);
        }
        let items = items_in_style(self.bytes, def, self.limits, self.work)?;
        self.texts.items.try_reserve(1).map_err(|_| starved("the styles of a part", self.texts.items.len()))?;
        self.texts.items.insert(def.open.0, items);
        Ok(items)
    }

    /// The text of a copy of the automatic text or paragraph style `def` with `ops` made in its properties element of kind `prop` (1 a paragraph's, 2 a text's) and every
    /// other byte of the style as the file has it: the attributes no cell maps, the elements it holds (a paragraph style's `style:tab-stops`, with their leaders), its
    /// parent and its other attributes (a value no cell maps is kept, and each is kept while its own cells are unchanged; the same rows apply to the styles
    /// of a paragraph and of a run). A style with no such element gets one, holding what `ops` write. The copy still has the name of `def` ([`rename_copy`] gives it
    /// another): `None` when `ops` change nothing, so that no style is made (and no name used) for an edit the style already says.
    pub(crate) fn clone_text_style(
        &mut self,
        def: &StyleDef,
        prop: usize,
        ops: &[Op],
        wrote: &mut Vec<(Ns, &'static str)>,
    ) -> Result<Option<String>, WriteError> {
        let source = self.bytes.get(def.lead..def.end).ok_or(WriteError::Mismatch("a style that is not in the part"))?;
        let shift = |p: (usize, usize)| (p.0.saturating_sub(def.lead), p.1.saturating_sub(def.lead));
        let mut sub = Splicer::new(source);
        match def.props.get(prop).copied().flatten() {
            Some(props) => {
                let mut tag = TagEdit::untracked(source, shift(props.open), props.scope, self.work)?;
                self.ctx().write_ops(&mut tag, &mut sub, ops, wrote)?;
            }
            None => {
                let element = if prop == 1 { "paragraph-properties" } else { "text-properties" };
                let pfx = Pfx::of(&mut self.scopes, def.scope, self.work);
                let attrs = self.ctx().attributes(&pfx, ops, wrote)?;
                // Only what is taken out and is not there writes nothing: no empty element is made for it.
                if !attrs.is_empty() {
                    let element = format!("<{}:{element}{}{attrs}/>", pfx.style, pfx.declare);
                    if def.empty {
                        let open = shift(def.open);
                        sub.replace(open.1.saturating_sub(2), open.1, format!(">{element}</{}>", def.qname));
                    } else {
                        sub.insert(def.close_start.saturating_sub(def.lead), element);
                    }
                }
            }
        }
        let made = sub.apply(self.work, self.limits)?;
        if made == source {
            return Ok(None);
        }
        String::from_utf8(made).map(Some).map_err(|_| WriteError::Mismatch("a style that is not text"))
    }

    /// The text of a new automatic graphic style `name` whose parent is `parent`, setting what `ops` write.
    pub(crate) fn new_style(
        &mut self,
        name: &str,
        parent: Option<&str>,
        ops: &[Op],
        dia: &[(String, String)],
        wrote: &mut Vec<(Ns, &'static str)>,
    ) -> Result<String, WriteError> {
        self.new_style_with(name, parent, ops, (&[], None, ""), dia, wrote)
    }

    /// [`Editor::new_style`] with what the file's style kept that no cell reads, which the model writer takes from the style its shape named (it is the caller that knows the name: a name
    /// is no key to look it up by here, since a clone made for an edited shape may be given the name of a style another shape's remainder was kept under): `extra` is the attributes of
    /// the style's graphic properties in ODF's namespaces (namespace, local name and value, put after what `ops` write and before DiaCraft's own), and `rest` the rest of it:
    /// the style's own attributes, the foreign attributes and the children of its graphic properties, and its other children.
    pub(crate) fn new_style_with(
        &mut self,
        name: &str,
        parent: Option<&str>,
        ops: &[Op],
        (extra, rest, properties): KeptParts<'_>,
        dia: &[(String, String)],
        wrote: &mut Vec<(Ns, &'static str)>,
    ) -> Result<String, WriteError> {
        let scope = self
            .book
            .as_ref()
            .and_then(|b| b.auto.as_ref())
            .map(|a| a.scope)
            .ok_or(WriteError::Unsupported("a part with no office:automatic-styles to put a new style in"))?;
        let pfx = Pfx::of(&mut self.scopes, scope, self.work);
        let escape = |t: &str| splice::escape_value(t, b'"');
        let mut text = format!("<{0}:style {0}:name=\"{1}\" {0}:family=\"graphic\"", pfx.style, escape(name));
        if let Some(parent) = parent {
            text.push_str(&format!(" {}:parent-style-name=\"{}\"", pfx.style, escape(parent)));
        }
        text.push_str(&pfx.declare);
        let inner = pfx.without_declarations();
        // What the style kept beyond its graphic properties' attributes of ODF's namespaces is written where it stood: its own attributes on its start tag, the foreign ones of
        // the graphic properties and its children inside that element, and its other children after it. Charged before it is copied.
        let rest = rest.filter(|r| !r.is_empty());
        if let Some(rest) = rest {
            self.work.charge_copy(rest.bytes(), self.limits)?;
        }
        let (own_declare, own) = self.kept_attributes(rest.map_or(&[][..], |r| &r.own), &inner, ops, "")?;
        text.push_str(&own_declare);
        text.push_str(&own);
        text.push('>');
        let mut attrs = self.ctx().attributes(&inner, ops, wrote)?;
        for (ns, local, value) in extra {
            self.ctx().charge_one()?;
            // The bytes of the value are charged before they are escaped and copied.
            self.work.charge_copy(value.len(), self.limits)?;
            attrs.push_str(&inner.attr(*ns, local, value));
        }
        let (declare, extension) = self.extension_attributes(scope, dia)?;
        let declare = format!("{declare}{}", loext_declaration(ops));
        let (foreign_declare, foreign) = self.kept_attributes(rest.map_or(&[][..], |r| &r.graphic_foreign), &inner, ops, &declare)?;
        let declare = format!("{declare}{foreign_declare}");
        let (children, after) = rest.map_or(("", ""), |r| (r.graphic_children.as_str(), r.after.as_str()));
        self.work.charge_copy(properties.len(), self.limits)?;
        let after = [properties, after].concat();
        // On the model path a style that says nothing has no properties element: an empty one is an element the file the shape was read from did not hold.
        if self.work.model_path && attrs.is_empty() && declare.is_empty() && extension.is_empty() && foreign.is_empty() && children.is_empty() {
            if after.is_empty() {
                text.pop();
                text.push_str("/>");
                return Ok(text);
            }
            text.push_str(&after);
            text.push_str(&format!("</{}:style>", inner.style));
            return Ok(text);
        }
        text.push_str(&format!("<{}:graphic-properties{declare}{attrs}{foreign}{extension}", inner.style));
        if children.is_empty() {
            text.push_str("/>");
        } else {
            text.push_str(&format!(">{children}</{}:graphic-properties>", inner.style));
        }
        text.push_str(&after);
        text.push_str(&format!("</{}:style>", inner.style));
        Ok(text)
    }

    /// The text of the attributes a style kept (`list`) for one of its elements: the declarations they need (each prefix once, none that `taken` declares already), then the attributes, each
    /// of ODF's own under the prefix `pfx` has for it and each of the others under the prefix the file had. An attribute of the extension of LibreOffice that `ops` writes is left out (the
    /// cells' own is the one written). Each is a step and an attribute, charged before it is made.
    fn kept_attributes(&mut self, list: &[KeptAttr], pfx: &Pfx, ops: &[Op], taken: &str) -> Result<(String, String), WriteError> {
        let (mut declare, mut attrs) = (String::new(), String::new());
        for attr in list {
            self.ctx().charge_one()?;
            match attr {
                KeptAttr::Odf(ns, local, value) => {
                    self.work.charge_attribute(self.limits)?;
                    attrs.push_str(&pfx.attr(*ns, local, value));
                }
                KeptAttr::Foreign { prefix, uri, local, value } => {
                    if uri == super::fx::LOEXT_URI && ops.iter().any(|o| o.ns == Ns::Other && o.local == local.as_str()) {
                        continue;
                    }
                    self.work.charge_attribute(self.limits)?;
                    let binding = format!(" xmlns:{prefix}=\"{}\"", splice::escape_value(uri, b'"'));
                    if !prefix.is_empty() && !taken.contains(&binding) && !declare.contains(&binding) {
                        declare.push_str(&binding);
                    }
                    let qname = if prefix.is_empty() { local.clone() } else { format!("{prefix}:{local}") };
                    attrs.push_str(&format!(" {qname}=\"{}\"", splice::escape_value(value, b'"')));
                }
            }
        }
        Ok((declare, attrs))
    }

    /// The attributes of DiaCraft's extension that `dia` (local names and values, the owned ones) makes on a new graphic properties element put where
    /// `scope`'s namespaces are in force: `diacraft:version="1"` and each of them under the prefix the place binds to the extension, or one declared
    /// on the element for it. Nothing for no attributes (a style with no tier 2 holds none of the extension's, not even the version).
    pub(crate) fn extension_attributes(&mut self, scope: u32, dia: &[(String, String)]) -> Result<(String, String), WriteError> {
        if dia.is_empty() {
            return Ok((String::new(), String::new()));
        }
        let (prefix, declare) = match self.scopes.prefix_for(scope, crate::write::markup::scan::DIACRAFT_URI, self.work) {
            Some(p) => (p, String::new()),
            None => {
                let fresh = self.scopes.fresh_prefix(crate::ext::names::PREFIX, self.work);
                let declare = format!(" xmlns:{fresh}=\"{}\"", crate::write::markup::scan::DIACRAFT_URI);
                (fresh, declare)
            }
        };
        let mut text = String::new();
        let mut one = |local: &str, value: &str, ctx: &mut Ctx<'_>| -> Result<(), WriteError> {
            ctx.charge_one()?;
            text.push_str(&format!(" {prefix}:{local}=\"{}\"", splice::escape_value(value, b'"')));
            Ok(())
        };
        let mut ctx = self.ctx();
        one("version", crate::ext::names::VERSION, &mut ctx)?;
        for (local, value) in dia {
            one(local, value, &mut ctx)?;
        }
        Ok((declare, text))
    }

    /// Puts the text of a new style at the end of `office:automatic-styles`.
    pub(crate) fn put_style(&mut self, text: String) -> Result<(), WriteError> {
        let auto = self
            .book
            .as_ref()
            .and_then(|b| b.auto.clone())
            .ok_or(WriteError::Unsupported("a part with no office:automatic-styles to put a new style in"))?;
        if auto.made {
            // The part has no `office:automatic-styles`: the element is made before `office:body` with the styles put in it in the order they are made
            // (edits at one place keep the order they were made in), and closed by `finish_styles` after the last.
            let book = self.book.as_mut().ok_or(WriteError::Mismatch("a new style without the styles of the part"))?;
            if !std::mem::replace(&mut book.opened, true) {
                self.splicer.insert(auto.close_start, format!("<{}>", auto.qname));
            }
            self.splicer.insert(auto.close_start, text);
        } else if auto.empty {
            // The element is written empty (`<office:automatic-styles/>`): its `/>` becomes `>` once, however many styles are put in, and they follow it, at the end
            // of the tag, in the order they were made (a replacement of the two bytes for each style was one edit of the same bytes for each).
            // `finish_styles` closes it after the last.
            let book = self.book.as_mut().ok_or(WriteError::Mismatch("a new style without the styles of the part"))?;
            let end = auto.open.1;
            if !std::mem::replace(&mut book.opened, true) {
                // (The `/` and what stands between it and the `>`: `<q />` and `<q  />` are the same element, and the replaced bytes are those of the tag's last
                // slash alone, from the character before the `>`.)
                self.splicer.replace(end.saturating_sub(2), end, ">".to_owned());
            }
            self.splicer.insert(end, text);
        } else {
            self.splicer.insert(auto.close_start, text);
        }
        Ok(())
    }

    /// Closes the `office:automatic-styles` element a save made for a part that had none (or opened from an empty one), after the last style put in it.
    pub(crate) fn finish_styles(&mut self) {
        let Some(auto) = self.book.as_ref().filter(|b| b.opened).and_then(|b| b.auto.clone()) else { return };
        // (An element written empty has no closing tag to stand before: its `close_start` is the end of its opening tag, where the styles end: `scan.rs`.)
        self.splicer.insert(auto.close_start, format!("</{}>", auto.qname));
    }

    /// Takes out the styles that something named before the save and nothing names now, and then those that only they named: a style
    /// named by nothing but the parent attribute of one that goes (a parent of a style taken out, and its parent in turn) is an orphan of an orphan
    /// and goes too. The styles go by a queue, each once, and each reference inside a style taken out is looked at once and
    /// charged, so the work is the styles and the references and never a walk of all the styles for each one taken out.
    pub(crate) fn remove_orphans(&mut self) -> Result<(), WriteError> {
        let Some(book) = self.book.as_mut() else { return Ok(()) };
        let mut queue = book.orphans();
        let mut units: Vec<(usize, usize)> = Vec::new();
        while let Some(i) = queue.pop() {
            if book.removed.get(i).copied().unwrap_or(true) {
                continue;
            }
            book.mark_removed(i);
            let Some(def) = book.defs.get(i) else { continue };
            let (lead, end) = (def.lead, def.end);
            units.try_reserve(1).map_err(|_| starved("the styles taken out", units.len()))?;
            units.push((lead, end));
            let next = book.unit_removed_orphans(lead, end, self.work)?;
            queue.try_reserve(next.len()).map_err(|_| starved("the styles taken out", queue.len()))?;
            queue.extend(next);
        }
        for (lead, end) in units {
            self.splicer.remove(lead, end);
        }
        Ok(())
    }
}

/// A name split into what comes before its trailing digits and the number they make, when it ends in digits that fit.
fn split_number(name: &str) -> Option<(&str, u64)> {
    let digits = name.bytes().rev().take_while(u8::is_ascii_digit).count();
    let at = name.len().checked_sub(digits).filter(|_| digits > 0 && digits <= 18)?;
    Some((name.get(..at)?, name.get(at..)?.parse().ok()?))
}

fn starved(what: &'static str, held: usize) -> WriteError {
    WriteError::Limit { what, max: held as u64 }
}

/// The declaration of LibreOffice's extension on the element that holds an attribute of it (`Ns::Other` in `ops`: `fx::shadow_blur_op`), or none.
fn loext_declaration(ops: &[Op]) -> String {
    if ops.iter().any(|o| o.ns == Ns::Other && o.val != Val::Remove) { format!(" xmlns:loext=\"{}\"", super::fx::LOEXT_URI) } else { String::new() }
}

/// The attributes of a restyle as `Op`s, by the properties element they go on: the edit's cells in the table's order.
fn ops_of(edit: &StyleEdit) -> Result<Vec<Op>, WriteError> {
    let mut ops = Vec::new();
    for (cell, value) in &edit.changes {
        ops.extend(ops_for(cell, value.as_ref(), edit).map_err(WriteError::Unsupported)?);
    }
    // The display form of the fill, after the cells' own attributes: what it writes for an attribute takes the place of theirs.
    let said = edit.fx_ops();
    ops.retain(|o| !said.iter().any(|s| s.prop == o.prop && s.ns == o.ns && s.local == o.local));
    ops.extend(said);
    Ok(ops)
}

/// XML items charged for each byte-preserving copy of an automatic style.
pub(crate) fn items_in_style(part: &[u8], def: &StyleDef, limits: &Limits, work: &mut WriteWork) -> Result<u64, WriteError> {
    let bytes = part.get(def.open.0..def.end).ok_or(WriteError::Mismatch("a style that is not in the part"))?;
    work.charge_scan(bytes.len(), limits)?;
    let (mut container, mut attributes) = (Work::default(), 0u64);
    let mut spans: Vec<AttrSpan> = Vec::new();
    let scanned = scan_tags(bytes, &limits.container.xml, &mut container, |tag| -> Result<(), WriteError> {
        if tag.kind == TagKind::Close {
            return Ok(());
        }
        spans.clear();
        tag_attributes(bytes, tag.start, tag.end, &mut spans).ok_or(WriteError::Mismatch("a style tag the writer cannot read"))?;
        attributes = attributes.saturating_add(spans.len() as u64);
        Ok(())
    });
    match scanned {
        Ok(()) => {}
        Err(diacraft_container::xml_scan::ScanError::Visit(e)) => return Err(e),
        Err(diacraft_container::xml_scan::ScanError::Xml(_)) => return Err(WriteError::Mismatch("a style the writer cannot scan")),
    }
    work.package.xml_events = work.package.xml_events.saturating_add(container.xml_events);
    Ok(container.xml_events.saturating_add(attributes))
}

/// The copy of the style `def` that [`Editor::clone_text_style`] made, under the name `name`: the value of `style:name` is replaced. The edits of the copy are all
/// after the start tag, in the properties, so the place of the name in the copy is its place in the style.
pub(crate) fn rename_copy(copy: &str, source: &[u8], def: &StyleDef, name: &str) -> Result<String, WriteError> {
    let (from, to) = (def.name_value.0.saturating_sub(def.lead), def.name_value.1.saturating_sub(def.lead));
    let same_start = |t: usize| copy.as_bytes().get(..t) == source.get(..t);
    match (copy.get(..from), copy.get(to..)) {
        (Some(head), Some(tail)) if same_start(to) => Ok(format!("{head}{}{tail}", splice::escape_value(name, b'"'))),
        _ => Err(WriteError::Mismatch("a style copy that is not the style up to its name")),
    }
}

/// Makes what a style carries follow the model: a cell, a section or a text the model holds is the model's, and one it lacks is said to be gone. The sections of
/// the model are indexed by their keys once (the first of a key winning, as a search for it would), so that none is searched for among the others.
fn follow_model(t1: &mut crate::ext::payload::Tier2, m: &diacraft_doc::Shape) {
    use crate::ext::names::Gone;
    use std::collections::BTreeMap;
    use std::sync::Arc;
    let names: Vec<diacraft_doc::CellName> = t1.cells.keys().cloned().collect();
    for name in names {
        match m.sheet.cells.get(&name) {
            Some(c) => {
                t1.cells.insert(name, c.clone());
            }
            None => {
                t1.cells.remove(&name);
                t1.gone.push(Gone::Cell(name.as_str().to_owned()));
            }
        }
    }
    // A style cell the model holds as its own is not gone: a cell the file said the shape inherits, which a person has set since, is the shape's.
    t1.gone.retain(|g| {
        let Gone::Cell(name) = g else { return true };
        let own = m.sheet.cells.get(name.as_str()).is_some_and(|c| c.formula != diacraft_doc::FormulaSlot::Inherit);
        !own || super::stylemap::static_cell(name).is_none()
    });
    let mut in_model: BTreeMap<(&str, Option<u32>), &Arc<diacraft_doc::Section>> = BTreeMap::new();
    for s in &m.sheet.sections {
        in_model.entry((s.name.as_str(), s.ix)).or_insert(s);
    }
    let mut sections: Vec<Arc<diacraft_doc::Section>> = Vec::new();
    for held in std::mem::take(&mut t1.sections) {
        match in_model.get(&(held.name.as_str(), held.ix)) {
            Some(now) => sections.push(Arc::clone(now)),
            None => t1.gone.push(Gone::Section(diacraft_doc::SectionKey { name: held.name.clone(), ix: held.ix })),
        }
    }
    t1.sections = sections;
    // **An outline section the model holds is none of what is gone** (a save that wrote the outline as more subpaths than sections took the rest out, and the model may hold a section of such a
    // number since): left, a read would take the model's own section out.
    let carried: std::collections::BTreeSet<Option<u32>> = t1.sections.iter().filter(|s| s.name.as_str() == "Geometry").map(|s| s.ix).collect();
    t1.gone.retain(
        |g| !matches!(g, Gone::Section(k) if k.name.as_str() == "Geometry" && !carried.contains(&k.ix) && in_model.contains_key(&("Geometry", k.ix))),
    );
    if t1.text.is_some() {
        match &m.text {
            Some(text) => t1.text = Some((**text).clone()),
            None => {
                t1.text = None;
                t1.gone.push(Gone::Text);
            }
        }
    } else if let Some(text) = m.text.as_ref().filter(|text| shows_nothing(text) && (m.master.is_some() || m.master_shape.is_some())) {
        // A shape of a master whose text was taken away holds a text of its own with nothing in it, which says that its master's plays no part. The markup says no text, which reads
        // back as none, and a shape with a master that holds none shows the master's: the text is carried as the model writer carries it (`ext::native::tier2_with`), and is no longer said to be gone.
        t1.text = Some((**text).clone());
        t1.gone.retain(|g| *g != Gone::Text);
    }
}

/// Whether a text has nothing in it to show: no character, no field and no markup kept whole (its markers say how the next characters are formatted, and show nothing).
fn shows_nothing(text: &diacraft_doc::Text) -> bool {
    text.parts.iter().all(|part| match part {
        diacraft_doc::TextPart::Chars(s) => s.is_empty(),
        diacraft_doc::TextPart::Cp(_) | diacraft_doc::TextPart::Pp(_) | diacraft_doc::TextPart::Tp(_) => true,
        _ => false,
    })
}

/// Adds what an edit carries to what a style carries: the cells put and the removals that name them taken out in one pass, then the cells it removes; the
/// sections it puts, each over the one of its key or last (by an index of the keys that follows the list as it grows), and those it removes.
fn add_edit(t1: &mut crate::ext::payload::Tier2, d: &elements::own::Tier2Delta) {
    use crate::ext::names::Gone;
    use std::collections::{BTreeMap, BTreeSet};
    use std::sync::Arc;
    let added: BTreeSet<&str> = d.cells.keys().map(diacraft_doc::CellName::as_str).collect();
    for (name, cell) in &d.cells {
        t1.cells.insert(name.clone(), cell.clone());
    }
    t1.gone.retain(|g| !matches!(g, Gone::Cell(n) if added.contains(n.as_str())));
    for name in &d.removed_cells {
        t1.cells.remove(name.as_str());
        t1.gone.push(Gone::Cell(name.clone()));
    }
    let mut index: BTreeMap<(String, Option<u32>), usize> = BTreeMap::new();
    for (at, s) in t1.sections.iter().enumerate() {
        index.entry((s.name.as_str().to_owned(), s.ix)).or_insert(at);
    }
    for section in &d.sections {
        let key = (section.name.as_str().to_owned(), section.ix);
        match index.get(&key).copied() {
            Some(at) => {
                if let Some(slot) = t1.sections.get_mut(at) {
                    *slot = Arc::clone(section);
                }
            }
            None => {
                index.insert(key, t1.sections.len());
                t1.sections.push(Arc::clone(section));
            }
        }
    }
    let put: BTreeSet<(&str, Option<u32>)> = d.sections.iter().map(|s| (s.name.as_str(), s.ix)).collect();
    t1.gone.retain(|g| !matches!(g, Gone::Section(k) if put.contains(&(k.name.as_str(), k.ix))));
    let taken: BTreeSet<(&str, Option<u32>)> = d.removed_sections.iter().map(|k| (k.name.as_str(), k.ix)).collect();
    t1.sections.retain(|s| !taken.contains(&(s.name.as_str(), s.ix)));
    for key in &d.removed_sections {
        t1.gone.push(Gone::Section(key.clone()));
    }
}

/// The shape's `ID` goes with its tier 2 as soon as that holds anything beside it; a style that has an `ID` keeps it, and a tier 2 that holds nothing has none.
fn give_id(t1: &mut crate::ext::payload::Tier2, id: u32) {
    if t1.id.is_none() && !t1.holds_nothing_but_id() {
        t1.id = Some(id);
    }
}

/// The names and links to a master a style carries follow the model when the edit changed them or the style carries them.
fn follow_fields(t1: &mut crate::ext::payload::Tier2, m: &diacraft_doc::Shape, fields: bool) {
    use crate::ext::names::Gone;
    let text = |v: &Option<std::sync::Arc<str>>| v.as_ref().map(|v| v.to_string());
    if fields || t1.name.is_some() {
        (t1.name, t1.gone) = names_of(text(&m.name), std::mem::take(&mut t1.gone), Gone::Name);
    }
    if fields || t1.name_u.is_some() {
        (t1.name_u, t1.gone) = names_of(text(&m.name_u), std::mem::take(&mut t1.gone), Gone::NameU);
    }
    if fields || t1.master.is_some() {
        t1.master = m.master;
    }
    if fields || t1.master_shape.is_some() {
        t1.master_shape = m.master_shape;
    }
}

/// A name the model holds, or the token that says it is gone, put into the list of removals the model has (a name that is there is no longer gone).
fn names_of(
    now: Option<String>,
    mut gone: Vec<crate::ext::names::Gone>,
    token: crate::ext::names::Gone,
) -> (Option<String>, Vec<crate::ext::names::Gone>) {
    gone.retain(|g| *g != token);
    if now.is_none() {
        gone.push(token);
    }
    (now, gone)
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/odg/src/write/styling/styles/tests.rs"]
mod tests;
