//! What a format keeps beside the cells (attributes and elements nothing reads, held values, the VSDX elements a slot had no place for): whether it all came back.
//!
//! **The direction is one way.** The check asks whether what the drawing held is in the file read back, and never whether the file holds more: a format may add what it needs (an automatic style
//! name, a stamp, an attribute a reader sets), and adding is no loss. Stamps and automatic style names are the writers' own bookkeeping and are not compared.
//!
//! **Every scan is charged first** (the [`Meter`]): a list matched against another costs `len * len` steps, taken before the first comparison, and a comparison past its budget answers "kept"
//! (it found no difference) and leaves the walk to stop with [`super::meter::Stop`]. The usual case, the file's list the drawing's in the same order, is linear.

use std::borrow::Cow;

use diacraft_doc::{
    Held, HeldGroup, Kept, Passthrough, Placed, REL_SOURCE, RawAttrs, RawElement, RawNode, Shape, Sheet, Text, TextPart, VsdxRest, local_name,
};

use super::class::Class;
use super::meter::Meter;

/// Whether two elements hold the same attributes with the same values, in whatever order each writes them.
pub(crate) fn same_attrs(before: &RawAttrs, after: &RawAttrs, meter: &Meter) -> bool {
    before == after || before.len() == after.len() && attrs_kept(before, after, meter)
}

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

/// Whether the VSDX elements an object had no slot for are all in `after`, each as it was. **Where the ids of a copy lead ([`REL_SOURCE`]) is no content**: a VSDX file gives the copy rows of its own,
/// and its shapes need no such word.
pub(crate) fn rest_kept(before: &VsdxRest, after: &VsdxRest, meter: &Meter) -> bool {
    if before.0.is_empty() || !meter.charge(before.0.len().saturating_mul(after.0.len().max(1))) {
        return true;
    }
    before
        .0
        .iter()
        .filter(|(key, _)| **key != *REL_SOURCE)
        .all(|(key, kept)| after.0.iter().any(|(other, found)| other == key && kept_kept(kept, found, meter)))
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
        HeldGroup::Link => Class::Hyperlinks,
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
    let made_a_row = |node: &RawNode| matches!(node, RawNode::Element(el) if el.name.as_ref() == "draw:glue-point" && rows.iter().any(|attrs| same_attrs(attrs, &el.attrs, meter)));
    Kept { raw: kept.raw.clone(), kept: Passthrough::from_nodes(kept.kept.iter().filter(|placed| !made_a_row(&placed.node)).cloned().collect()) }
}

/// `wanted` and `found` without a callout's point where the two say it mirrored, as a save writes it for a flip given since the drawing was read (the bullet on flips,
/// item 6): the pose the reader held says the flips read, and the cells say the flips now. `None` where the point is not mirrored so.
pub(crate) fn without_mirrored_caption_point(wanted: &Kept, found: &Kept, held: &[Held], sheet: &Sheet, meter: &Meter) -> Option<(Kept, Kept)> {
    let pose = held.iter().find(|h| diacraft_odg::write::is_object_pose(h))?;
    if !meter.charge(wanted.raw.len().saturating_add(found.raw.len())) {
        return None;
    }
    let read = |name: &str| pose.attrs.get(name).and_then(|value| value.parse::<f64>().ok());
    let flipped = |name: &str| sheet.cells.get(name).and_then(|cell| cell.value.as_ref()?.number()).is_some_and(|n| n != 0.0);
    let mut mirrored = Vec::new();
    for (point, flip, extent) in [("draw:caption-point-x", "FlipX", "Width"), ("draw:caption-point-y", "FlipY", "Height")] {
        if flipped(flip) == read(flip).is_some_and(|n| n != 0.0) {
            continue;
        }
        if !diacraft_odg::write::is_mirrored_length(wanted.raw.get(point).unwrap_or("0cm"), found.raw.get(point)?, read(extent)?) {
            return None;
        }
        mirrored.push(point);
    }
    if mirrored.is_empty() {
        return None;
    }
    let without =
        |kept: &Kept| Kept { raw: RawAttrs::from_pairs(kept.raw.iter().filter(|(name, _)| !mirrored.contains(name))), kept: kept.kept.clone() };
    Some((without(wanted), without(found)))
}

/// `kept` with each `draw:handle` of a custom shape's geometry stating what ODF 1.4 asks of it beside the older attributes, as a save does: a handle of the older form is
/// the handle that also states the newer one. `None` where no handle lacks it.
pub(crate) fn with_handles_stated(kept: &Kept, meter: &Meter) -> Option<Kept> {
    let handled = |el: &RawElement| el.children.iter().any(|child| matches!(child, RawNode::Element(handle) if handle.name.ends_with(":handle")));
    let geometry = |node: &RawNode| matches!(node, RawNode::Element(el) if el.name.as_ref() == "draw:enhanced-geometry" && handled(el));
    if !meter.charge(kept.kept.len()) || !kept.kept.iter().any(|placed| geometry(&placed.node)) {
        return None;
    }
    let mut changed = false;
    let nodes = kept
        .kept
        .iter()
        .map(|placed| {
            let mut placed = placed.clone();
            if geometry(&placed.node)
                && let RawNode::Element(el) = &mut placed.node
                && meter.charge(el.children.len())
                && let Some(stated) = diacraft_odg::write::handles_of_1_4(el)
            {
                *el = stated;
                changed = true;
            }
            placed
        })
        .collect();
    changed.then(|| Kept { raw: kept.raw.clone(), kept: Passthrough::from_nodes(nodes) })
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

/// `kept` without the empty paragraphs that the words of `shape` stand in place of: a text with no characters is markup an `.odg`'s shape keeps, and once the shape holds words its element holds them and
/// no empty paragraph beside them, which would be one more of the text. What else stands there (a bookmark in such a paragraph, an attribute of the text box) is asked for.
pub(crate) fn without_empty_paragraphs(kept: Kept, shape: &Shape, meter: &Meter) -> Kept {
    if !holds_words(shape, meter) || !kept.kept.iter().any(|placed| says_nothing(&placed.node, meter)) {
        return kept;
    }
    Kept { kept: Passthrough::from_nodes(kept.kept.iter().filter(|placed| !says_nothing(&placed.node, meter)).cloned().collect()), raw: kept.raw }
}

/// Whether `shape` has a text of its own that shows something.
fn holds_words(shape: &Shape, meter: &Meter) -> bool {
    let words = |part: &TextPart| match part {
        TextPart::Chars(chars) => !chars.is_empty(),
        TextPart::Fld { .. } | TextPart::OdfRaw(_) => true,
        _ => false,
    };
    shape.text.as_ref().is_some_and(|text| meter.charge(text.parts.len()) && text.parts.iter().any(words))
}

/// The held values `values` of `shape`, or of the file's shape, without the empty paragraph that the record of its element says stood in it, once `shape` holds words: they stand in its place, as in
/// [`without_empty_paragraphs`]. **Both sides are compared without it**: the element of an `.odg` holds the words, and a VSDX file carries the record as it was.
pub(crate) fn without_bare_paragraph<'a>(values: Cow<'a, [Held]>, shape: &Shape, meter: &Meter) -> Cow<'a, [Held]> {
    let element = |held: &Held| held.group == HeldGroup::Geometry && held.attrs.is_empty() && !held.kept.is_empty();
    if !meter.charge(values.len()) || !values.iter().any(element) || !holds_words(shape, meter) {
        return values;
    }
    let mut values = values.into_owned();
    for held in values.iter_mut().filter(|held| element(held)) {
        let mut nodes: Vec<Placed> = held.kept.iter().cloned().collect();
        for placed in &mut nodes {
            if let RawNode::Element(el) = &mut placed.node {
                el.children.retain(|child| !says_nothing(child, meter));
            }
        }
        held.kept = Passthrough::from_nodes(nodes);
    }
    Cow::Owned(values)
}

/// The formatting of how many paragraphs is asked for of a text that holds that of `held`: no more than the text has paragraphs now, since words typed over the file's may make fewer than it had.
/// A text has a paragraph more than it has line breaks (a carriage return with the line feed after it is one break).
pub(crate) fn paragraphs_asked(held: usize, text: &Text) -> usize {
    let (mut count, mut after_return) = (1usize, false);
    for part in &text.parts {
        let (TextPart::Chars(chars) | TextPart::Fld { text: chars, .. }) = part else { continue };
        for byte in chars.bytes() {
            if byte == b'\r' || (byte == b'\n' && !after_return) {
                count = count.saturating_add(1);
            }
            after_return = byte == b'\r';
        }
    }
    count.min(held)
}

/// Whether `node` is an empty paragraph, a list of such, or a text box that holds nothing else and has no attribute. Each node looked at is a step.
fn says_nothing(node: &RawNode, meter: &Meter) -> bool {
    let RawNode::Element(el) = node else { return false };
    if el.name.as_ref() == "draw:text-box" && !el.attrs.is_empty() {
        return false;
    }
    let mut stack = vec![(node, true)];
    while let Some((node, top)) = stack.pop() {
        if !meter.charge(1) {
            return false;
        }
        match node {
            RawNode::Element(el) => match el.name.as_ref() {
                "text:p" | "text:h" | "text:list" | "text:list-item" | "text:list-header" => {
                    stack.extend(el.children.iter().map(|child| (child, false)))
                }
                "draw:text-box" if top => stack.extend(el.children.iter().map(|child| (child, false))),
                _ => return false,
            },
            RawNode::Text(text) if text.trim().is_empty() => {}
            _ => return false,
        }
    }
    true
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
                && same_attrs(&wanted.attrs, &have.attrs, meter)
                && (have.kept == wanted.kept || (plain_to_custom(wanted, have) && *outline_matches))
        });
        match found {
            Some((at, _)) => {
                if let Some(slot) = used.get_mut(at) {
                    *slot = true;
                }
            }
            // A rounded rectangle flipped is written as a custom shape, whose mirrored path holds its corners.
            None if is_corner_radius_of_a_path(wanted, after) && *outline_matches => {}
            None => lost |= held_class(wanted).bit(),
        }
    }
    lost
}

/// The element the reader recorded a shape was read from, with no attributes of its own.
fn recorded_element(held: &Held) -> Option<&RawElement> {
    let [placed] = held.kept.shared_list()?.as_slice() else { return None };
    let RawNode::Element(el) = &placed.node else { return None };
    (placed.after == 0 && el.attrs.is_empty()).then_some(el)
}

/// Whether `wanted` is the corner radius of a rectangle that the file holds as a custom shape now: the path of the custom shape says the corners.
fn is_corner_radius_of_a_path(wanted: &Held, after: &[Held]) -> bool {
    wanted.group == HeldGroup::Geometry
        && !wanted.attrs.is_empty()
        && wanted.attrs.iter().all(|(name, _)| matches!(name, "draw:corner-radius" | "svg:rx" | "svg:ry"))
        && after
            .iter()
            .any(|have| have.group == HeldGroup::Geometry && recorded_element(have).is_some_and(|el| el.name.as_ref() == "draw:custom-shape"))
}

/// The reader's element record has no attributes of its own. Keep comparing arc angles, corner radii, other held values and unknown content literally.
fn plain_to_custom(before: &Held, after: &Held) -> bool {
    if before.group != HeldGroup::Geometry || !before.attrs.is_empty() || before.stamp.is_none() || after.stamp.is_some() {
        return false;
    }
    let (Some(a), Some(b)) = (recorded_element(before), recorded_element(after)) else { return false };
    matches!(a.name.as_ref(), "draw:rect" | "draw:ellipse") && b.name.as_ref() == "draw:custom-shape" && a.children == b.children
}

/// What `after`, the file's shape, holds of the text box of `before`, a text frame's shape that the model writer wrote as a custom shape (a flip given to it, of its own or of a group round it, or
/// an outline of its own). A custom shape has no text box: the writer carries the box's attributes (a `draw:text-box` element with nothing in it) and the children it has no place for in
/// DiaCraft's data, and the reader puts them on the shape and not on its text. They are given as the text keeps them: those attributes, and each node of the file's shape but the ones the
/// drawing's shape holds itself, each taken once. `None` for any other two shapes.
pub(crate) fn box_on_the_shape(before: &Shape, after: &Shape, meter: &Meter) -> Option<Kept> {
    if !read_from(before, "frame") || !read_from(after, "custom-shape") {
        return None;
    }
    let none = Passthrough::new();
    let own = before.ext.get().map_or(&none, |data| &data.odf.kept.kept);
    let found = &after.ext.get()?.odf.kept.kept;
    if !meter.charge(found.len().saturating_mul(own.len().max(1))) {
        return None;
    }
    let mut used = vec![false; own.len()];
    let mut boxed = Kept::default();
    for placed in found.iter() {
        if let Some((_, slot)) = own.iter().zip(used.iter_mut()).find(|(have, slot)| !**slot && have.node == placed.node) {
            *slot = true;
            continue;
        }
        match &placed.node {
            RawNode::Element(el) if el.name.as_ref() == "draw:text-box" && el.children.is_empty() => {
                for (name, value) in el.attrs.iter() {
                    boxed.raw.push(name, value);
                }
            }
            node => boxed.kept.push(placed.after, node.clone()),
        }
    }
    Some(boxed)
}

/// Whether the record of its element says that `shape` was read from an element of the local name `element`.
fn read_from(shape: &Shape, element: &str) -> bool {
    let Some(data) = shape.ext.get() else { return false };
    let records = data.odf.held.iter().filter(|held| held.group == HeldGroup::Geometry && held.attrs.is_empty());
    records.flat_map(|held| held.kept.iter()).any(|placed| matches!(&placed.node, RawNode::Element(el) if local_name(&el.name) == element))
}

/// `held` with what `moved` holds after it.
pub(crate) fn joined(held: &Kept, moved: &Kept) -> Kept {
    let mut out = held.clone();
    for (name, value) in moved.raw.iter() {
        out.raw.push(name, value);
    }
    for placed in moved.kept.iter() {
        out.kept.push(placed.after, placed.node.clone());
    }
    out
}

/// `kept` without a `draw:text-box` kept whole while the shape had no words, once `shape` holds words and `file`, the file's shape, holds what else the box held: the writer puts the box's
/// attributes and its other children on the box of the words, so that the file's text has them. A box of which the file lacks an attribute or a child is asked for as it was.
pub(crate) fn without_filled_box(kept: Kept, shape: &Shape, file: &Shape, meter: &Meter) -> Kept {
    let is_box = |node: &RawNode| matches!(node, RawNode::Element(el) if el.name.as_ref() == "draw:text-box");
    if !meter.charge(kept.kept.len()) || !kept.kept.iter().any(|placed| is_box(&placed.node)) || !holds_words(shape, meter) {
        return kept;
    }
    let none = Kept::default();
    let text = file.text.as_deref().and_then(|text| text.ext.get()).map_or(&none, |data| &data.odf.kept);
    let children = joined(text, file.ext.get().map_or(&none, |data| &data.odf.kept)).kept;
    let in_the_file = |el: &RawElement| {
        let others = el.children.iter().filter(|child| !stands_for_words(child, meter));
        let others = Passthrough::from_nodes(others.map(|child| Placed { after: 0, node: child.clone() }).collect());
        attrs_kept(&el.attrs, &text.raw, meter) && nodes_kept(&others, &children, meter)
    };
    let nodes = kept.kept.iter().filter(|placed| !matches!(&placed.node, RawNode::Element(el) if is_box(&placed.node) && in_the_file(el)));
    Kept { kept: Passthrough::from_nodes(nodes.cloned().collect()), raw: kept.raw }
}

/// Whether words stand in place of `child` of a text box: a blank, or an empty paragraph.
fn stands_for_words(child: &RawNode, meter: &Meter) -> bool {
    matches!(child, RawNode::Text(text) if text.trim().is_empty()) || says_nothing(child, meter)
}

#[cfg(test)]
#[path = "../../../../../unit-tests/crates/engine/src/io/check/kept/tests.rs"]
mod tests;
