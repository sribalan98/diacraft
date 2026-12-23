//! Which elements a shape becomes: the box it is, the lines its outline is drawn with, a picture, or nothing but its text.

use diacraft_doc::{CellAddr, ShapeType};
use diacraft_geom::kurbo::{Affine, Point, Size};
use diacraft_scenejson::write::{BoxKind, Place};

use super::{Key, Mapper, path};
use crate::draw::diagram_copy::outline::{self, Section};
use crate::draw::diagram_copy::shape::Node;
use crate::draw::hand::route_of_section;

/// The distance, px, past which a path is said to be less smooth.
const ROUGH: f64 = 2.0;
/// The most points of one line, as the reader takes them.
const MOST_POINTS: usize = 20_000;

/// What a shape draws of its own, without its text.
pub(super) enum Form {
    Nothing,
    /// A rectangle, an ellipse or a diamond, with corners of a radius in px, filled and lined.
    Box {
        kind: BoxKind,
        corner: f64,
        fill: bool,
        line: bool,
    },
    Outline(Outline),
    Picture,
}

/// An outline drawn line by line.
pub(super) struct Outline {
    pub parts: Vec<Part>,
    /// The part that is the route of a one-dimensional shape: what its line ends and its glue are on.
    pub route: Option<usize>,
    /// Whether two figures or more are filled, where the drawing leaves what is inside both of them open.
    pub pieces: bool,
    /// Whether the curves are further from the drawing's than a person would pass over, or some of the outline was past what is read.
    pub rough: bool,
}

/// One line of an outline.
pub(super) struct Part {
    pub points: Vec<[f64; 2]>,
    pub closed: bool,
    pub fill: bool,
    pub line: bool,
}

impl<'d> Mapper<'_, 'd> {
    /// What the shape of `node`, on the page `sheet`, draws.
    pub(super) fn form(&self, sheet: usize, node: &Node, foreign: bool) -> Form {
        let reader = self.reader;
        let at = node.sheet();
        let size = Size::new(self.number(node, "Width"), self.number(node, "Height"));
        // A box this small, px, is none.
        let is_none = |side: f64| side * self.length(sheet, 1.0) < 1e-6;
        if foreign {
            return if is_none(size.width.abs().min(size.height.abs())) { Form::Nothing } else { Form::Picture };
        }
        let (filled, lined) = (self.number(node, "FillPattern") != 0.0, self.number(node, "LinePattern") != 0.0);
        let (mut sections, cut) = outline::shown(reader, &at, self.rows);
        sections.retain(|section| filled && !section.no_fill || lined && !section.no_line);
        if sections.is_empty() && !(cut && (filled || lined)) {
            return Form::Nothing;
        }
        let one_d = reader.is_one_d(&at);
        let walked = outline::walk_all(&sections, size);
        let rounding = self.number(node, "Rounding").max(0.0);
        if let ([section], [Some(steps)], false, false) = (sections.as_slice(), walked.as_slice(), cut, one_d)
            // A box with no width or no height is a line, and no element that a person could take hold of.
            && !is_none(size.width.abs().min(size.height.abs()))
            && let Some(kind) = outline::named(section, steps, size, 0.0).and_then(|keys| box_kind(&keys))
        {
            return Form::Box { kind, corner: self.length(sheet, rounding), fill: filled && !section.no_fill, line: lined && !section.no_line };
        }
        let to_px = self.frame(sheet, node);
        let mut outline = Outline { parts: Vec::new(), route: None, pieces: false, rough: cut };
        let most = self.limits.max_points_each.min(MOST_POINTS);
        for (section, steps) in sections.iter().zip(walked) {
            let (fill, line) = (filled && !section.no_fill, lined && !section.no_line);
            if one_d
                && !fill
                && let Some(points) = self.route(sheet, node, section)
            {
                outline.parts.push(Part { points, closed: false, fill: false, line });
                continue;
            }
            let Some(steps) = steps else {
                outline.rough = true;
                continue;
            };
            for figure in path::figures(&outline::rounded(steps, rounding), self.length(sheet, 1.0)) {
                // A figure with two ends is not filled.
                let fill = fill && figure.closed;
                if !(fill || line) {
                    continue;
                }
                let (points, off) = path::points(&figure, to_px, most);
                outline.rough |= off > ROUGH;
                // Nothing is seen of the fill of a figure that is a line.
                let fill = fill && !path::is_flat(&points);
                if points.len() > 1 && (fill || line) {
                    outline.parts.push(Part { points, closed: figure.closed, fill, line });
                }
            }
        }
        outline.pieces = outline.parts.iter().filter(|part| part.fill).count() > 1;
        if one_d {
            outline.route = the_route(&outline.parts);
        }
        if outline.parts.is_empty() && outline.rough {
            // None of it could be read: the box it fills.
            let corners = [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0), (0.0, 1.0), (0.0, 0.0)];
            let corner = |(x, y): (f64, f64)| to_px * Point::new(x * size.width, y * size.height);
            let points = corners.map(corner).iter().map(|p| [p.x, p.y]).collect();
            outline.parts.push(Part { points, closed: true, fill: filled, line: lined });
        }
        if outline.parts.is_empty() { Form::Nothing } else { Form::Outline(outline) }
    }

    /// The route of a connector that DiaCraft keeps, as its points without the line jumps that are drawn on it. `None` for any other path.
    fn route(&self, sheet: usize, node: &Node, section: &Section) -> Option<Vec<[f64; 2]>> {
        let at = node.sheet();
        if !node.left_out.is_empty() || !self.reader.is_routed(&at) {
            return None;
        }
        let points = route_of_section(self.reader, &at, &self.reader.pose(&at), section.ix)?;
        Some(points.into_iter().map(|p| self.px(sheet, node.parent_to_page(self.reader, p))).collect())
    }

    /// The map from the frame of the shape of `node` to px.
    pub(super) fn frame(&self, sheet: usize, node: &Node) -> Affine {
        let [o, x, y] = [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0)].map(|p| self.px(sheet, node.to_page(self.reader, p)));
        Affine::new([x[0] - o[0], x[1] - o[1], y[0] - o[0], y[1] - o[1], o[0], o[1]])
    }

    /// The box of the shape of `node` before its turn, and the turn.
    pub(super) fn place(&self, sheet: usize, node: &Node) -> Place {
        let (w, h) = (self.number(node, "Width"), self.number(node, "Height"));
        let [x, y] = self.px(sheet, node.to_page(self.reader, (w / 2.0, h / 2.0)));
        let (width, height) = (self.length(sheet, w.abs()), self.length(sheet, h.abs()));
        Place { x: x - width / 2.0, y: y - height / 2.0, width, height, angle: -node.turn(self.reader) }
    }

    /// Whether the shape `key` will give an element that an arrow can hold on to: a box, a picture or a text that is on its own.
    pub(super) fn can_be_held(&mut self, key: Key) -> bool {
        if let Some(known) = self.holds.get(&key) {
            return *known;
        }
        let items = std::rc::Rc::clone(&self.items);
        let holds = self.at.get(&key).and_then(|at| items.get(*at)).is_some_and(|item| {
            !self.with_their_owner.contains(&key)
                && match self.form(item.sheet, &item.node, self.shows_foreign(&item.node, item.shape)) {
                    Form::Box { .. } | Form::Picture => true,
                    Form::Nothing => item.shape.kind != ShapeType::Group && self.shows_text(&item.node),
                    Form::Outline(_) => false,
                }
        });
        self.holds.insert(key, holds);
        holds
    }

    /// Whether a cell of the shape is not 0.
    pub(super) fn flag(&self, node: &Node, name: &str) -> bool {
        self.reader.addr_number(&node.sheet(), &CellAddr::direct(name)) != 0.0
    }
}

/// The box element of the outline that [`outline::named`] gives the keys of.
fn box_kind(keys: &[(&'static str, String)]) -> Option<BoxKind> {
    match keys.first()?.0 {
        "ellipse" => Some(BoxKind::Ellipse),
        "rounded" => Some(BoxKind::Rectangle),
        "rhombus" => Some(BoxKind::Diamond),
        _ => None,
    }
}

/// The route among the parts of a one-dimensional shape: the longest that is not filled, one with two ends before one that closes.
fn the_route(parts: &[Part]) -> Option<usize> {
    let long = |part: &Part| -> f64 {
        part.points
            .windows(2)
            .map(|pair| match pair {
                [a, b] => (b[0] - a[0]).hypot(b[1] - a[1]),
                _ => 0.0,
            })
            .sum()
    };
    let routes = parts.iter().enumerate().filter(|(_, part)| !part.fill);
    routes.map(|(at, part)| (at, (!part.closed, long(part)))).reduce(|best, next| if next.1 > best.1 { next } else { best }).map(|(at, _)| at)
}
