//! The phases of a two-dimensional shape: its vertex and style, and the cell drawn with fill, line and text.

use diacraft_doc::ShapeType;
use diacraft_geom::kurbo::Size;
use diacraft_mxfile::write::{Cell, Shape as Kind, number};

use super::super::super::PX;
use super::super::super::outline::{self, Section};
use super::super::super::text;
use super::{Drawn, Mapper, Place, drawn_as_master, stand_in};
use crate::draw::route::P;

/// What the first phase of a vertex writes.
pub(super) struct VertexStyle {
    kind: Kind,
    style: Vec<(&'static str, String)>,
    sections: Vec<Section>,
    cut: bool,
    group: bool,
    master_drawn: bool,
    picture_line_only: bool,
    no_media: bool,
}

/// The vertex of a shape, and its style up to its locks.
pub(super) fn vertex_style<'d>(
    mapper: &mut Mapper<'_, 'd>,
    place: &Place<'_, 'd>,
    label: &text::Label,
    (w, h): (f64, f64),
    centre: P,
) -> VertexStyle {
    let reader = mapper.reader;
    let (width, height) = if place.node.swaps_sides() { (h.abs() * PX, w.abs() * PX) } else { (w.abs() * PX, h.abs() * PX) };
    let kind = Kind::Vertex { x: centre.0 - width / 2.0, y: centre.1 - height / 2.0, width, height };
    let (head, _) = label.style.split_at(usize::from(label.html));
    let mut style: Vec<(&'static str, String)> = head.to_vec();
    let (sections, cut) = outline::shown_for(reader, &place.sheet, mapper.rows, mapper.is_hidden(&place.sheet));
    let has_members = place.shape.kind == ShapeType::Group && reader.resolver().effective_members(place.node.at()).is_some_and(|m| !m.is_empty());
    let size = Size::new(w, h);
    let mut group = false;
    let master_drawn = drawn_as_master(reader, &place.sheet, place.shape).is_some();
    let media = place.shape.foreign.as_ref().and_then(|f| f.picture.as_ref().map(|media| (f, media)));
    let mut picture_line_only = false;
    if let Some((foreign, media)) = media {
        if foreign.attr("ForeignType") == Some("Object") {
            mapper.count("drawio_write_object_as_picture", place.shape);
        }
        match mapper.pictures.address(media) {
            Some(address) => {
                style.push(("shape", "image".to_owned()));
                style.push(("imageAspect", "0".to_owned()));
                style.push(("image", address.to_string()));
            }
            None => {
                mapper.count("drawio_write_picture_dropped", place.shape);
                style.push(("rounded", "0".to_owned()));
                picture_line_only = true;
            }
        }
    } else if has_members
        && sections.is_empty()
        && !cut
        && (stand_in(reader, &place.sheet).is_none() || place.shape.master.is_some() && !master_drawn)
    {
        style.push(("group", String::new()));
        group = true;
    } else {
        mapper.outline(&place.sheet, place.shape, &sections, cut, size, &mut style);
    }
    if let Some(points) = mapper.points(&place.sheet, place.shape, w, h) {
        style.push(("points", points));
    }
    if let Some(direction) = place.node.direction() {
        style.push(("direction", direction.to_owned()));
    }
    let turn = place.node.turn(reader);
    if turn.abs() > 1e-9 {
        style.push(("rotation", number((-turn).to_degrees().rem_euclid(360.0))));
    }
    let (flip_x, flip_y) = place.node.flips(reader);
    for (flip, key) in [(flip_x, "flipH"), (flip_y, "flipV")] {
        if flip {
            style.push((key, "1".to_owned()));
        }
    }
    mapper.locks(&place.sheet, &mut style);
    VertexStyle { kind, style, sections, cut, group, master_drawn, picture_line_only, no_media: media.is_none() }
}

/// The cell of a vertex, with its fill, line, effects and text.
pub(super) fn vertex_cell<'d>(mapper: &mut Mapper<'_, 'd>, place: Place<'_, 'd>, label: text::Label, made: VertexStyle) -> Drawn {
    let reader = mapper.reader;
    let Place { node, id, parent, shape, sheet, .. } = place;
    let VertexStyle { kind, mut style, sections, cut, group, master_drawn, picture_line_only, no_media } = made;
    let mut effect =
        reader.is_one_d(&sheet) && !sections.is_empty() && (mapper.n(&sheet, "BeginArrow") != 0.0 || mapper.n(&sheet, "EndArrow") != 0.0);
    if !group {
        if picture_line_only {
            style.push(("fillColor", "none".to_owned()));
        } else if no_media {
            if master_drawn {
                // A library shape drawn as a master goes back as draw.io's own shape, which draws the fill and the line the cells give, whatever DiaCraft's outline leaves unfilled (S-R52).
                mapper.fill(&sheet, shape, &[], &mut style);
            } else if sections.is_empty() && !cut {
                style.push(("fillColor", "none".to_owned()));
            } else {
                mapper.fill(&sheet, shape, &sections, &mut style);
            }
        }
        let no_line = !master_drawn && (sections.is_empty() && !cut && no_media || !sections.is_empty() && sections.iter().all(|s| s.no_line));
        mapper.line(&sheet, no_line, &mut style, &mut effect);
        mapper.shadow_and_effects(&sheet, shape, &mut style, effect);
    }
    if !(group && label.value.is_empty()) {
        let (_, tail) = label.style.split_at(usize::from(label.html));
        if !tail.iter().any(|(key, _)| *key == "whiteSpace") {
            style.push(("whiteSpace", "wrap".to_owned()));
        }
        style.extend_from_slice(tail);
    }
    let visible = !mapper.is_hidden(&sheet) || mapper.has_hidden_ancestor(node);
    (Cell { id, parent, label: label.value, style, link: None, shape: kind }, None, visible)
}
