//! The phases of an edge: its style and ends, and its cells.

use diacraft_doc::Connect;
use diacraft_mxfile::write::{Cell, Point as Pt, Shape as Kind, number};
use diacraft_mxfile::write_file::LabelPlace;

use super::super::PX;
use super::super::shape::{Mapper, Place};
use super::super::text::Label;
use super::{Cells, draws_right_angles, end_cells, fixed_keys, has_bends, label_place, line_ends, of_begin, turn_of};

/// What the first phase of an edge writes.
pub(super) struct EdgeStyle {
    pub style: Vec<(&'static str, String)>,
    pub keys: Vec<(&'static str, String)>,
    pub source: Option<String>,
    pub target: Option<String>,
    pub place: Option<LabelPlace>,
}

/// The glue rows and the held ends of an edge.
type End<'a> = (&'a [Connect], &'a [(bool, u32)]);

/// The style and the ends of an edge, and where its text sits on the route.
pub(super) fn edge_style(mapper: &mut Mapper<'_, '_>, place: &Place<'_, '_>, label: &mut Label, points: &[Pt], (glue, held): End<'_>) -> EdgeStyle {
    let curved = mapper.n(&place.sheet, "ConLineRouteExt") == 2.0;
    let keys: Vec<(&'static str, String)> = std::mem::take(&mut label.style).into_iter().filter(|(key, _)| *key != "horizontal").collect();
    let mut style: Vec<(&'static str, String)> = keys[..usize::from(label.html)].to_vec();
    let right_angles = mapper.reader.is_routed(&place.sheet) && !curved && draws_right_angles(mapper, place.node, &place.sheet);
    style.push(("edgeStyle", if right_angles { "orthogonalEdgeStyle" } else { "none" }.to_owned()));
    if curved {
        style.push(("curved", "1".to_owned()));
    }
    let rounding = mapper.n(&place.sheet, "Rounding");
    if rounding > 0.0 {
        style.push(("rounded", "1".to_owned()));
        style.push(("arcSize", number(rounding * 2.0 * PX)));
    } else {
        style.push(("rounded", "0".to_owned()));
    }
    line_ends(mapper, &place.sheet, place.shape, &mut style);
    let (mut source, mut target) = (None, None);
    for connect in glue {
        let begin = of_begin(connect);
        let Some(to) = mapper.ids.get(&connect.to_sheet).cloned() else {
            mapper.count("drawio_write_glue_dropped", place.shape);
            continue;
        };
        let part = connect.to_part.unwrap_or(0);
        if let Some(index) = part.checked_sub(100) {
            // An end on the middle of a connector's own path floats on it: no point is written, and draw.io keeps it at the middle.
            if !mapper.floats_on(connect.to_sheet, index) {
                match mapper.point_share(connect.to_sheet, index) {
                    Some((x, y)) => style.extend(fixed_keys(begin, x, y)),
                    None => {
                        mapper.count("drawio_write_glue_dropped", place.shape);
                        continue;
                    }
                }
            }
        } else if part != 3 {
            // Glue to a guide, or to anything else of the shape that the file does not hold.
            mapper.count("drawio_write_glue_dropped", place.shape);
            continue;
        } else if right_angles && has_bends(points) {
            // An end glued to the whole of a shape on a route DiaCraft keeps at right angles, and that has a bend, is saved at its place, kept there and not moved to an outline
            // So that draw.io and DiaCraft read it where DiaCraft drew it and not where a floating end would lie (it would slide along its side and add a
            // bend). A route with no bend is one level or upright leg between shapes whose centres are on its line: its ends reopen where they were, and float as they did.
            let (x, y) = end_cells(begin);
            let at = place.node.parent_to_page(mapper.reader, (mapper.n(&place.sheet, x), mapper.n(&place.sheet, y)));
            if let Some((x, y)) = mapper.share_in_frame(connect.to_sheet, at) {
                style.extend(fixed_keys(begin, x, y));
            }
        }
        if begin {
            source = Some(to);
        } else {
            target = Some(to);
        }
    }
    for &(begin, line) in held {
        // An end holds on a line is glue to the line, at the end's shares of the box of the line's points.
        let (x, y) = end_cells(begin);
        let at = mapper.px(place.node.parent_to_page(mapper.reader, (mapper.n(&place.sheet, x), mapper.n(&place.sheet, y))), (0.0, 0.0));
        let written = mapper.ids.get(&line).cloned().zip(mapper.share_in_box(line, at));
        let Some((to, (x, y))) = written else {
            mapper.count("drawio_write_glue_dropped", place.shape);
            continue;
        };
        style.extend(fixed_keys(begin, x, y));
        if begin {
            source = Some(to);
        } else {
            target = Some(to);
        }
    }
    mapper.locks(&place.sheet, &mut style);
    let mut effect = false;
    mapper.line(&place.sheet, false, &mut style, &mut effect);
    mapper.shadow_and_effects(&place.sheet, place.shape, &mut style, effect);
    style.extend_from_slice(&keys[usize::from(label.html)..]);
    let label_at = (!label.value.is_empty()).then(|| label_place(mapper, place.node, &place.sheet, points, place.origin)).flatten();
    EdgeStyle { style, keys, source, target, place: label_at }
}

/// The edge cell, and the label cell of a text that turns on the page.
pub(super) fn edge_cells(
    mapper: &Mapper<'_, '_>,
    place: Place<'_, '_>,
    label: Label,
    (points, waypoints): (&[Pt], Vec<Pt>),
    made: EdgeStyle,
) -> Cells {
    let EdgeStyle { style, keys, source, target, place: label_at } = made;
    let Place { node, id, parent, sheet, .. } = place;
    let (source_point, target_point) = (points.first().copied().unwrap_or_default(), points.last().copied().unwrap_or_default());
    let kind = Kind::Edge { source, target, source_point, target_point, points: waypoints };
    let turn = (!label.value.is_empty()).then(|| turn_of(mapper, node, &sheet)).flatten();
    let Some(rotation) = turn else {
        return Cells { cell: Cell { id, parent, label: label.value, style, link: None, shape: kind }, place: label_at, label: None };
    };
    let mut label_style: Vec<(&'static str, String)> = vec![("edgeLabel", String::new())];
    label_style.extend(keys);
    label_style.push(("rotation", number(rotation)));
    let at = label_at.unwrap_or_default();
    let text_cell = Cell {
        id: format!("{id}_label"),
        parent: id.clone(),
        label: label.value,
        style: label_style,
        link: None,
        shape: Kind::Label { x: at.x, y: at.y, offset: (at.dx, at.dy), size: (0.0, 0.0) },
    };
    let edge = Cell { id, parent, label: String::new(), style, link: None, shape: kind };
    Cells { cell: edge, place: None, label: Some((text_cell, label.placeholders)) }
}
