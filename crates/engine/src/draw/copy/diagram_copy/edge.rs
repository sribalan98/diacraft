//! A one-dimensional shape as a draw.io cell (M-OUT-EDGE): an edge with its ends, glue, route, line ends and label, or, for a shape that is glued at no end
//! and draws what an edge cannot (a curve, a closed outline, several lines), a vertex of its path's box whose stencil is the path. A one-dimensional group glued at neither end is not written here: it is a group with its members, written as any
//! two-dimensional one (`shape.rs`). An edge's text that is turned on the page is a label cell of its own, since draw.io does not turn an edge's own label.

mod phases;

use diacraft_doc::{CellAddr, Connect, Owner, RowKey, ShapeRef, SheetRef};
use diacraft_geom::kurbo::{Affine, BezPath, PathEl, Point, Rect, Size};
use diacraft_geom::{Bound, GeomRow, rules};
use diacraft_mxfile::write::{Cell, Point as Pt, Shape as Kind, number, share};
use diacraft_mxfile::write_file::LabelPlace;
use diacraft_mxfile::{MIDDLE_X, MIDDLE_Y};

use super::drawn::{self, Outline};
use super::outline::{self, Section, Step};
use super::scene::path::end_of;
use super::shape::{Mapper, Node, Place, is_boxed_line};
use super::text;
use crate::draw::rows::cubic;
use crate::draw::style::{RouteStyle, route_style};
use crate::draw::{line_glue, reading_direction};

/// The most waypoints one connector gives.
const MAX_POINTS: usize = 4_096;

/// How far from level a connector's text may be, degrees, and still be written as the edge's own label.
const LEVEL: f64 = 0.01;

/// How near, drawing units, the start of a section is to the end of the one before it where the two draw one line.
const JOINED: f64 = 1e-6;

/// The cells of a one-dimensional shape: its own, where an edge's own label sits, and the label cell of a turned text with whether it has placeholders.
pub(super) struct Cells {
    pub cell: Cell,
    pub place: Option<LabelPlace>,
    pub label: Option<(Cell, bool)>,
}

/// The path of a one-dimensional shape's shown `Geometry` sections.
struct Path {
    sections: Vec<Section>,
    /// Whether every row is a straight one.
    straight: bool,
    /// Whether the route is one DiaCraft wrote and keeps: its sections are one route, however many runs its line jumps cut it into.
    routed: bool,
}

/// How a one-dimensional group (a one-dimensional shape with members) is written.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum GroupWay {
    /// Glued at neither end: a draw.io group with its members, so that it keeps its look.
    Group,
    /// Glued at an end: an edge, which follows its ends and holds no members.
    Line,
}

impl Path {
    /// The runs that the path draws, one for each that has a leg or a curve in a section with a line or a fill, each with whether it ends where it began: a polygon or a
    /// curve that comes back to its start. A straight section that goes on where the line before it ends draws that run on.
    fn runs(&self, size: Size) -> Vec<bool> {
        let mut steps: Vec<Step> = Vec::new();
        let mut lined = false;
        for (section, walked) in self.sections.iter().zip(outline::walk_all(&self.sections, size)) {
            let Some(walked) = walked.filter(|_| !(section.no_fill && section.no_line)) else { continue };
            let goes_on = self.straight && lined && !section.no_line;
            for step in walked {
                let stays =
                    matches!(step, Step::Move(to) if goes_on && steps.last().and_then(end_of).is_some_and(|from| from.distance(to) <= JOINED));
                if !stays {
                    steps.push(step);
                }
            }
            lined = !section.no_line;
        }
        let drawn = |run: &&[Step]| run.iter().any(|step| !matches!(step, Step::Move(_) | Step::Close));
        let closed = |run: &[Step]| {
            let curved = run.iter().any(|step| matches!(step, Step::Quad(..) | Step::Cubic(..) | Step::Arc { .. }));
            has_polygon(run) || curved && run.iter().any(|step| matches!(step, Step::Close))
        };
        steps.split(|step| matches!(step, Step::Move(_))).filter(drawn).map(closed).collect()
    }

    /// Whether the path has sections and none of them has a line.
    fn has_no_line(&self) -> bool {
        !self.sections.is_empty() && self.sections.iter().all(|section| section.no_line)
    }

    /// Whether some run ends where it began.
    fn closes(&self, size: Size) -> bool {
        self.runs(size).into_iter().any(|closed| closed)
    }

    /// Whether the path draws more than one line: a route's line jumps are no second line of it.
    fn has_several_runs(&self, size: Size) -> bool {
        !self.routed && self.runs(size).len() > 1
    }
}

fn path_of(mapper: &Mapper<'_, '_>, sheet: &SheetRef) -> (Path, bool) {
    let (sections, cut) = outline::shown_for(mapper.reader, sheet, mapper.rows, mapper.is_hidden(sheet));
    let routed = mapper.reader.is_routed(sheet);
    let straight = sections.iter().flat_map(|s| &s.rows).all(|row| match row {
        GeomRow::MoveTo { .. } | GeomRow::LineTo { .. } | GeomRow::RelMoveTo { .. } | GeomRow::RelLineTo { .. } | GeomRow::PolylineTo { .. } => true,
        // The two sides of a line jump of a route DiaCraft keeps are one leg.
        GeomRow::ArcTo { .. } => routed,
        _ => false,
    });
    (Path { sections, straight, routed }, cut)
}

/// Whether a section's steps hold a run of two lines or more that is closed.
fn has_polygon(steps: &[Step]) -> bool {
    let mut legs = 0usize;
    for step in steps {
        match step {
            Step::Move(_) => legs = 0,
            Step::Line(_) => legs += 1,
            Step::Close if legs >= 2 => return true,
            _ => {}
        }
    }
    false
}

/// How the shape of `node` is written when it is a one-dimensional group, `None` for any other shape. The walk of a page (an edge leaves the members out), the cell and the glue to the shape
/// each ask, and have the same answer. An end is glued when a `Connect` row says so or holds it on a line; a glued control handle is no end.
pub(super) fn group_way(mapper: &Mapper<'_, '_>, node: &Node, shape: &diacraft_doc::Shape) -> Option<GroupWay> {
    let sheet = node.sheet();
    if !mapper.reader.is_one_d(&sheet) || mapper.reader.resolver().effective_members(node.at()).is_none_or(|members| members.is_empty()) {
        return None;
    }
    let rows = glue_rows(mapper, node, shape);
    let glued = rows.iter().any(of_an_end) || !held_ends(mapper, &sheet, &[]).is_empty();
    Some(if glued { GroupWay::Line } else { GroupWay::Group })
}

/// The `Connect` rows of `node`, none when `node.left_out` is not empty. A master's member that an instance leaves out has no `Connect` rows of its own.
fn glue_rows<'m>(mapper: &'m Mapper<'_, '_>, node: &Node, shape: &diacraft_doc::Shape) -> &'m [Connect] {
    if node.left_out.is_empty() { mapper.glue.get(&shape.id).map(Vec::as_slice).unwrap_or_default() } else { &[] }
}

/// Whether a `Connect` row is of an end of its shape, and not of a control handle.
fn of_an_end(connect: &Connect) -> bool {
    connect.from_cell.as_deref().is_none_or(|c| c.starts_with("Begin") || c.starts_with("End"))
}

/// Whether neither end of the one-dimensional shape of `node` of `sheet` is glued, to a shape or onto a line.
pub(super) fn ends_are_free(mapper: &Mapper<'_, '_>, node: &Node, sheet: &SheetRef, shape: &diacraft_doc::Shape) -> bool {
    let rows = glue_rows(mapper, node, shape);
    !rows.iter().any(of_an_end) && held_ends(mapper, sheet, rows).is_empty()
}

/// The edge or vertex of the one-dimensional shape of `place`.
pub(super) fn cell(mapper: &mut Mapper<'_, '_>, place: Place<'_, '_>, label: text::Label) -> Cells {
    let glue: Vec<Connect> = glue_rows(mapper, place.node, place.shape).to_vec();
    let held = held_ends(mapper, &place.sheet, &glue);
    let (path, cut) = path_of(mapper, &place.sheet);
    let size = Size::new(mapper.n(&place.sheet, "Width"), mapper.n(&place.sheet, "Height"));
    let glued = !glue.is_empty() || !held.is_empty();
    if is_a_vertex(glued, &path, cut, size) {
        return Cells { cell: as_vertex(mapper, place, label, &path), place: None, label: None };
    }
    // A glued end keeps the shape an edge, and an edge is one line: the others of a path of several are lost.
    if glued && path.has_several_runs(size) {
        mapper.count("drawio_write_runs_joined", place.shape);
    }
    as_edge(mapper, place, label, (&path, cut), (&glue, &held))
}

/// Whether a `Connect` row is of the begin.
fn of_begin(connect: &Connect) -> bool {
    connect.from_cell.as_deref().is_some_and(|c| c.starts_with("Begin"))
}

/// The cells of an end.
fn end_cells(begin: bool) -> (&'static str, &'static str) {
    if begin { ("BeginX", "BeginY") } else { ("EndX", "EndY") }
}

/// The ends of the one-dimensional shape of `sheet` that holds on a line, which no `Connect` row of `glue` says: whether each is the begin, and the line's `ID`.
fn held_ends(mapper: &Mapper<'_, '_>, sheet: &SheetRef, glue: &[Connect]) -> Vec<(bool, u32)> {
    [true, false]
        .into_iter()
        .filter(|begin| !glue.iter().any(|connect| of_begin(connect) == *begin))
        .filter_map(|begin| {
            let (x, y) = end_cells(begin);
            let (x, y) = (formula_at(mapper, sheet, &CellAddr::direct(x))?, formula_at(mapper, sheet, &CellAddr::direct(y))?);
            Some((begin, line_glue::held_on(&x, &y)?))
        })
        .collect()
}

/// The formula the cell at `addr` of `sheet` holds, its own or the one it inherits.
fn formula_at(mapper: &Mapper<'_, '_>, sheet: &SheetRef, addr: &CellAddr) -> Option<String> {
    mapper.reader.resolver().resolve(sheet, addr)?.formula.cell?.formula.text().map(str::to_owned)
}

/// Whether connection point `index` of `sheet` is the middle of the shape's own path, as the reader's row for a floating end on a connector is.
pub(super) fn is_middle(mapper: &Mapper<'_, '_>, sheet: &SheetRef, index: u32) -> bool {
    let at = |name: &str| formula_at(mapper, sheet, &CellAddr::in_row("Connection", None, RowKey::Ix(index), name));
    at("X").as_deref() == Some(MIDDLE_X) && at("Y").as_deref() == Some(MIDDLE_Y)
}

/// The keys of an end fixed at the shares `x` and `y` of its terminal's box, kept there and not moved to an outline.
fn fixed_keys(begin: bool, x: f64, y: f64) -> impl Iterator<Item = (&'static str, String)> {
    let keys: [&'static str; 5] =
        if begin { ["exitX", "exitY", "exitDx", "exitDy", "exitPerimeter"] } else { ["entryX", "entryY", "entryDx", "entryDy", "entryPerimeter"] };
    keys.into_iter().zip([share(x), share(y), "0".to_owned(), "0".to_owned(), "0".to_owned()])
}

/// Whether a one-dimensional shape is written as a vertex of its path's box: glued at no end, all of its path read, and a curve, a closed outline or several lines.
fn is_a_vertex(glued: bool, path: &Path, cut: bool, size: Size) -> bool {
    !glued && !cut && (!path.straight || path.closes(size) || path.has_several_runs(size))
}

/// The box (page px) the cell of the shape `id` at `at` is, when that is not the shape's own frame: glue to its points is a share of it. A one-dimensional shape is a vertex of
/// its path's box, or an edge, whose box is the box of its points (a line of no height has a box of no height, or of no width when it is upright), and a shape whose frame has no size
/// and draws past it is its path's box. The second says that it is an edge. A one-dimensional group written as a group is its own frame, as any group is, and so is a line written as a
/// box.
pub(super) fn written_box(mapper: &Mapper<'_, '_>, at: &ShapeRef, id: u32) -> Option<(Rect, bool)> {
    let node = Node::of(at.clone());
    let sheet = node.sheet();
    let shape = mapper.reader.resolver().shape(at);
    if !mapper.reader.is_one_d(&sheet) {
        return shape.and_then(|shape| frameless(mapper, &node, shape)).map(|rect| (rect, false));
    }
    if shape.is_some_and(|shape| is_boxed_line(mapper, &node, &sheet, shape) || group_way(mapper, &node, shape) == Some(GroupWay::Group)) {
        return None;
    }
    let (path, cut) = path_of(mapper, &sheet);
    let glue = mapper.glue.get(&id).map(Vec::as_slice).unwrap_or_default();
    let size = Size::new(mapper.n(&sheet, "Width"), mapper.n(&sheet, "Height"));
    if is_a_vertex(!glue.is_empty() || !held_ends(mapper, &sheet, glue).is_empty(), &path, cut, size) {
        return Some((drawn::path_box(mapper, &node, size, &path.sections).1, false));
    }
    let (points, _) = edge_points(mapper, &node, &sheet, &path, (0.0, 0.0));
    let mut points = points.into_iter().map(|p| Point::new(p.0, p.1));
    let first = points.next()?;
    Some((points.fold(Rect::from_points(first, first), |b, p| b.union_pt(p)), true))
}

/// The box of the cell of a two-dimensional shape whose frame has no size and draws past it ([`drawn::frameless_box`]).
fn frameless(mapper: &Mapper<'_, '_>, node: &Node, shape: &diacraft_doc::Shape) -> Option<Rect> {
    let sheet = node.sheet();
    let size = Size::new(mapper.n(&sheet, "Width"), mapper.n(&sheet, "Height"));
    if size.width.abs() > 1e-9 && size.height.abs() > 1e-9 {
        return None;
    }
    let (sections, cut) = outline::shown_for(mapper.reader, &sheet, mapper.rows, mapper.is_hidden(&sheet));
    if cut {
        return None;
    }
    drawn::frameless_box(mapper, node, shape, size, &sections).map(|(_, rect)| rect)
}

/// The label of the vertex of the box `rect` of a path, which is not turned: it reads as it does on the page. A level block of text is laid out where it lies; one that reads up or
/// down is `horizontal=0`; any other turn is counted. The shape's own `horizontal`, measured against its turned frame, is not it.
fn vertex_label(mapper: &mut Mapper<'_, '_>, place: &Place<'_, '_>, rect: Rect, label: &mut text::Label) {
    label.style.retain(|(key, _)| *key != "horizontal");
    if label.value.is_empty() {
        return;
    }
    match turn_of(mapper, place.node, &place.sheet) {
        None => mapper.lay_out_in(place.node, &place.sheet, rect, label),
        Some(turn) if (turn.abs() - 90.0).abs() <= LEVEL => label.style.push(("horizontal", "0".to_owned())),
        Some(_) => mapper.count("drawio_write_text_moved", place.shape),
    }
}

/// A vertex of the box of the path on the page, its path a stencil.
fn as_vertex(mapper: &mut Mapper<'_, '_>, place: Place<'_, '_>, mut label: text::Label, path: &Path) -> Cell {
    let size = Size::new(mapper.n(&place.sheet, "Width"), mapper.n(&place.sheet, "Height"));
    let (to_px, rect) = drawn::path_box(mapper, place.node, size, &path.sections);
    vertex_label(mapper, &place, rect, &mut label);
    let Place { node, id, parent, origin, shape, sheet } = place;
    let kind = Kind::Vertex { x: rect.x0 - origin.0, y: rect.y0 - origin.1, width: rect.width(), height: rect.height() };
    let (head, tail) = label.style.split_at(usize::from(label.html));
    let mut style: Vec<(&'static str, String)> = head.to_vec();
    let has_line = mapper.n(&sheet, "LinePattern") != 0.0;
    // A closed outline is filled as a two-dimensional shape is, with the renderer's rounding of its corners; an open one is not.
    let closed = path.closes(size);
    let has_fill = closed && mapper.n(&sheet, "FillPattern") != 0.0;
    let rounding = if closed { mapper.n(&sheet, "Rounding").max(0.0) } else { 0.0 };
    let outline = Outline {
        sections: &path.sections,
        walked: outline::walk_all(&path.sections, size),
        size,
        to_px: Affine::translate((-rect.x0, -rect.y0)) * to_px,
        px: (rect.width(), rect.height()),
        fill: has_fill,
        line: has_line,
        rounding,
        cut: false,
    };
    let nothing = mapper.path_stencil(shape, outline, &mut style);
    if let Some(points) = mapper.points_in(node, &sheet, shape, rect) {
        style.push(("points", points));
    }
    mapper.locks(&sheet, &mut style);
    if closed {
        mapper.fill(&sheet, shape, &path.sections, &mut style);
    } else {
        style.push(("fillColor", "none".to_owned()));
    }
    let mut effect = mapper.n(&sheet, "BeginArrow") != 0.0 || mapper.n(&sheet, "EndArrow") != 0.0;
    mapper.line(&sheet, nothing, &mut style, &mut effect);
    mapper.shadow_and_effects(&sheet, shape, &mut style, effect);
    if !tail.iter().any(|(key, _)| *key == "whiteSpace") {
        style.push(("whiteSpace", "wrap".to_owned()));
    }
    style.extend_from_slice(tail);
    Cell { id, parent, label: label.value, style, link: None, shape: kind }
}

/// The points of an edge in px less `origin`: its route's points, the first and last where the begin and end cells say, or the two ends alone; and whether the route was not all
/// written.
fn edge_points(mapper: &Mapper<'_, '_>, node: &Node, sheet: &SheetRef, path: &Path, origin: Pt) -> (Vec<Pt>, bool) {
    let reader = mapper.reader;
    let curved = mapper.n(sheet, "ConLineRouteExt") == 2.0;
    let (mut points, short) = route_points(mapper, node, sheet, path, curved, origin);
    // The ends are where the begin and the end cells say.
    let ends = [("BeginX", "BeginY"), ("EndX", "EndY")]
        .map(|(x, y)| mapper.px(node.parent_to_page(reader, (mapper.n(sheet, x), mapper.n(sheet, y))), origin));
    if points.len() < 2 {
        points = ends.to_vec();
    } else {
        if let Some(first) = points.first_mut() {
            *first = ends[0];
        }
        if let Some(last) = points.last_mut() {
            *last = ends[1];
        }
    }
    (points, short)
}

/// Whether the connector of `sheet` draws at right angles: its own `ShapeRouteStyle` or, where that is 0, the page's `RouteStyle` is neither straight (2)
/// nor centre to centre (16). `ConLineRouteExt` 1 says nothing of it: the Connectors menu writes 1 on a right-angle connector and on a straight one alike (and the draw.io reader on
/// both), and 2 is a curve, which the caller has taken out.
fn draws_right_angles(mapper: &Mapper<'_, '_>, node: &Node, sheet: &SheetRef) -> bool {
    // A shape of a master has no page of its own: the style the page's cell would give is the default, right angle.
    let page = match node.at().owner {
        Owner::Page(page) => page,
        Owner::Master(_) => 0,
    };
    !matches!(route_style(mapper.reader, page, sheet), RouteStyle::Straight | RouteStyle::CentreToCentre)
}

/// Whether a route has a bend: leaving out repeated points, a point of it is more than 1/100 px off the line through the point before it and the one after it, or the route turns back
/// on itself.
fn has_bends(points: &[Pt]) -> bool {
    let mut kept: Vec<Pt> = Vec::with_capacity(points.len());
    for &p in points {
        if kept.last().is_none_or(|q| (q.0 - p.0).abs() >= 0.01 || (q.1 - p.1).abs() >= 0.01) {
            kept.push(p);
        }
    }
    kept.windows(3).any(|w| {
        let (u, v) = ((w[1].0 - w[0].0, w[1].1 - w[0].1), (w[2].0 - w[1].0, w[2].1 - w[1].1));
        let (cross, dot, length) = (u.0 * v.1 - u.1 * v.0, u.0 * v.0 + u.1 * v.1, u.0.hypot(u.1));
        // `length` is not 0: a repeat was left out. A point off the line is `cross / length` px away from it.
        !(cross.abs() / length <= 0.01 && dot >= 0.0)
    })
}

/// The edge of a one-dimensional shape. `cut` says that some of its `Geometry` was past what is read. `glue` are its `Connect` rows, and `held` its ends that
/// holds on lines.
fn as_edge(
    mapper: &mut Mapper<'_, '_>,
    place: Place<'_, '_>,
    mut label: text::Label,
    (path, cut): (&Path, bool),
    (glue, held): (&[Connect], &[(bool, u32)]),
) -> Cells {
    let (points, short) = edge_points(mapper, place.node, &place.sheet, path, place.origin);
    if cut || short {
        mapper.count("drawio_write_route_cut", place.shape);
    }
    let waypoints: Vec<Pt> = points.get(1..points.len().saturating_sub(1)).map(<[Pt]>::to_vec).unwrap_or_default();
    // A quarter turn of a connector's text is its heading, never draw.io's `horizontal`, which would turn the label again.
    let style = phases::edge_style(mapper, &place, &mut label, &points, (glue, held), !cut && path.has_no_line());
    // `edge_points` gives the two ends at the least.
    phases::edge_cells(mapper, place, label, (&points, waypoints), style)
}

/// draw.io's `rotation` for the text of the connector of `sheet`, degrees clockwise held to just over -180 up to 180, or `None` for a text that lies level on the page.
fn turn_of(mapper: &Mapper<'_, '_>, node: &Node, sheet: &SheetRef) -> Option<f64> {
    let reader = mapper.reader;
    let (dx, dy) = reading_direction(reader.resolver(), reader.worked(), sheet, node.flips(reader));
    let (from, to) = (node.to_page(reader, (0.0, 0.0)), node.to_page(reader, (dx, dy)));
    let heading = (to.1 - from.1).atan2(to.0 - from.0).to_degrees();
    let level = !heading.is_finite() || heading.abs() <= LEVEL;
    (!level).then(|| clockwise(heading))
}

/// draw.io's `rotation` for the heading `degrees` on the page, which the model takes counterclockwise with y up: clockwise, to a hundredth, held to just over -180 up to 180.
pub(super) fn clockwise(degrees: f64) -> f64 {
    let rotation = ((-degrees * 100.0).round() / 100.0).rem_euclid(360.0);
    if rotation > 180.0 { rotation - 360.0 } else { rotation }
}

/// The points of the path in px: a straight route's own vertices (a line jump's two sides one leg), a curve's control points; and whether some of them were not written, past
/// [`MAX_POINTS`] or past what the path may be built of.
fn route_points(mapper: &Mapper<'_, '_>, node: &Node, sheet: &SheetRef, path: &Path, curved: bool, origin: Pt) -> (Vec<Pt>, bool) {
    let reader = mapper.reader;
    // The first section that has a line: what has none is not what the connector shows.
    let first = path.sections.iter().position(|section| !section.no_line).unwrap_or(0);
    let Some(section) = path.sections.get(first) else { return (Vec::new(), false) };
    let size = Size::new(mapper.n(sheet, "Width"), mapper.n(sheet, "Height"));
    let to = |p: (f64, f64)| mapper.px(node.to_page(reader, p), origin);
    let mut local: Vec<(f64, f64)> = Vec::new();
    let mut short = false;
    if curved {
        (local, short) = control_points(&section.rows, size);
        // A curve made is written with its route's points, through which the other program draws its own curve.
        if let Some(route) = cubic::route_of(&local) {
            local = route;
        }
    } else if path.straight && node.left_out.is_empty() && section.rows.iter().any(|r| matches!(r, GeomRow::ArcTo { .. })) {
        // A route with line jumps: the vertices the route passes through, without the jumps. The section is the shown one, as drawn.
        if let Some(parent_frame) = crate::draw::hand::route_of_section(reader, sheet, &reader.pose(sheet), section.ix) {
            return (parent_frame.into_iter().map(|p| mapper.px(node.parent_to_page(reader, p), origin)).collect(), false);
        }
    }
    if local.is_empty() && path.straight {
        let (points, unbuilt) = built_points(&section.rows, size);
        local = points;
        short |= unbuilt;
        // The sections that go on where the line ends are the rest of it.
        for next in path.sections.iter().skip(first + 1).filter(|section| !section.no_line) {
            let (more, unbuilt) = built_points(&next.rows, size);
            let goes_on = local.last().zip(more.first()).is_some_and(|(a, b)| (a.0 - b.0).hypot(a.1 - b.1) <= JOINED);
            if !goes_on || local.len() > MAX_POINTS {
                break;
            }
            short |= unbuilt;
            local.extend(more.into_iter().skip(1));
        }
    } else if local.is_empty() {
        // A curve's rows give its through points.
        local = section.rows.iter().filter_map(end_of_row).collect();
    }
    short |= local.len() > MAX_POINTS;
    local.truncate(MAX_POINTS);
    (local.into_iter().map(to).collect(), short)
}

/// The points of the path that straight `rows` draw, in drawing units, and whether it could not be built within the bound.
fn built_points(rows: &[GeomRow], size: Size) -> (Vec<(f64, f64)>, bool) {
    let bound = Bound { path_elements: MAX_POINTS * 2, ..Bound::default() };
    let built = diacraft_geom::build_paths_bounded(rows, size, rules::FILL_RUN_JOIN, bound);
    let unbuilt = built.is_err();
    let stroke: BezPath = built.map(|b| b.stroke).unwrap_or_default();
    let points = stroke.elements().iter().filter_map(|el| match *el {
        PathEl::MoveTo(p) | PathEl::LineTo(p) | PathEl::QuadTo(_, p) | PathEl::CurveTo(_, _, p) => Some((p.x, p.y)),
        PathEl::ClosePath => None,
    });
    (points.collect(), unbuilt)
}

/// The point a row ends at, for the rows that have one.
fn end_of_row(row: &GeomRow) -> Option<(f64, f64)> {
    match *row {
        GeomRow::MoveTo { x, y }
        | GeomRow::LineTo { x, y }
        | GeomRow::ArcTo { x, y, .. }
        | GeomRow::EllipticalArcTo { x, y, .. }
        | GeomRow::PolylineTo { x, y, .. }
        | GeomRow::NurbsTo { x, y, .. }
        | GeomRow::SplineStart { x, y, .. }
        | GeomRow::SplineKnot { x, y, .. } => Some((x, y)),
        _ => None,
    }
}

/// The control points of a curved route: the first row's point, each `NURBSTo`'s constructor points and its end; at most [`MAX_POINTS`] of them, all rows together; and whether some
/// were left out.
fn control_points(rows: &[GeomRow], size: Size) -> (Vec<(f64, f64)>, bool) {
    let mut out = Vec::new();
    let mut left_out = false;
    for row in rows {
        let room = MAX_POINTS.saturating_sub(out.len());
        if room == 0 {
            left_out |= end_of_row(row).is_some();
            break;
        }
        match row {
            GeomRow::NurbsTo { x, y, nurbs: Some(nurbs), .. } => {
                left_out |= nurbs.points.len() >= room;
                for point in nurbs.points.iter().take(room) {
                    let px = if nurbs.x_is_share { point.x * size.width } else { point.x };
                    let py = if nurbs.y_is_share { point.y * size.height } else { point.y };
                    out.push((px, py));
                }
                if out.len() < MAX_POINTS {
                    out.push((*x, *y));
                }
            }
            other => out.extend(end_of_row(other)),
        }
    }
    (out, left_out)
}

/// The marks of the two ends, their sizes in px.
fn line_ends(mapper: &mut Mapper<'_, '_>, sheet: &SheetRef, shape: &diacraft_doc::Shape, style: &mut Vec<(&'static str, String)>) {
    let weight = mapper.n(sheet, "LineWeight");
    for (cell, size_cell, mark, fill, size_key) in
        [("BeginArrow", "BeginArrowSize", "startArrow", "startFill", "startSize"), ("EndArrow", "EndArrowSize", "endArrow", "endFill", "endSize")]
    {
        let end = mapper.n(sheet, cell);
        let (name, filled) = super::arrow(end);
        if !super::has_mark(end) {
            mapper.count("drawio_write_line_end_approximated", shape);
        }
        style.push((mark, name.to_owned()));
        if !filled {
            style.push((fill, "0".to_owned()));
        }
        if name != "none" {
            let class = if mapper.reader.is_set(sheet, &CellAddr::direct(size_cell)) { mapper.n(sheet, size_cell) } else { 2.0 };
            style.push((size_key, number(mark_size(class, weight))));
        }
    }
}

/// The px of `startSize` or `endSize` that is read back as the size class `class` on a line of `weight` inches (backwards).
#[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "the class is rounded and clamped to 0 to 6")]
pub(super) fn mark_size(class: f64, weight: f64) -> f64 {
    const BASES: [f64; 7] = [0.020, 0.025, 0.035, 0.045, 0.055, 0.125, 0.25];
    let class = if class.is_finite() { class.round().clamp(0.0, 6.0) as usize } else { 2 };
    let base = BASES.get(class).copied().unwrap_or(0.035);
    let weight = if weight.is_finite() { weight.max(0.0) } else { 0.01 };
    200.0 * base + 100.0 * weight
}

/// Where the centre of a connector's label is on its drawn path: the fraction of the path to its nearest point, and how far to the left of the way of travel it stands.
fn label_place(mapper: &Mapper<'_, '_>, node: &Node, sheet: &SheetRef, points: &[Pt], origin: Pt) -> Option<LabelPlace> {
    let reader = mapper.reader;
    let own = |name: &str, size: &str| {
        if reader.is_set(sheet, &CellAddr::direct(name)) { mapper.n(sheet, name) } else { mapper.n(sheet, size) * 0.5 }
    };
    let centre = mapper.px(node.to_page(reader, (own("TxtPinX", "Width"), own("TxtPinY", "Height"))), origin);
    let (f, d, offset) = nearest(points, centre)?;
    let (x, y) = (2.0 * f - 1.0, d);
    let place = LabelPlace { x, y, dx: offset.0, dy: offset.1 };
    // What the writer writes as 0: the place along the path with four decimals, a length with two.
    let nothing = |v: f64, places: f64| (v * places).round() == 0.0;
    let lengths = [place.y, place.dx, place.dy];
    (!(nothing(place.x, 10_000.0) && lengths.into_iter().all(|v| nothing(v, 100.0)))).then_some(place)
}

/// The nearest point of the polyline `points` to `at`: the fraction of its length to it (0 to 1), the signed distance of `at` from it, positive to the left of the way of travel
/// (the normal), and the offset left over where the path has no length. `None` for no point at all.
pub(super) fn nearest(points: &[Pt], at: Pt) -> Option<(f64, f64, Pt)> {
    let first = *points.first()?;
    let total: f64 = points.windows(2).filter_map(|w| Some((w.get(1)?.0 - w.first()?.0).hypot(w.get(1)?.1 - w.first()?.1))).sum();
    if !(total.is_finite() && total > 1e-9) {
        return Some((0.5, 0.0, (at.0 - first.0, at.1 - first.1)));
    }
    let mut best: Option<(f64, f64, f64)> = None;
    let mut before = 0.0;
    for pair in points.windows(2) {
        let (Some(a), Some(b)) = (pair.first(), pair.get(1)) else { continue };
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let length = dx.hypot(dy);
        if length.is_nan() || length <= 1e-9 {
            continue;
        }
        let t = (((at.0 - a.0) * dx + (at.1 - a.1) * dy) / (length * length)).clamp(0.0, 1.0);
        let q = (a.0 + dx * t, a.1 + dy * t);
        let away = (at.0 - q.0).hypot(at.1 - q.1);
        if best.is_none_or(|(gap, _, _)| away < gap) {
            // The normal to the left of travel, y down: (dy, -dx) / length.
            let side = ((at.0 - q.0) * dy - (at.1 - q.1) * dx) / length;
            best = Some((away, (before + length * t) / total, side));
        }
        before += length;
    }
    best.map(|(_, f, d)| (f.clamp(0.0, 1.0), d, (0.0, 0.0)))
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/engine/src/draw/copy/diagram_copy/edge/tests.rs"]
mod tests;

#[cfg(kani)]
#[path = "../../../../../../kani-tests/crates/engine/src/draw/copy/diagram_copy/edge/kani_proofs.rs"]
mod kani_proofs;
