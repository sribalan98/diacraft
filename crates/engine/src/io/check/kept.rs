//! What a format keeps beside the cells (attributes and elements nothing reads, held values, the VSDX elements a slot had no place for): whether it all came back.
//!
//! **The direction is one way.** The check asks whether what the drawing held is in the file read back, and never whether the file holds more: a format may add what it needs (an automatic style
//! name, a stamp, an attribute a reader sets), and adding is no loss. Stamps and automatic style names are the writers' own bookkeeping and are not compared.
//!
//! **Every scan is charged first** (the [`Meter`]): a list matched against another costs `len * len` steps, taken before the first comparison, and a comparison past its budget answers "kept"
//! (it found no difference) and leaves the walk to stop with [`super::meter::Stop`]. The usual case, the file's list the drawing's in the same order, is linear.

use diacraft_doc::{Held, HeldGroup, Kept, Passthrough, RawAttrs, RawElement, RawNode, Sheet, VsdxRest};

use super::class::Class;
use super::meter::Meter;

/// Whether every attribute of `before` is in `after`, with the same value.
pub(crate) fn attrs_kept(before: &RawAttrs, after: &RawAttrs, meter: &Meter) -> bool {
    if before.is_empty() {
        return true;
    }
    if !meter.charge(before.len().saturating_mul(after.len().max(1))) {
        return true;
    }
    before.iter().all(|(name, value)| after.get(name) == Some(value))
}

/// [`attrs_kept`] that does not ask for the attributes `skip` names: the names of automatic styles, which a splice writes anew for a shape it rewrites and which are the writer's own bookkeeping.
pub(crate) fn attrs_kept_except(before: &RawAttrs, after: &RawAttrs, meter: &Meter, skip: fn(&str) -> bool) -> bool {
    if before.is_empty() {
        return true;
    }
    if !meter.charge(before.len().saturating_mul(after.len().max(1))) {
        return true;
    }
    before.iter().all(|(name, value)| {
        let name: &str = name;
        skip(name) || after.get(name) == Some(value)
    })
}

/// Whether every node of `before` is in `after`: the same node, in any place (the place is the writer's to choose).
pub(crate) fn nodes_kept(before: &Passthrough, after: &Passthrough, meter: &Meter) -> bool {
    if before.is_empty() {
        return true;
    }
    // The usual case, in linear time: the nodes of the drawing are the file's in the same order, with any between them.
    if !meter.charge(before.len().saturating_add(after.len())) {
        return true;
    }
    let mut rest = after.iter();
    if before.iter().all(|wanted| rest.any(|have| have.node == wanted.node)) {
        return true;
    }
    // Nodes the file put in another order: matched one by one, and paid for first, the cost being the product of the two lengths.
    if !meter.charge(before.len().saturating_mul(after.len())) {
        return true;
    }
    let mut used = vec![false; after.len()];
    before.iter().all(|wanted| {
        let found = after.iter().enumerate().find(|(at, have)| used.get(*at) == Some(&false) && have.node == wanted.node);
        match found {
            Some((at, _)) => {
                if let Some(slot) = used.get_mut(at) {
                    *slot = true;
                }
                true
            }
            None => false,
        }
    })
}

/// Whether what `before` kept is all in `after`.
pub(crate) fn kept_kept(before: &Kept, after: &Kept, meter: &Meter) -> bool {
    attrs_kept(&before.raw, &after.raw, meter) && nodes_kept(&before.kept, &after.kept, meter)
}

/// [`kept_kept`] that does not ask for the attributes `skip` names ([`attrs_kept_except`]).
pub(crate) fn kept_kept_except(before: &Kept, after: &Kept, meter: &Meter, skip: fn(&str) -> bool) -> bool {
    attrs_kept_except(&before.raw, &after.raw, meter, skip) && nodes_kept(&before.kept, &after.kept, meter)
}

/// Whether the VSDX elements an object had no slot for are all in `after`, each as it was.
pub(crate) fn rest_kept(before: &VsdxRest, after: &VsdxRest, meter: &Meter) -> bool {
    if before.0.is_empty() || !meter.charge(before.0.len().saturating_mul(after.0.len().max(1))) {
        return true;
    }
    before.0.iter().all(|(key, kept)| after.0.iter().any(|(other, found)| other == key && kept_kept(kept, found, meter)))
}

/// The class a held value is told in when it does not come back.
pub(crate) fn held_class(held: &Held) -> Class {
    match held.group {
        HeldGroup::Fill => {
            let gradient = held.attrs.iter().any(|(name, value)| name == "draw:fill-gradient-name" || (name == "draw:fill" && value == "gradient"));
            if gradient { Class::Gradients } else { Class::StyleContent }
        }
        HeldGroup::LineEnds => Class::LineEnds,
        HeldGroup::Line | HeldGroup::Shadow => Class::StyleContent,
        HeldGroup::Text => Class::TextFormatting,
        HeldGroup::Frame | HeldGroup::Geometry => Class::Geometry,
        HeldGroup::Glue => Class::Connections,
    }
}

/// The classes of the held values of `before` that are not in `after`: a value is in when `after` holds one of its group with the same attributes and the same kept children (the stamp is
/// the reader's bookkeeping), each of `after`'s answering one of `before`'s only once. As a set of class bits.
pub(crate) fn held_lost(before: &[Held], after: &[Held], meter: &Meter) -> u32 {
    held_lost_with_outline(before, after, meter, || false)
}

/// Whether a held value only spells what the cells say: the frame as the file wrote it (a transform, a circle by its centre, the ends of a segment), the element a plain
/// outline was, and its view box and path data. A writer that writes the shape from its cells writes these in another form, and the cells themselves are compared. **Nothing else is one**: a
/// layer, a corner radius, an arc's angles and an object's element are asked for as ever.
pub(crate) fn spells_the_cells(held: &Held) -> bool {
    let only = |names: &[&str]| !held.attrs.is_empty() && held.attrs.iter().all(|(name, _)| names.contains(&name));
    match held.group {
        HeldGroup::Frame => only(&[
            "svg:x",
            "svg:y",
            "svg:width",
            "svg:height",
            "draw:transform",
            "svg:cx",
            "svg:cy",
            "svg:r",
            "svg:rx",
            "svg:ry",
            "svg:x1",
            "svg:y1",
            "svg:x2",
            "svg:y2",
        ]),
        // The reader's record of the element of a plain shape has a stamp and no attributes of its own.
        HeldGroup::Geometry if held.attrs.is_empty() => held.stamp.is_some() && held.kept.iter().all(|placed| {
            matches!(&placed.node, RawNode::Element(el) if matches!(
                el.name.as_ref(),
                "draw:rect" | "draw:ellipse" | "draw:circle" | "draw:regular-polygon" | "draw:polygon" | "draw:polyline" | "draw:path" | "draw:frame"
            ))
        }),
        HeldGroup::Geometry => only(&["svg:viewBox", "svg:d"]),
        _ => false,
    }
}

/// `kept` without the `draw:glue-point` elements that made a row of `sheet`'s `Connection` section (the element held beside the row has the same attributes): the row is compared, and the
/// writer writes the element again for the pose the shape has. An element that made no row stays. A list the meter has no room to walk is given back whole.
pub(crate) fn without_row_glue_points(kept: &Kept, sheet: &Sheet, meter: &Meter) -> Kept {
    let rows: Vec<&RawAttrs> = sheet
        .sections
        .iter()
        .filter(|s| s.name.as_str() == "Connection")
        .flat_map(|s| s.rows.iter())
        .filter_map(|row| row.ext.get()?.odf.held.as_ref().filter(|held| held.group == HeldGroup::Glue).map(|held| &held.attrs))
        .collect();
    if rows.is_empty() || !meter.charge(rows.len().saturating_mul(kept.kept.len().max(1))) {
        return kept.clone();
    }
    let made_a_row = |node: &RawNode| matches!(node, RawNode::Element(el) if el.name.as_ref() == "draw:glue-point" && rows.iter().any(|attrs| **attrs == el.attrs));
    Kept { raw: kept.raw.clone(), kept: Passthrough::from_nodes(kept.kept.iter().filter(|placed| !made_a_row(&placed.node)).cloned().collect()) }
}

/// `kept` with a custom shape's geometry element holding none of what a flip writes of it, its mirrors and the turn of its text: `FlipX`, `FlipY` and `TxtAngle` say them, and are compared.
pub(crate) fn without_flip_attributes(kept: &Kept, meter: &Meter) -> Kept {
    const FLIP: [&str; 3] = ["draw:mirror-horizontal", "draw:mirror-vertical", "draw:text-rotate-angle"];
    let geometry = |node: &RawNode| matches!(node, RawNode::Element(el) if el.name.as_ref() == "draw:enhanced-geometry" && FLIP.iter().any(|name| el.attrs.get(name).is_some()));
    if !meter.charge(kept.kept.len()) || !kept.kept.iter().any(|placed| geometry(&placed.node)) {
        return kept.clone();
    }
    let nodes = kept
        .kept
        .iter()
        .map(|placed| {
            let mut placed = placed.clone();
            if geometry(&placed.node)
                && let RawNode::Element(el) = &mut placed.node
                && meter.charge(el.attrs.len())
            {
                el.attrs = RawAttrs::from_pairs(el.attrs.iter().filter(|(name, _)| !FLIP.contains(name)));
            }
            placed
        })
        .collect();
    Kept { raw: kept.raw.clone(), kept: Passthrough::from_nodes(nodes) }
}

/// `kept` with a custom shape's geometry element holding none of the attributes an extrusion's cells make, nor the declaration of their second namespace: the effect cells say them, and
/// are compared.
pub(crate) fn without_extrusion_attributes(kept: &Kept, meter: &Meter) -> Kept {
    let made = |name: &str| diacraft_odg::write::is_extrusion_attribute(name) || name == "xmlns:dr3d";
    let geometry = |node: &RawNode| matches!(node, RawNode::Element(el) if el.name.as_ref() == "draw:enhanced-geometry" && el.attrs.iter().any(|(name, _)| made(name)));
    if !meter.charge(kept.kept.len()) || !kept.kept.iter().any(|placed| geometry(&placed.node)) {
        return kept.clone();
    }
    let nodes = kept
        .kept
        .iter()
        .map(|placed| {
            let mut placed = placed.clone();
            if geometry(&placed.node)
                && let RawNode::Element(el) = &mut placed.node
                && meter.charge(el.attrs.len())
            {
                el.attrs = RawAttrs::from_pairs(el.attrs.iter().filter(|(name, _)| !made(name)));
            }
            placed
        })
        .collect();
    Kept { raw: kept.raw.clone(), kept: Passthrough::from_nodes(nodes) }
}

/// A plain rectangle or ellipse can come back as a custom shape. Its reader records the new element name in this held value.
/// Match just that record, including its optional empty paragraph, once the file's actual mirrored path has answered for the outline.
pub(crate) fn held_lost_with_outline(before: &[Held], after: &[Held], meter: &Meter, outline_matches: impl FnOnce() -> bool) -> u32 {
    if before.is_empty() || !meter.charge(before.len().saturating_mul(after.len().max(1))) {
        return 0;
    }
    let mut used = vec![false; after.len()];
    let outline_matches = std::cell::LazyCell::new(outline_matches);
    let mut lost = 0;
    for wanted in before {
        // The turn and the flips the reader gave an object say what was read: a flip given since is the drawing's, and the copy reads back with it.
        if diacraft_odg::write::is_object_pose(wanted) {
            continue;
        }
        let found = after.iter().enumerate().find(|(at, have)| {
            used.get(*at) == Some(&false)
                && have.group == wanted.group
                && have.attrs == wanted.attrs
                && (have.kept == wanted.kept || (plain_to_custom(wanted, have) && *outline_matches))
        });
        match found {
            Some((at, _)) => {
                if let Some(slot) = used.get_mut(at) {
                    *slot = true;
                }
            }
            None => lost |= held_class(wanted).bit(),
        }
    }
    lost
}

/// The reader's element record has no attributes of its own. Keep comparing arc angles, corner radii, other held values and unknown content literally.
fn plain_to_custom(before: &Held, after: &Held) -> bool {
    fn element(h: &Held) -> Option<&RawElement> {
        let [placed] = h.kept.shared_list()?.as_slice() else { return None };
        let RawNode::Element(el) = &placed.node else { return None };
        (placed.after == 0 && el.attrs.is_empty()).then_some(el)
    }
    if before.group != HeldGroup::Geometry || !before.attrs.is_empty() || before.stamp.is_none() || after.stamp.is_some() {
        return false;
    }
    let (Some(a), Some(b)) = (element(before), element(after)) else { return false };
    matches!(a.name.as_ref(), "draw:rect" | "draw:ellipse") && b.name.as_ref() == "draw:custom-shape" && a.children == b.children
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/io/check/kept/tests.rs"]
mod tests;
