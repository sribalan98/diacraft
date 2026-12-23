//! Taking out of a copy that crosses to another drawing what names a place in the package of the drawing it came from: an attribute of the
//! relationships namespace, a `ForeignData`'s relationship, and the data of a format's own that names styles and parts of that package. The copy keeps its
//! cells, text, data, pictures and the rest of what it holds.

use std::sync::Arc;

use diacraft_doc::{
    Cell, CellExtra, Ext, ForeignData, Held, HeldGroup, MAX_SHAPE_DEPTH, Master, OdfShape, Passthrough, RawAttrs, RawNode, Shape, ShapeList, Sheet,
    Text, TextPart,
};

use crate::draw::pictures::foreign_type_of;
use crate::draw::{Problem, remap};
use crate::stencil::refs;

/// The attributes a shape of a page keeps as text that win over its model's fields on a write: the copy has `ID`s and masters of its own, and `UniqueID`,
/// `xml:id` and `draw:id` name one element of a file.
const PAGE_ATTRS: [&str; 6] = ["ID", "Master", "MasterShape", "UniqueID", "xml:id", "draw:id"];

fn without(raw: &RawAttrs, names: &[&str]) -> RawAttrs {
    if raw.iter().all(|(name, _)| !names.contains(&name)) {
        return raw.clone();
    }
    RawAttrs::from_pairs(raw.iter().filter(|(name, _)| !names.contains(name)))
}

/// What a slot keeps for a format, made fit for another drawing: the format's own data (which names styles and parts of the package) goes, and the relationship
/// attributes among what else it keeps.
fn ext<T: Default + Clone + PartialEq>(slot: &mut Ext<T>) {
    if slot.get().is_none() {
        return;
    }
    let data = slot.make_mut();
    data.odf = T::default();
    for (_, kept) in &mut data.vsdx.0 {
        strip(&mut kept.raw, &mut kept.kept);
    }
    strip(&mut data.native.raw, &mut data.native.kept);
    slot.tidy();
}

/// The hyperlinks a shape of an `.odg` stands in, as another drawing can hold them: an address names nothing of the package. Their ids go, each the name of one element of the file, and so does
/// the markup that stood in them beside the shape, which may name the file's styles.
fn hyperlinks(slot: &Ext<OdfShape>) -> Vec<Held> {
    let held = slot.get().into_iter().flat_map(|data| data.odf.held.iter());
    let mut links: Vec<Held> = held.filter(|held| held.group == HeldGroup::Link).cloned().collect();
    for link in &mut links {
        link.attrs = diacraft_doc::without_element_ids(&link.attrs);
        link.kept = Passthrough::new();
    }
    links
}

/// Takes the relationship attributes out of the attributes and the kept nodes of one element.
fn strip(raw: &mut RawAttrs, kept: &mut Passthrough) {
    if raw.is_empty() && kept.is_empty() {
        return;
    }
    if let Some((attrs, nodes)) = refs::without_relationships(raw, kept) {
        *raw = attrs;
        *kept = nodes;
    }
}

/// Whether anything of a cell may name the package.
fn cell_keeps(cell: &Cell) -> bool {
    !cell.raw.is_empty() || cell.extra.as_ref().is_some_and(|extra| !extra.passthrough.is_empty() || extra.ext.get().is_some())
}

fn cell(held: &Cell) -> Cell {
    let mut out = held.clone();
    let mut nodes = out.extra.as_ref().map(|extra| extra.passthrough.clone()).unwrap_or_default();
    strip(&mut out.raw, &mut nodes);
    if let Some(extra) = &out.extra {
        let mut next = CellExtra::clone(extra);
        next.passthrough = nodes;
        ext(&mut next.ext);
        out.extra = (next != CellExtra::default()).then(|| Arc::new(next));
    }
    out
}

/// A sheet with nothing in it that names the package of its drawing; the very sheet when it holds no kept data at all.
pub(super) fn sheet(held: &Arc<Sheet>) -> Result<Arc<Sheet>, Problem> {
    let cells: Vec<_> = remap::cells(held).into_iter().filter(|(_, c)| cell_keeps(c)).map(|(addr, c)| (addr, cell(c))).collect();
    let plain = held.raw.is_empty()
        && held.passthrough.is_empty()
        && held.ext.get().is_none()
        && held.sections.iter().all(|s| {
            s.raw.is_empty()
                && s.passthrough.is_empty()
                && s.ext.get().is_none()
                && s.rows.iter().all(|r| r.raw.is_empty() && r.passthrough.is_empty() && r.ext.get().is_none())
        });
    if plain && cells.is_empty() {
        return Ok(Arc::clone(held));
    }
    let mut out = Sheet::clone(held);
    strip(&mut out.raw, &mut out.passthrough);
    ext(&mut out.ext);
    for section in &mut out.sections {
        let section = Arc::make_mut(section);
        strip(&mut section.raw, &mut section.passthrough);
        ext(&mut section.ext);
        for row in section.rows.iter_mut() {
            if row.raw.is_empty() && row.passthrough.is_empty() && row.ext.get().is_none() {
                continue;
            }
            let row = Arc::make_mut(row);
            strip(&mut row.raw, &mut row.passthrough);
            ext(&mut row.ext);
        }
    }
    for (addr, made) in cells {
        // The cell is there: it was found by its address.
        out.set_cell(&addr, made)?;
    }
    Ok(Arc::new(out))
}

/// The text of a shape with nothing in it that names the package: the kept nodes among its parts, an `.odg`'s own among them, and its format's data.
fn text(held: &Arc<Text>) -> Arc<Text> {
    let kept = held.parts.iter().any(|part| matches!(part, TextPart::Raw(_) | TextPart::OdfRaw(_) | TextPart::NativeRaw(_)));
    if !kept && held.ext.get().is_none() {
        return Arc::clone(held);
    }
    let mut out = Text::clone(held);
    ext(&mut out.ext);
    if kept {
        out.parts = out
            .parts
            .into_iter()
            .filter_map(|part| match part {
                TextPart::Raw(node) => clean_node(node).map(TextPart::Raw),
                TextPart::NativeRaw(node) => clean_node(*node).map(|node| TextPart::NativeRaw(Box::new(node))),
                TextPart::OdfRaw(_) => None,
                other => Some(other),
            })
            .collect();
    }
    Arc::new(out)
}

/// A kept node without its relationship attributes; `None` for one that is taken out whole.
fn clean_node(node: RawNode) -> Option<RawNode> {
    let mut nodes = Passthrough::new();
    nodes.push(0, node.clone());
    match refs::without_relationships(&RawAttrs::new(), &nodes) {
        Some((_, made)) => made.iter().next().map(|placed| placed.node.clone()),
        None => Some(node),
    }
}

/// The `ForeignData` of a shape as another drawing can hold it: its picture, and no relationship. An embedded object keeps the picture it shows and becomes that
/// picture; one with none cannot cross.
fn foreign(held: &Arc<ForeignData>, shape: u32) -> Result<Arc<ForeignData>, Problem> {
    let object = matches!(held.attr("ForeignType"), Some("Object" | "Ink"));
    if held.picture.is_none() && (held.rel_id.is_some() || object) {
        return Err(Problem::failed(format!(
            "shape {shape} holds an embedded object or a picture that only its drawing's file keeps, which cannot be carried to another drawing"
        )));
    }
    let mut out = ForeignData::clone(held);
    out.rel_id = None;
    strip(&mut out.attrs, &mut out.passthrough);
    if object && let Some(media) = &out.picture {
        out.attrs = RawAttrs::from_pairs([("ForeignType", foreign_type_of(media))]);
        out.passthrough = Passthrough::new();
    }
    out.ext = Ext::default();
    Ok(Arc::new(out))
}

/// A shape of the page, with everything inside it, as another drawing can hold it.
pub(super) fn page_shape(held: &Shape, depth: usize) -> Result<Arc<Shape>, Problem> {
    shape(held, depth, &PAGE_ATTRS)
}

fn shape(held: &Shape, depth: usize, attrs: &[&str]) -> Result<Arc<Shape>, Problem> {
    if depth >= MAX_SHAPE_DEPTH {
        return Err(Problem::failed("shapes are nested too deeply"));
    }
    let mut out = Shape::clone(held);
    out.sheet = sheet(&held.sheet)?;
    out.raw = without(&held.raw, attrs);
    strip(&mut out.raw, &mut out.passthrough);
    out.set_rel_source(None);
    let links = hyperlinks(&held.ext);
    ext(&mut out.ext);
    if !links.is_empty() {
        out.ext.make_mut().odf.held = links;
    }
    out.text = held.text.as_ref().map(text);
    out.foreign = held.foreign.as_ref().map(|f| foreign(f, held.id)).transpose()?;
    if !held.children.is_empty() {
        let members = held.children.iter().map(|m| shape(m, depth + 1, attrs)).collect::<Result<Vec<_>, _>>()?;
        out.children = ShapeList::from_vec(members);
    }
    Ok(Arc::new(out))
}

/// A master as another drawing can hold it: it names no part of its package (`refs::leave_package_for_another`), and neither do its shapes.
pub(super) fn master(held: &Master) -> Result<Master, Problem> {
    let mut out = held.clone();
    refs::leave_package_for_another(&mut out);
    out.sheet = sheet(&held.sheet)?;
    strip(&mut out.raw, &mut out.passthrough);
    let shapes = held.shapes.iter().map(|s| shape(s, 1, &[])).collect::<Result<Vec<_>, _>>()?;
    out.shapes = ShapeList::from_vec(shapes);
    Ok(out)
}
