//! The phases of opening one element in the scan.

use diacraft_container::xml_scan::{Tag, tag_attributes};

use crate::read::values::names::Ns;
use crate::write::WriteError;

use super::{Frame, Kind, Role, RootChild, ScanLink, ScanShape, Scanner, keep};

/// The start tag's attributes, parsed into the scanner's spans.
pub(super) fn attributes(sc: &mut Scanner<'_>, tag: &Tag<'_>) -> Result<(), WriteError> {
    sc.spans.clear();
    sc.work.charge_attribute_bytes(tag.end - tag.start)?;
    if tag_attributes(sc.bytes, tag.start, tag.end, &mut sc.spans).is_none() {
        return Err(WriteError::Mismatch("a start tag the scan cannot read the attributes of"));
    }
    Ok(())
}

/// The declarations the element makes, and the ids and marker references a scan for the styles notes.
pub(super) fn declared(sc: &mut Scanner<'_>) -> Result<Vec<String>, WriteError> {
    let declared = sc.declare()?;
    if sc.ask.styles {
        sc.note_ids();
        sc.note_marker_refs();
    }
    Ok(declared)
}

/// A flat drawing: the root is `office:document`, and each of its eight children is noted where it starts (the first of each).
pub(super) fn flat_root(sc: &mut Scanner<'_>, tag: &Tag<'_>, role: Role, (ns, local): (Ns, &str), frame: &Frame) -> Result<(), WriteError> {
    if role == Role::Root {
        sc.scan.flat = (ns, local) == (Ns::Office, "document");
    } else if sc.scan.flat
        && sc.ask.styles
        && tag.depth == 1
        && ns == Ns::Office
        && let Some(child) = crate::package::flat::Child::of(local)
        && sc.scan.children.get(child.rank()).is_some_and(Option::is_none)
    {
        let scope = sc.take_scope()?;
        let held = RootChild { start: tag.start, scope, qname: tag.name.to_owned(), declares: !frame.declared.is_empty() };
        if let Some(slot) = sc.scan.children.get_mut(child.rank()) {
            *slot = Some(held);
        }
    }
    Ok(())
}

/// What the element's role opens.
pub(super) fn open_role(sc: &mut Scanner<'_>, tag: &Tag<'_>, role: Role, parent_def: Option<usize>, frame: &mut Frame) -> Result<(), WriteError> {
    match role {
        Role::Page => sc.open_page(tag, frame)?,
        Role::Root => sc.scan.version = sc.attr(Ns::Office, "version").map(|(_, v)| v),
        Role::Body => sc.open_body(tag, frame)?,
        Role::Drawing => {
            sc.open_holder(frame)?;
            sc.open_drawing()?;
        }
        Role::MasterStyles => {
            sc.open_holder(frame)?;
            if sc.scan.master_styles.is_none() {
                sc.scan.master_styles = Some(sc.held_at(tag)?);
            }
        }
        Role::LayerSet if sc.scan.layer_set.is_none() => sc.scan.layer_set = Some(sc.held_at(tag)?),
        Role::DocLayer => sc.open_doc_layer(tag)?,
        Role::PageLayerSet => {
            if let Some(page) = sc.scan.pages.last_mut()
                && page.layer_sets == 0
            {
                page.layer_sets = 1;
            }
        }
        Role::PageLayer => sc.open_page_layer(tag)?,
        Role::Annotation => sc.open_annotation(tag)?,
        Role::Shape(kind) => shape(sc, tag, kind, frame)?,
        Role::Link => link(sc, tag, frame)?,
        Role::AutoStyles => sc.open_auto(tag)?,
        Role::Common => sc.open_common(tag)?,
        Role::FontFaces => sc.open_fonts(tag)?,
        Role::Marker => sc.open_marker(tag)?,
        Role::CommonStyle => sc.open_common_style(tag)?,
        Role::Face => sc.open_face()?,
        Role::Style => sc.open_style(tag, frame)?,
        Role::Layout => sc.open_layout(tag, frame)?,
        Role::Props(kind) => sc.open_props(tag, kind, parent_def)?,
        _ => {}
    }
    Ok(())
}

/// A shape: it takes the next number of its page, and a group's members are numbered after it.
fn shape(sc: &mut Scanner<'_>, tag: &Tag<'_>, kind: Kind, frame: &mut Frame) -> Result<(), WriteError> {
    let scope = sc.take_scope()?;
    let own = sc.lead_of(tag);
    let page_at = sc.scan.pages.len().saturating_sub(1);
    let Some(page) = sc.scan.pages.last_mut() else { return Ok(()) };
    let link = frame.link;
    let outermost = page.link(link).and_then(|link| page.link(Some(link.outermost)));
    let lead = outermost.map_or(own, |link| link.lead);
    let open = (tag.start, tag.end);
    let shape = ScanShape { kids: (0, 0), kind, open, close_start: tag.end, end: tag.end, lead, link, parent: frame.shape, scope };
    keep(&mut page.shapes, shape, "memory for the shape elements of a part")?;
    frame.shape = u32::try_from(page.shapes.len()).unwrap_or(u32::MAX);
    frame.counting = kind == Kind::Group;
    frame.numbered = Some(page_at);
    if kind != Kind::Group && sc.ask.inside.contains(&(page_at, frame.shape)) {
        sc.inside = Some(((page_at, frame.shape), u32::try_from(sc.scan.kids.len()).unwrap_or(u32::MAX)));
    }
    Ok(())
}

/// A hyperlink: no shape, and what stands in it is numbered as what stands beside it.
fn link(sc: &mut Scanner<'_>, tag: &Tag<'_>, frame: &mut Frame) -> Result<(), WriteError> {
    let scope = sc.take_scope()?;
    let lead = sc.lead_of(tag);
    let outer = frame.link;
    let Some(page) = sc.scan.pages.last_mut() else { return Ok(()) };
    let at = u32::try_from(page.links.len()).unwrap_or(u32::MAX);
    let outermost = page.link(outer).map_or(at, |link| link.outermost);
    keep(
        &mut page.links,
        ScanLink { open: (tag.start, tag.end), end: tag.end, lead, scope, outer, outermost },
        "memory for the hyperlinks of a part",
    )?;
    frame.counting = true;
    frame.link = Some(at);
    Ok(())
}

/// A child of a shape the scan looks inside: its kid is opened.
pub(super) fn inside(sc: &mut Scanner<'_>, tag: &Tag<'_>, role: Role, (ns, local): (Ns, &str), frame: &mut Frame) -> Result<(), WriteError> {
    if sc.inside.is_some() && matches!(role, Role::Other) {
        sc.open_kid(tag, ns, local, frame)?;
    }
    Ok(())
}
