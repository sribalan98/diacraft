//! The connectors of a page: each flow an instance of its master, glued to the whole of what is at its ends, along the file's path or routed.

use std::sync::Arc;

use diacraft_bpmn::model::{End, Frame, Link, LinkKind, Page, Point};
use diacraft_doc::{Cell, Connect, Connects, Document, Links, Rows, Shape, Text, TextPart, Value};
use diacraft_sheetxml::model::SharedUnits;
use kurbo::BezPath;

use super::grid::Frames;
use super::pools::common;
use super::rows;
use crate::draw::container::swimlane::Created;
use crate::draw::{Beside, EndGlue, ImportedEnd, TextExtent, imported_line, page_mut};
use crate::graphpage::arrange::{Drawn, Named};
use crate::graphpage::cells::put;
use crate::graphpage::instances::{Instances, Unmade};
use crate::graphpage::lettering::{Letters, Ruler, letters_height, paragraphs, set_edge_block};
use crate::graphpage::node::{Bundles, Place, between, facing};
use crate::graphpage::parted::parted;
use crate::graphpage::path::{self, SAME, append, follow_width, half_way, place_text};
use crate::graphpage::{LABEL_SPACE, Meter, NoMemory};
use crate::stencil::{length, plain};

/// What the model holds for a connector beside its texts and its path, and for each point of a path.
const LINK_BYTES: usize = 65_536;
const POINT_BYTES: usize = 2_048;

/// How often the model holds each text of a connector.
const TEXT_COPIES: usize = 4;

/// The setting of a path made by hand, which a route made anew does not replace.
const BY_HAND: f64 = 3.0;

/// The size of a connector's text, in points, as its master sets it, and how its arrowhead is drawn: its number, its size class and the weight of the line in inches.
const TEXT_POINTS: f64 = 8.0;
const ARROW: (i64, i64, f64) = (4, 2, 0.01);

/// What the ends of the connectors are at.
pub(super) struct Ends<'a> {
    pub(super) frames: &'a Frames,
    pub(super) pools: &'a [Created],
    pub(super) nodes: &'a [u32],
}

/// The connectors made, for the arranging of the page.
#[derive(Debug, Default)]
pub(super) struct Made {
    /// The `ID` of each connector, in the order of the page's list.
    pub(super) ids: Vec<u32>,
    /// Where the first of them is in the page's list of shapes.
    pub(super) first: usize,
    pub(super) unrouted: Vec<u32>,
    pub(super) texts: Vec<TextExtent>,
    pub(super) bundles: Bundles,
    /// The connectors with an end on another: the place of the one, which end, and the place of the other.
    pub(super) on_links: Vec<(usize, bool, usize)>,
}

impl Ends<'_> {
    /// The shape `end` is glued to, and its box. `None` for an end at nothing that holds glue.
    fn shape(&self, end: End) -> Option<(u32, Frame)> {
        match end {
            End::Node(node) => self.nodes.get(node).copied().zip(self.frames.nodes.get(node).copied()),
            End::Pool(pool) => self.pools.get(pool).map(|made| made.frame).zip(self.frames.pools.get(pool).map(|pool| pool.frame)),
            End::Lane { pool, lane } => {
                let id = self.pools.get(pool).and_then(|made| made.lanes.get(lane)).copied();
                id.zip(self.frames.pools.get(pool).and_then(|pool| pool.lane(lane)))
            }
            End::Link(_) | End::Free => None,
        }
    }
}

/// The size of the text of a connector, in inches.
fn measured(ruler: &mut Ruler, text: &str) -> (f64, f64) {
    ruler.size(&paragraphs(text), &Letters { size: TEXT_POINTS, ..Letters::USUAL })
}

/// The least space between two columns in which the name of every sequence flow fits, between the steps and clear of the arrowhead.
pub(super) fn way(page: &Page) -> f64 {
    let reach = diacraft_render::line_end_reach(ARROW.0, ARROW.1, ARROW.2);
    let mut ruler = Ruler::new();
    let named = page.links.iter().filter(|link| matches!(link.kind, LinkKind::Sequence(_)) && !link.label.text.is_empty() && link.from != link.to);
    let names = named.map(|link| {
        let (width, height) = measured(&mut ruler, &link.label.text);
        Named { id: 0, size: (width, letters_height(height, TEXT_POINTS)), reach }
    });
    Drawn { names: names.collect(), ..Drawn::default() }.way(true)
}

/// Charges `meter` for all the connectors of `page`, before one of them is made.
pub(super) fn charge(page: &Page, meter: &mut Meter) -> Result<(), NoMemory> {
    page.links.iter().try_for_each(|link| {
        let label = &link.label;
        let texts = [&label.id, &label.name, &label.documentation, &label.text].iter().map(|text| text.len()).fold(0, usize::saturating_add);
        let points = link.path.len().saturating_mul(POINT_BYTES);
        meter.charge(LINK_BYTES.saturating_add(points).saturating_add(texts.saturating_mul(TEXT_COPIES)))
    })
}

/// Puts the connectors of `page` on the page `id`, in front of its shapes, what one has like another before it as one allocation. [`charge`] has charged for them.
pub(super) fn make(doc: &mut Document, id: u32, page: &Page, ends: &Ends<'_>, given: &mut Instances, meter: &mut Meter) -> Result<Made, Unmade> {
    let mut made = Made { first: doc.page(id).map_or(0, |page| page.shapes.len()), ..Made::default() };
    let mut ruler = Ruler::new();
    let mut glue: Vec<Connect> = Vec::new();
    let mut units = SharedUnits::default();
    for (at, link) in page.links.iter().enumerate() {
        let label = &link.label;
        let shape_id = given.next_id()?;
        let (begin, finish) = (ends.shape(link.from), ends.shape(link.to));
        let path = parted(&link.path);
        let (from, to) = places(link, &path, begin, finish);
        let whole = |end: Option<(u32, Frame)>| end.map(|(shape, _)| EndGlue::Whole { shape });
        let (mut shape, rows) = imported_line(shape_id, (whole(begin), from), (whole(finish), to));
        given.become_one(doc, meter, &mut shape, rows::link_master(link.kind))?;
        dress(&mut shape, link);
        draw_path(&mut shape, from, to, &path);
        if !label.text.is_empty() {
            let size = write_text(&mut shape, link, (from, to), &mut ruler);
            // The page holds the margins of the text block too.
            let block = (size.0 + 2.0 * LABEL_SPACE.0, size.1 + 2.0 * LABEL_SPACE.1);
            made.texts.push(TextExtent { place: made.first.saturating_add(at), size: block });
        }
        if link.path.is_empty() {
            made.unrouted.push(shape_id);
            if let (Some(begin), Some(finish)) = (whole(begin), whole(finish)) {
                let spots = between([ImportedEnd { glue: begin, at: from }, ImportedEnd { glue: finish, at: to }]);
                let size = if label.text.is_empty() { (0.0, 0.0) } else { measured(&mut ruler, &label.text) };
                made.bundles.entry(spots).or_default().push(Beside { id: shape_id, label: size });
            }
        }
        made.on_links.extend([(link.from, true), (link.to, false)].into_iter().filter_map(|(end, is_begin)| match end {
            End::Link(other) => Some((at, is_begin, other)),
            _ => None,
        }));
        glue.extend(rows);
        made.ids.push(shape_id);
        let mut shape = Arc::new(shape);
        units.share(&mut shape);
        page_mut(doc, id).ok_or(NoMemory)?.push_shape(shape);
    }
    if let Some(held) = page_mut(doc, id) {
        held.connects = Connects::from_vec(glue);
    }
    Ok(made)
}

/// Where a connector begins and ends before it is routed: at the ends of `path`, the file's, or on the sides that its two shapes turn to each other.
fn places(link: &Link, path: &[Point], begin: Option<(u32, Frame)>, finish: Option<(u32, Frame)>) -> (Point, Point) {
    if let (Some(first), Some(last)) = (path.first(), path.last()) {
        return (*first, *last);
    }
    let place = |end: Option<(u32, Frame)>| end.map(|(_, frame)| Place { centre: frame.centre, size: frame.size });
    match (place(begin), place(finish)) {
        (Some(from), Some(to)) => facing(&from, &to, link.from == link.to),
        // The free end is put on the other connector once that has its route.
        (Some(one), None) | (None, Some(one)) => (one.centre, one.centre),
        (None, None) => ((0.0, 0.0), (0.0, 0.0)),
    }
}

/// Lets `shape`, made as the connector tool makes one, take its look from its master, and gives it the Shape Data of `link`.
fn dress(shape: &mut Shape, link: &Link) {
    let sheet = Arc::make_mut(&mut shape.sheet);
    // What the tool writes for a connector with no master hides the master's: its arrowhead, its see-through inside, whether it may be split, and its styles.
    for name in ["EndArrow", "FillPattern", "ShapeSplittable"] {
        sheet.cells.remove(name);
    }
    sheet.links = Links::default();
    if link.path.is_empty() {
        put(sheet, "ShapeRouteStyle", plain(1.0));
        put(sheet, "ConLineRouteExt", plain(1.0));
    } else {
        put(sheet, "ConFixedCode", plain(BY_HAND));
    }
    let mut data = common(&link.label);
    data.extend(rows::of_link(link.kind));
    rows::write(sheet, &data);
}

/// Draws `shape` from `from` to `to`, along `points` when the file gives a path.
fn draw_path(shape: &mut Shape, from: Point, to: Point, points: &[Point]) {
    let frame = path::Frame::between(from, to);
    let Some(rows) = path::rows(shape) else { return };
    append(rows, "MoveTo", (0.0, 0.0));
    let mut pen = from;
    // A point the path stands still at draws nothing.
    for point in points.iter().skip(1) {
        if (point.0 - pen.0).hypot(point.1 - pen.1) > SAME {
            append(rows, "LineTo", frame.local(*point));
            pen = *point;
        }
    }
    if rows.len() < 2 {
        append(rows, "LineTo", (frame.width, 0.0));
    }
    follow_width(rows, frame.width);
}

/// Lays the connector `shape` straight from `from` to `to`, as a path from a file lies, with its text half way along it.
pub(super) fn lay_straight(shape: &mut Shape, from: Point, to: Point) {
    let sheet = Arc::make_mut(&mut shape.sheet);
    for (name, value) in [("BeginX", from.0), ("BeginY", from.1), ("EndX", to.0), ("EndY", to.1)] {
        // The glue's formula stays, and its value is the place.
        let held = sheet.cells.get(name).cloned().unwrap_or_default();
        put(sheet, name, Cell { value: length(value).value, ..held });
    }
    for name in ["ShapeRouteStyle", "ConLineRouteExt"] {
        sheet.cells.remove(name);
    }
    put(sheet, "ConFixedCode", plain(BY_HAND));
    if let Some(rows) = path::rows(shape) {
        *rows = Rows::default();
    }
    draw_path(shape, from, to, &[]);
    if shape.text.is_some() {
        place_text(shape, &path::Frame::between(from, to), ((from.0 + to.0) / 2.0, (from.1 + to.1) / 2.0), true);
    }
}

/// Gives the connector its name, upright, half way along the file's path when it has one. → how large the text is, in inches.
fn write_text(shape: &mut Shape, link: &Link, (from, to): (Point, Point), ruler: &mut Ruler) -> (f64, f64) {
    let text = &link.label.text;
    shape.text = Some(Arc::new(Text { parts: vec![TextPart::Chars(Arc::clone(text))], ..Text::default() }));
    if let Some((first, rest)) = link.path.split_first() {
        let mut drawn = BezPath::new();
        drawn.move_to(*first);
        rest.iter().for_each(|point| drawn.line_to(*point));
        place_text(shape, &path::Frame::between(from, to), half_way(&drawn).unwrap_or(*first), true);
    }
    set_edge_block(shape);
    measured(ruler, text)
}

/// The middle of the path that `shape`, a connector of the page, has now.
pub(super) fn middle(shape: &Shape) -> Option<Point> {
    let number = |cell: Option<&diacraft_doc::Cell>| cell.and_then(|cell| cell.value.as_ref()).and_then(Value::number);
    let cell = |name: &str| number(shape.sheet.cell(name));
    let (from, to) = ((cell("BeginX")?, cell("BeginY")?), (cell("EndX")?, cell("EndY")?));
    let geometry = shape.sheet.sections.iter().find(|section| section.name.as_str() == "Geometry")?;
    let mut drawn = BezPath::new();
    for row in geometry.rows.iter() {
        let Some(point) = number(row.cells.get("X")).zip(number(row.cells.get("Y"))) else { continue };
        if drawn.elements().is_empty() { drawn.move_to(point) } else { drawn.line_to(point) }
    }
    // The path is in the frame of the connector, which lies along the line between its ends.
    let angle = (to.1 - from.1).atan2(to.0 - from.0);
    let (x, y) = half_way(&drawn)?;
    Some((from.0 + x * angle.cos() - y * angle.sin(), from.1 + x * angle.sin() + y * angle.cos()))
}
