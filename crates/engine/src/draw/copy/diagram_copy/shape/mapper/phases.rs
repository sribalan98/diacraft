//! The phases of a two-dimensional shape: its vertex and style, and the cell drawn with fill, line and text.

use diacraft_doc::{Shape, ShapeType, SheetRef};
use diacraft_geom::kurbo::{Affine, Rect, Size};
use diacraft_mxfile::write::{Cell, Shape as Kind, number};

use super::super::super::PX;
use super::super::super::drawn::{self, Outline};
use super::super::super::lane::{self, Lane};
use super::super::super::outline::{self, Section};
use super::super::super::text;
use super::{Drawn, Mapper, Node, Place, drawn_as_master, opacity, stand_in};
use crate::draw::pictures::shown_foreign;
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
    lane: Option<Lane>,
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
    let (head, _) = label.style.split_at(usize::from(label.html));
    let mut style: Vec<(&'static str, String)> = head.to_vec();
    let (sections, cut) = outline::shown_for(reader, &place.sheet, mapper.rows, mapper.is_hidden(&place.sheet));
    let has_members = place.shape.kind == ShapeType::Group && reader.resolver().effective_members(place.node.at()).is_some_and(|m| !m.is_empty());
    let size = Size::new(w, h);
    // A frame with no size whose outline reaches past it: the cell is the box of the path, where the path is drawn on the page, and turned or flipped with it.
    let path_box = (!cut).then(|| drawn::frameless_box(mapper, place.node, place.shape, size, &sections)).flatten();
    let kind = match path_box {
        Some((_, rect)) => Kind::Vertex { x: rect.x0 - place.origin.0, y: rect.y0 - place.origin.1, width: rect.width(), height: rect.height() },
        None => Kind::Vertex { x: centre.0 - width / 2.0, y: centre.1 - height / 2.0, width, height },
    };
    let mut group = false;
    let master_drawn = drawn_as_master(reader, &place.sheet, place.shape).is_some();
    let shown = shown_foreign(reader.resolver(), place.node.at(), place.shape);
    let media = shown.and_then(|f| f.picture.as_ref().map(|media| (f, media)));
    let mut picture_line_only = false;
    let mut lane = None;
    if let Some((foreign, media)) = media {
        if foreign.attr("ForeignType") == Some("Object") {
            mapper.count("drawio_write_object_as_picture", place.shape);
        }
        match mapper.pictures.address(media) {
            Some(address) => {
                style.push(("shape", "image".to_owned()));
                style.push(("imageAspect", "0".to_owned()));
                style.push(("image", address.to_string()));
                opacity(mapper, &place.sheet, "Transparency", "opacity", &mut style);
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
    } else if let Some(made) = path_box {
        path_outline(mapper, (&place.sheet, place.shape), (&sections, size), made, &mut style);
    } else if let Some(found) = lane::of(reader, place.node, &place.sheet, mapper.is_hidden(&place.sheet)) {
        lane::keys(&found, mapper.n(&place.sheet, "Rounding").max(0.0), &mut style);
        lane = Some(found);
    } else {
        mapper.outline(&place.sheet, place.shape, &sections, cut, size, &mut style);
    }
    match path_box {
        Some((_, rect)) => style.extend(mapper.points_in(place.node, &place.sheet, place.shape, rect).map(|points| ("points", points))),
        None => {
            style.extend(mapper.points(&place.sheet, place.shape, w, h).map(|points| ("points", points)));
            pose_keys(mapper, place.node, &mut style);
            if let Some(found) = &lane {
                lane::add_flips(found, &mut style);
            }
        }
    }
    mapper.locks(&place.sheet, &mut style);
    VertexStyle { kind, style, sections, cut, group, master_drawn, picture_line_only, no_media: media.is_none(), lane }
}

/// The `direction`, `rotation` and flips of a cell that is the shape's frame.
fn pose_keys(mapper: &Mapper<'_, '_>, node: &Node, style: &mut Vec<(&'static str, String)>) {
    if let Some(direction) = node.direction() {
        style.push(("direction", direction.to_owned()));
    }
    let turn = node.turn(mapper.reader);
    if turn.abs() > 1e-9 {
        style.push(("rotation", number((-turn).to_degrees().rem_euclid(360.0))));
    }
    let (flip_x, flip_y) = node.flips(mapper.reader);
    for (flip, key) in [(flip_x, "flipH"), (flip_y, "flipV")] {
        if flip {
            style.push((key, "1".to_owned()));
        }
    }
}

/// The stencil of a shape whose cell is the box `rect` of its drawn path and not its frame, `to_px` carrying the frame to the page.
fn path_outline(
    mapper: &mut Mapper<'_, '_>,
    (sheet, shape): (&SheetRef, &Shape),
    (sections, size): (&[Section], Size),
    (to_px, rect): (Affine, Rect),
    style: &mut Vec<(&'static str, String)>,
) {
    let outline = Outline {
        sections,
        walked: outline::walk_all(sections, size),
        size,
        to_px: Affine::translate((-rect.x0, -rect.y0)) * to_px,
        px: (rect.width(), rect.height()),
        fill: mapper.n(sheet, "FillPattern") != 0.0,
        line: mapper.n(sheet, "LinePattern") != 0.0,
        rounding: mapper.n(sheet, "Rounding").max(0.0),
        cut: false,
    };
    mapper.path_stencil(shape, outline, style);
}

/// The cell of a vertex, with its fill, line, effects and text.
pub(super) fn vertex_cell<'d>(mapper: &mut Mapper<'_, 'd>, place: Place<'_, 'd>, label: text::Label, made: VertexStyle) -> Drawn {
    let reader = mapper.reader;
    let Place { node, id, parent, shape, sheet, .. } = place;
    let VertexStyle { kind, mut style, sections, cut, group, master_drawn, picture_line_only, no_media, lane } = made;
    let mut effect =
        reader.is_one_d(&sheet) && !sections.is_empty() && (mapper.n(&sheet, "BeginArrow") != 0.0 || mapper.n(&sheet, "EndArrow") != 0.0);
    if !group {
        if picture_line_only {
            style.push(("fillColor", "none".to_owned()));
        } else if let Some(found) = &lane {
            lane::fill(mapper, &sheet, shape, found, &mut style);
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
