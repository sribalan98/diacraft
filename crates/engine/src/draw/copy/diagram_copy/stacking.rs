//! Which layer cell each shape at the top of a page goes on, so that draw.io, which draws a later layer over an earlier one, keeps the page's stacking.
//! The layers' cells are written in the rows' order where that keeps it; else the cells come from the shapes, a layer
//! in as many cells as it needs.

use diacraft_doc::{Shape, ShapeType};
use diacraft_geom::build_paths;
use diacraft_geom::kurbo::{PathEl, Point, Rect, Shape as _, Size, flatten};

use super::drawn::frame_to_px;
use super::edge::{GroupWay, group_way};
use super::outline::{self, RowBudget};
use super::shape::{Mapper, Node, parts_are_the_library_shapes};
use crate::draw::read::Pose;
use crate::draw::{shown_parts_with, shows_something, text_block_in_frame};

/// The most parts a page gets past the first cell of each layer, and the most pairs of boxes compared for one page.
const MOST_PARTS: usize = 200;
pub(super) const MOST_PAIRS: usize = 10_000_000;

/// How far, px, a curve's lines stay from it.
const FLAT: f64 = 0.5;

/// A layer cell of the file: the layer, by its place in the rows' order, and which of its cells this is, 1 the first.
pub(super) struct PartCell {
    pub layer: usize,
    pub part: usize,
}

/// The cells of a page's layers, in the order written, and the cell of each shape at the top of the page.
pub(super) struct Stacking {
    pub cells: Vec<PartCell>,
    pub of: Vec<usize>,
    /// Whether the page is past [`MOST_PARTS`] or [`MOST_PAIRS`], so that some of its stacking may be lost.
    pub exceeded: bool,
}

/// The boxes of a shape at the top of the page, with everything in it, upright, in px: the box round them all, and each.
pub(super) struct Extent {
    all: Rect,
    boxes: Vec<Rect>,
}

/// The cells and places for shapes whose layers, by place in the rows' order, are `places`, on a page of `layers` layers. `extents` is asked only where the rows' order may not
/// keep the stacking.
pub(super) fn stacking(places: &[usize], layers: usize, extents: impl FnOnce() -> Vec<Extent>) -> Stacking {
    let in_rows_order = |exceeded| Stacking { cells: (0..layers).map(|layer| PartCell { layer, part: 1 }).collect(), of: places.to_vec(), exceeded };
    if places.is_sorted() {
        return in_rows_order(false);
    }
    let extents = extents();
    let mut pairs = MOST_PAIRS;
    match keeps_the_stacking(places, layers, &extents, &mut pairs) {
        Some(true) => in_rows_order(false),
        None => in_rows_order(true),
        Some(false) => in_parts(places, layers, &extents, pairs),
    }
}

/// Whether the rows' order draws every shape over the earlier ones it lies over. `None` past the bound.
fn keeps_the_stacking(places: &[usize], layers: usize, extents: &[Extent], pairs: &mut usize) -> Option<bool> {
    let mut on_layer: Vec<Vec<&Extent>> = (0..layers).map(|_| Vec::new()).collect();
    for (&place, extent) in places.iter().zip(extents) {
        for earlier in on_layer.iter().skip(place + 1).flatten() {
            if lie_over(earlier, extent, pairs)? {
                return Some(false);
            }
        }
        if let Some(held) = on_layer.get_mut(place) {
            held.push(extent);
        }
    }
    Some(true)
}

/// The cells from the shapes: each goes into the first cell of its own layer that is no earlier than the cell of every shape before it that it lies over, or into a new cell
/// of its layer after all the cells so far.
fn in_parts(places: &[usize], layers: usize, extents: &[Extent], mut pairs: usize) -> Stacking {
    let mut cells: Vec<PartCell> = Vec::new();
    // The shapes of each cell, and the cells of each layer in order.
    let mut held: Vec<Vec<&Extent>> = Vec::new();
    let mut of_layer: Vec<Vec<usize>> = vec![Vec::new(); layers];
    let mut of = Vec::with_capacity(places.len());
    let (mut parts, mut exceeded) = (0usize, false);
    for (&layer, extent) in places.iter().zip(extents) {
        let Some(own) = of_layer.get_mut(layer) else { continue };
        let found = match own.first() {
            Some(&first) if !exceeded => {
                let under = highest_under(&held, first, extent, &mut pairs);
                exceeded = under.is_none();
                under.and_then(|under| own.iter().copied().find(|&cell| cell >= under))
            }
            _ => None,
        };
        let full = !own.is_empty() && (exceeded || parts >= MOST_PARTS);
        let cell = match found {
            Some(cell) => cell,
            None if full => {
                exceeded = true;
                own.last().copied().unwrap_or(0)
            }
            None => {
                parts += usize::from(!own.is_empty());
                cells.push(PartCell { layer, part: own.len() + 1 });
                held.push(Vec::new());
                own.push(cells.len() - 1);
                cells.len() - 1
            }
        };
        if let Some(shapes) = held.get_mut(cell) {
            shapes.push(extent);
        }
        of.push(cell);
    }
    // A layer that no shape is on gets its cell at the end, in the rows' order.
    cells.extend(of_layer.iter().enumerate().filter(|(_, own)| own.is_empty()).map(|(layer, _)| PartCell { layer, part: 1 }));
    Stacking { cells, of, exceeded }
}

/// The highest cell past `first` that holds a shape `extent` lies over, or `first` when none does. `None` past the bound.
fn highest_under(held: &[Vec<&Extent>], first: usize, extent: &Extent, pairs: &mut usize) -> Option<usize> {
    for (cell, shapes) in held.iter().enumerate().skip(first + 1).rev() {
        for earlier in shapes {
            if lie_over(earlier, extent, pairs)? {
                return Some(cell);
            }
        }
    }
    Some(first)
}

/// Whether two boxes share a point.
pub(super) fn share(a: Rect, b: Rect) -> bool {
    a.x0 <= b.x1 && b.x0 <= a.x1 && a.y0 <= b.y1 && b.y0 <= a.y1
}

/// Whether two shapes lie over one another: a box of one and a box of the other share a point. `None` past the bound of pairs compared.
fn lie_over(a: &Extent, b: &Extent, pairs: &mut usize) -> Option<bool> {
    *pairs = pairs.checked_sub(1)?;
    if !share(a.all, b.all) {
        return Some(false);
    }
    for &one in &a.boxes {
        for &other in &b.boxes {
            *pairs = pairs.checked_sub(1)?;
            if share(one, other) {
                return Some(true);
            }
        }
    }
    Some(false)
}

/// The boxes of the shape at the top of the page and of everything in it that is written.
pub(super) fn extent(mapper: &Mapper<'_, '_>, top: &Node, rows: &RowBudget) -> Extent {
    let reader = mapper.reader;
    let mut boxes = Vec::new();
    let mut stack = vec![top.clone()];
    while let Some(node) = stack.pop() {
        let Some(shape) = reader.resolver().shape(node.at()) else { continue };
        if shape.del || shape.kind == ShapeType::Guide {
            continue;
        }
        boxes_of(mapper, &node, shape, rows, &mut boxes);
        stack.extend(members_written(mapper, &node, shape));
    }
    let all = boxes.iter().copied().reduce(|all, here: Rect| all.union(here)).unwrap_or(Rect::new(f64::NAN, f64::NAN, f64::NAN, f64::NAN));
    Extent { all, boxes }
}

/// The members of the shape of `node` that are written inside its cell, in order: none of a group written as a line, nor of a library shape whose parts draw.io draws.
pub(super) fn members_written(mapper: &Mapper<'_, '_>, node: &Node, shape: &Shape) -> Vec<Node> {
    if group_way(mapper, node, shape) == Some(GroupWay::Line) || parts_are_the_library_shapes(mapper.reader, &node.sheet(), shape) {
        return Vec::new();
    }
    let members = mapper.reader.resolver().effective_members(node.at());
    members.into_iter().flatten().map(|member| node.child(member)).collect()
}

/// The boxes of one shape: those of its figure and that of its words.
pub(super) fn boxes_of(mapper: &Mapper<'_, '_>, node: &Node, shape: &Shape, rows: &RowBudget, boxes: &mut Vec<Rect>) {
    figure_boxes(mapper, node, shape, rows, boxes);
    boxes.extend(words_box(mapper, node));
}

/// The boxes of a shape's figure: of a connector or a line, each leg of its route; of any other, its shown outline or picture. A box that is not a leg's is drawn in by 1 px on
/// every side, so that shapes that only touch do not lie over one another. A hidden shape counts as a shown one.
pub(super) fn figure_boxes(mapper: &Mapper<'_, '_>, node: &Node, shape: &Shape, rows: &RowBudget, boxes: &mut Vec<Rect>) {
    let reader = mapper.reader;
    let sheet = node.sheet();
    let size = Size::new(reader.number(&sheet, "Width"), reader.number(&sheet, "Height"));
    let (sections, _) = outline::shown_for(reader, &sheet, rows, true);
    let to_px = frame_to_px(mapper, node);
    let drawn = sections.iter().filter_map(|section| build_paths(&section.rows, size).ok()).filter(|built| !built.stroke.is_empty());
    let drawn = drawn.map(|built| to_px * built.stroke);
    if reader.is_one_d(&sheet) {
        for path in drawn {
            let mut from = Point::ORIGIN;
            flatten(path, FLAT, |element| match element {
                PathEl::MoveTo(to) => from = to,
                PathEl::LineTo(to) => {
                    boxes.push(Rect::from_points(from, to));
                    from = to;
                }
                _ => {}
            });
        }
    } else {
        boxes.extend(drawn.map(|path| path.bounding_box()).reduce(|all, here| all.union(here)).map(drawn_in));
    }
    if shape.foreign.as_ref().is_some_and(|foreign| foreign.picture.is_some()) {
        boxes.push(box_of(mapper, node, [(0.0, 0.0), (size.width, 0.0), (size.width, size.height), (0.0, size.height)]));
    }
}

/// The box of the text block of a shape that shows a text, a hidden shape's as a shown one's.
pub(super) fn words_box(mapper: &Mapper<'_, '_>, node: &Node) -> Option<Rect> {
    let reader = mapper.reader;
    let sheet = node.sheet();
    let shown = mapper.n(&sheet, "HideText") == 0.0 || mapper.is_hidden(&sheet);
    (shown && shows_something(&shown_parts_with(reader.resolver(), node.at()))).then(|| {
        let (flip_x, flip_y) = node.frame_flips(reader);
        let frame = Pose { pin: (0.0, 0.0), loc: (0.0, 0.0), angle: 0.0, flip_x, flip_y };
        box_of(mapper, node, text_block_in_frame(reader.resolver(), reader.worked(), &sheet, &frame, (false, false)))
    })
}

/// The box round four places of a shape's own frame, on the page and drawn in by 1 px.
fn box_of(mapper: &Mapper<'_, '_>, node: &Node, corners: [(f64, f64); 4]) -> Rect {
    let [a, b, c, d] = corners.map(|p| {
        let q = mapper.px(node.to_page(mapper.reader, p), (0.0, 0.0));
        Point::new(q.0, q.1)
    });
    drawn_in(Rect::from_points(a, b).union_pt(c).union_pt(d))
}

/// The box drawn in by 1 px on every side, to its middle where it is thinner than 2 px.
fn drawn_in(outer: Rect) -> Rect {
    let middle = outer.center();
    Rect::new((outer.x0 + 1.0).min(middle.x), (outer.y0 + 1.0).min(middle.y), (outer.x1 - 1.0).max(middle.x), (outer.y1 - 1.0).max(middle.y))
}
