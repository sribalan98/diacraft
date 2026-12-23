//! The phases of an edge: its style and ends, and its cells.

use diacraft_doc::{Connect, Origin};
use diacraft_mxfile::library;
use diacraft_mxfile::write::{Cell, Point as Pt, Shape as Kind, number};
use diacraft_mxfile::write_file::LabelPlace;

use super::super::PX;
use super::super::shape::{Mapper, Node, Place, paint, user_text};
use super::super::text::Label;
use super::{Cells, draws_right_angles, end_cells, fixed_keys, has_bends, label_place, line_ends, of_begin, turn_of};
use crate::draw::hand::HAND_EDITED;

/// Whether the ends that a loop glues to whole shapes are left floating. A loop has both its ends on one shape. The reader marks every loop as a route set by
/// hand, so a loop has a switch of its own. `false` writes each end at its place.
const LOOP_ENDS_FLOAT: bool = false;

/// The same for a right-angle route with waypoints, one that a file or a hand set (`ConFixedCode` 3): floating, draw.io chooses each point again when a shape moves.
const WAYPOINT_ROUTE_ENDS_FLOAT: bool = true;

/// The same for a right-angle route with a bend and no waypoints, one that draw.io or DiaCraft bends.
const BARE_BENT_ROUTE_ENDS_FLOAT: bool = false;

/// The same for a curved connector: `false` writes an end at its place when its leg misses the shape's centre.
const CURVED_ENDS_FLOAT: bool = false;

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

/// The style and the ends of an edge, and where its text sits on the route. `unlined` says that no section of the shape's path has a line.
pub(super) fn edge_style(
    mapper: &mut Mapper<'_, '_>,
    place: &Place<'_, '_>,
    label: &mut Label,
    points: &[Pt],
    (glue, held): End<'_>,
    unlined: bool,
) -> EdgeStyle {
    let curved = mapper.n(&place.sheet, "ConLineRouteExt") == 2.0;
    let keys: Vec<(&'static str, String)> = std::mem::take(&mut label.style).into_iter().filter(|(key, _)| *key != "horizontal").collect();
    let mut style: Vec<(&'static str, String)> = keys[..usize::from(label.html)].to_vec();
    let right_angles = mapper.reader.is_routed(&place.sheet) && !curved && draws_right_angles(mapper, place.node, &place.sheet);
    // draw.io redraws a leg of `orthogonalEdgeStyle` as level and upright legs, so a route with a slanted leg is written as its points.
    style.push(("edgeStyle", if right_angles && legs_level_or_upright(points) { "orthogonalEdgeStyle" } else { "none" }.to_owned()));
    if curved {
        style.push(("curved", "1".to_owned()));
    }
    // draw.io, and the reader, show no line for a loop only with `orthogonalLoop=1`, an exit point and no entry point.
    let no_line = loop_without_line(points, glue);
    style.extend(no_line.then(|| ("orthogonalLoop", "1".to_owned())));
    let rounding = mapper.n(&place.sheet, "Rounding");
    if rounding > 0.0 {
        style.push(("rounded", "1".to_owned()));
        style.push(("arcSize", number(rounding * 2.0 * PX)));
    } else {
        style.push(("rounded", "0".to_owned()));
    }
    line_ends(mapper, &place.sheet, place.shape, &mut style);
    stand_in_keys(mapper, place, &mut style);
    let (mut source, mut target) = (None, None);
    // Which ends of a right-angle route are written at their places. A curved connector has a choice of its own, at the end below.
    let fixed_ends = right_angles && right_angle_ends_fixed(mapper, place, points, glue);
    for connect in glue {
        let begin = of_begin(connect);
        let Some(to) = mapper.ids.get(&connect.to_sheet).cloned() else {
            mapper.count("drawio_write_glue_dropped", place.shape);
            continue;
        };
        let part = connect.to_part.unwrap_or(0);
        if no_line && !begin {
            // Such a loop has no entry point: its end is glued to the whole shape.
        } else if let Some(index) = part.checked_sub(100) {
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
        } else if no_line || fixed_ends || (curved && !CURVED_ENDS_FLOAT && leg_beside(mapper, connect.to_sheet, points, begin, place.origin)) {
            // An end glued to the whole of a shape is saved at its place, kept there and not moved to an outline, where the rules say that it does not float: the
            // switches above, and a route with no bend that runs beside the centre of a shape, which a floating end would turn. A route with no bend through the
            // centres of its shapes is one level or upright leg: its ends reopen where they were, and float.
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
    mapper.line(&place.sheet, unlined, &mut style, &mut effect);
    mapper.shadow_and_effects(&place.sheet, place.shape, &mut style, effect);
    style.extend_from_slice(&keys[usize::from(label.html)..]);
    let label_at = (!label.value.is_empty()).then(|| label_place(mapper, place.node, &place.sheet, points, place.origin)).flatten();
    EdgeStyle { style, keys, source, target, place: label_at }
}

/// The keys that give a connector that draw.io drew as another shape its name again: `shape`, the widths kept with it and its fill. A name with a `;` or a `=` in it would
/// be other keys of the style, and is not written.
fn stand_in_keys(mapper: &Mapper<'_, '_>, place: &Place<'_, '_>, style: &mut Vec<(&'static str, String)>) {
    let Some(name) = user_text(mapper.reader, &place.sheet, "drawio_shape").filter(|name| !name.contains([';', '='])) else { return };
    style.push(("shape", name));
    if let Some(kept) = user_text(mapper.reader, &place.sheet, library::ARROW_VALUES_ROW) {
        style.extend(library::connector_values_of(&kept).map(|(key, value)| (key, value.to_owned())));
    }
    // Only a fill of its own: what a style hands down is not the file's.
    let own = place.shape.sheet.cells.get("FillForegnd").is_some_and(|cell| cell.origin() == Origin::Local);
    if let Some(colour) = own.then(|| paint(mapper.reader, &place.sheet, "FillForegnd")).flatten() {
        style.push(("fillColor", colour));
    }
}

/// Whether both ends of a connector are on one shape and its route has no length.
fn loop_without_line(points: &[Pt], glue: &[Connect]) -> bool {
    let one_shape = matches!(glue, [first, second] if first.to_sheet == second.to_sheet);
    let Some(&at) = points.first() else { return false };
    one_shape && points.iter().all(|p| (p.0 - at.0).abs() < 0.01 && (p.1 - at.1).abs() < 0.01)
}

/// Whether the ends that a right-angle route glues to whole shapes are written at their places: where it has no bend, when it runs beside a centre; where it has
/// one, as the switch of its group says.
fn right_angle_ends_fixed(mapper: &mut Mapper<'_, '_>, place: &Place<'_, '_>, points: &[Pt], glue: &[Connect]) -> bool {
    if !has_bends(points) {
        return beside_a_centre(mapper, points, glue, place.origin);
    }
    let floats = match glue {
        [begin, end] if begin.to_sheet == end.to_sheet => LOOP_ENDS_FLOAT,
        _ if (mapper.n(&place.sheet, "ConFixedCode") - HAND_EDITED).abs() < 0.5 => WAYPOINT_ROUTE_ENDS_FLOAT,
        _ => BARE_BENT_ROUTE_ENDS_FLOAT,
    };
    !floats
}

/// The centre in px less `origin` of the two-dimensional shape `id`: `None` for one whose cell is not its own frame (a one-dimensional one keeps a floating end).
fn centre_of(mapper: &mut Mapper<'_, '_>, id: u32, origin: (f64, f64)) -> Option<(f64, f64)> {
    let node = Node::of(mapper.refs.get(&id)?.clone());
    let sheet = node.sheet();
    let middle = node.to_page(mapper.reader, (mapper.n(&sheet, "Width") * 0.5, mapper.n(&sheet, "Height") * 0.5));
    mapper.share_in_frame(id, middle)?;
    Some(mapper.px(middle, origin))
}

/// Whether a route with no bend runs more than 1/100 px beside the centre of a two-dimensional shape that an end of it is glued to whole. A floating end there
/// would not stay: draw.io, and the reader, put it in line with the centre, or turn the route. `points` are the route in px less `origin`.
fn beside_a_centre(mapper: &mut Mapper<'_, '_>, points: &[Pt], glue: &[Connect], origin: (f64, f64)) -> bool {
    let (Some(&from), Some(&to)) = (points.first(), points.last()) else { return false };
    let (along_x, along_y) = (to.0 - from.0, to.1 - from.1);
    let length = along_x.hypot(along_y);
    glue.iter().filter(|connect| connect.to_part == Some(3)).any(|connect| {
        let Some(centre) = centre_of(mapper, connect.to_sheet, origin) else { return false };
        let (off_x, off_y) = (centre.0 - from.0, centre.1 - from.1);
        let beside = if length > 0.01 { (along_x * off_y - along_y * off_x).abs() / length } else { off_x.hypot(off_y) };
        beside > 0.01
    })
}

/// Whether the leg at the begin (else the end) of a curved route, made longer past that end and into the shape `id`, misses the shape's centre by more than 1/100 px.
/// A floating end of a curve lies on the line from the centre to the next point of the route, so only a leg that runs toward the centre reopens where it was.
fn leg_beside(mapper: &mut Mapper<'_, '_>, id: u32, points: &[Pt], begin: bool, origin: (f64, f64)) -> bool {
    let next_to = if begin { points.get(..2) } else { points.len().checked_sub(2).and_then(|at| points.get(at..)) };
    let Some(&[first, second]) = next_to else { return false };
    let (end, next) = if begin { (first, second) } else { (second, first) };
    let (out_x, out_y) = (end.0 - next.0, end.1 - next.1);
    let length = out_x.hypot(out_y);
    let Some(centre) = centre_of(mapper, id, origin).filter(|_| length > 0.01) else { return false };
    let (off_x, off_y) = (centre.0 - end.0, centre.1 - end.1);
    // Past the end, the leg goes on the way it came; a centre behind the end is as far as the end itself.
    let beside = if out_x * off_x + out_y * off_y >= 0.0 { (out_x * off_y - out_y * off_x).abs() / length } else { off_x.hypot(off_y) };
    beside > 0.01
}

/// Whether each leg of a route is level or upright, within the hundredth of a px the file is written to.
fn legs_level_or_upright(points: &[Pt]) -> bool {
    points.windows(2).all(|leg| (leg[0].0 - leg[1].0).abs() <= 0.02 || (leg[0].1 - leg[1].1).abs() <= 0.02)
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
