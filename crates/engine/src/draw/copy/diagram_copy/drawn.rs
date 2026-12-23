//! The path a shape draws on the page: its box, the box a cell is given for a frame that has no size, and its outline as a stencil (M-OUT-GEO).

use diacraft_doc::{Shape, ShapeType, SheetRef};
use diacraft_geom::build_paths;
use diacraft_geom::kurbo::{Affine, Point, Rect, Shape as _, Size};
use diacraft_mxfile::write::number;

use super::holes;
use super::outline::{self, Section, Step};
use super::shape::{Mapper, Node, keeps_library_name};
use super::text::Label;
use crate::draw::pictures::shown_foreign;
use crate::draw::read::Pose;
use crate::draw::text_block_in_frame;

/// The least size, in drawing units, that a side of a frame has to have a size.
const NO_SIZE: f64 = 1e-9;

/// The keys of a label's spacing from the left, right, top and bottom of its cell.
const SPACING: [&str; 4] = ["spacingLeft", "spacingRight", "spacingTop", "spacingBottom"];

/// What a stencil is made of: the walked steps of each section of a shape of `size`, the map from its frame to the stencil's px, the size of the stencil in px, what its sheet paints, the
/// rounding of its corners and whether some of the outline was not read.
pub(super) struct Outline<'a> {
    pub sections: &'a [Section],
    pub walked: Vec<Option<Vec<Step>>>,
    pub size: Size,
    pub to_px: Affine,
    pub px: (f64, f64),
    pub fill: bool,
    pub line: bool,
    pub rounding: f64,
    pub cut: bool,
}

impl Mapper<'_, '_> {
    /// Adds to the spacing of `label`, which holds the shape's margins, how far inside the box `rect` of its cell (page px) each side of its block of text lies, negative where it
    /// lies outside. For a block that is level on the page.
    pub(super) fn lay_out_in(&self, node: &Node, sheet: &SheetRef, rect: Rect, label: &mut Label) {
        // The block's frame takes the flips of the shape and its groups together, as the picture's text does.
        let (flip_x, flip_y) = node.frame_flips(self.reader);
        let frame = Pose { pin: (0.0, 0.0), loc: (0.0, 0.0), angle: 0.0, flip_x, flip_y };
        let corners = text_block_in_frame(self.reader.resolver(), self.reader.worked(), sheet, &frame, (false, false)).map(|p| {
            let q = self.px(node.to_page(self.reader, p), (0.0, 0.0));
            Point::new(q.0, q.1)
        });
        let [first, ..] = corners;
        let block = corners.into_iter().fold(Rect::from_points(first, first), |all, p| all.union_pt(p));
        if !(block.is_finite() && block.width() > 0.0 && block.height() > 0.0) {
            return;
        }
        let inside = [block.x0 - rect.x0, rect.x1 - block.x1, block.y0 - rect.y0, rect.y1 - block.y1];
        for (name, inset) in SPACING.into_iter().zip(inside) {
            if let Some((_, value)) = label.style.iter_mut().find(|(key, _)| *key == name) {
                *value = number(value.parse::<f64>().unwrap_or(0.0) + inset);
            }
        }
    }

    /// The keys of the outline as a stencil: `shape=stencil(..)`, `text` for a path that paints nothing, and the box, counted, for one that cannot be written. Says whether
    /// nothing is painted.
    pub(super) fn path_stencil(&mut self, shape: &Shape, outline: Outline<'_>, style: &mut Vec<(&'static str, String)>) -> bool {
        let Outline { sections, walked, size, to_px, px, fill, line, rounding, cut } = outline;
        let parts = (!cut).then(|| holes::parts(holes::Drawn { sections, walked, size, to_px, fill, line, rounding }, self.rows)).flatten();
        if parts.as_ref().is_some_and(Vec::is_empty) {
            style.push(("text", String::new()));
            return true;
        }
        let value = parts.and_then(|parts| diacraft_mxfile::write_stencil::stencil_value(&outline::stencil(px.0, px.1, parts)).ok());
        match value {
            Some(value) => style.push(("shape", value)),
            None => {
                self.count("drawio_write_outline_as_box", shape);
                style.push(("rounded", "0".to_owned()));
            }
        }
        false
    }
}

/// The map from the shape's frame to page px (y down).
pub(super) fn frame_to_px(mapper: &Mapper<'_, '_>, node: &Node) -> Affine {
    let at = |p: (f64, f64)| {
        let q = mapper.px(node.to_page(mapper.reader, p), (0.0, 0.0));
        Point::new(q.0, q.1)
    };
    let (o, x, y) = (at((0.0, 0.0)), at((1.0, 0.0)), at((0.0, 1.0)));
    Affine::new([x.x - o.x, x.y - o.y, y.x - o.x, y.y - o.y, o.x, o.y])
}

/// The map from the shape's frame to page px (y down), and the box of its drawn path there as the renderer draws it: the box of a vertex that is written as its path.
pub(super) fn path_box(mapper: &Mapper<'_, '_>, node: &Node, size: Size, sections: &[Section]) -> (Affine, Rect) {
    let to_px = frame_to_px(mapper, node);
    let rect = reach(size, sections, to_px).filter(|r| r.x0.is_finite() && r.y0.is_finite() && r.x1.is_finite() && r.y1.is_finite());
    let rect = rect.unwrap_or_else(|| {
        let a = to_px * Point::ORIGIN;
        Rect::from_points(a, a)
    });
    (to_px, rect)
}

/// The box of what the sections draw, taken through `map`; `None` for a path that draws nothing.
fn reach(size: Size, sections: &[Section], map: Affine) -> Option<Rect> {
    let paths = sections.iter().filter_map(|section| build_paths(&section.rows, size).ok()).filter(|built| !built.stroke.is_empty());
    paths.map(|built| (map * built.stroke).bounding_box()).reduce(|all, here| all.union(here))
}

/// [`path_box`] for a leaf shape whose frame has no width or no height and whose outline reaches past that side, which a cell of the frame's size would leave with nothing to see: `None` for
/// every other shape, among them a group, a picture and a shape that goes back to a library name.
pub(super) fn frameless_box(mapper: &Mapper<'_, '_>, node: &Node, shape: &Shape, size: Size, sections: &[Section]) -> Option<(Affine, Rect)> {
    let none = |side: f64| side.abs() <= NO_SIZE;
    if !(none(size.width) || none(size.height)) {
        return None;
    }
    let group = shape.kind == ShapeType::Group && mapper.reader.resolver().effective_members(node.at()).is_some_and(|members| !members.is_empty());
    let picture = shown_foreign(mapper.reader.resolver(), node.at(), shape).is_some_and(|foreign| foreign.picture.is_some());
    if group || picture || keeps_library_name(mapper.reader, &node.sheet()) {
        return None;
    }
    let own = reach(size, sections, Affine::IDENTITY)?;
    let outside = none(size.width) && own.width() > NO_SIZE || none(size.height) && own.height() > NO_SIZE;
    outside.then(|| path_box(mapper, node, size, sections))
}
