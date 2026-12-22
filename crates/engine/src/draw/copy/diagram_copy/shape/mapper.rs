//! What the walk of a page keeps while it maps the shapes.

mod paint;
mod phases;

pub(in crate::draw::copy::diagram_copy) use self::paint::{gradient_stops, paint, paint_at};

use super::super::PX;
use super::super::data;
use super::super::edge;
use super::super::outline;
use super::super::outline::Section;
use super::super::outline::Step;
use super::super::picture;
use super::super::text;
use super::super::tied;
use super::Node;
use crate::draw::Problem;
use crate::draw::read::Reader;
use crate::draw::route::P;
use crate::drawiofile::Written;
use crate::shown;
use diacraft_doc::CellAddr;
use diacraft_doc::Connect;
use diacraft_doc::Member;
use diacraft_doc::RowKey;
use diacraft_doc::SectionKey;
use diacraft_doc::Shape;
use diacraft_doc::ShapeRef;
use diacraft_doc::ShapeType;
use diacraft_doc::SheetRef;
use diacraft_geom::kurbo::Rect;
use diacraft_geom::kurbo::Size;
use diacraft_mxfile::library;
use diacraft_mxfile::write::Cell;
use diacraft_mxfile::write::number;
use diacraft_mxfile::write::share;
use diacraft_mxfile::write_file::FileCell;
use diacraft_mxfile::write_file::Wrapper;
use std::cell::RefCell;
use std::collections::HashMap;
use std::collections::HashSet;
use std::sync::Arc;

/// The longest a case of the summary is, in characters.
const CASE_CHARS: usize = 120;

/// The lock cells that together lock a shape.
const LOCK_CELLS: [&str; 8] = ["LockMoveX", "LockMoveY", "LockWidth", "LockHeight", "LockRotate", "LockDelete", "LockTextEdit", "LockSelect"];

/// What the walk of a page keeps while it maps the shapes.
pub(in crate::draw::copy::diagram_copy) struct Mapper<'a, 'd> {
    pub reader: &'a Reader<'d>,
    /// The page's height in its drawing units.
    pub height: f64,
    /// The cell id of each shape written, by its `ID`.
    pub ids: HashMap<u32, String>,
    /// Where each shape of the page is, by its `ID`: found in one walk of the page, and not once for each shape a command names.
    pub refs: HashMap<u32, ShapeRef>,
    /// The `Connect` rows of the page whose connector is written, by the connector's `ID`: one pass over the page's rows.
    pub glue: HashMap<u32, Vec<Connect>>,
    /// The shapes a `Connect` row of the page ends on.
    pub glued_to: HashSet<u32>,
    /// For each shape glued to, the box its cell is when that is not its own frame, and whether it is an edge ([`edge::written_box`]), found once.
    pub boxes: HashMap<u32, Option<(Rect, bool)>>,
    /// The cell id of each page written, by its `ID`.
    pub page_ids: data::PageIds,
    pub pictures: picture::Pictures<'d>,
    pub written: Written,
    /// The `Geometry` rows the write may still read.
    pub rows: &'a outline::RowBudget,
    /// The `Connection` rows the write may still read.
    pub point_rows: &'a outline::RowBudget,
    /// The `Prop` rows the write may still read.
    pub data_rows: &'a outline::RowBudget,
    /// Whether each shape looked at is hidden, by where it stands, with the depth at which that answer holds.
    pub hidden: RefCell<HashMap<ShapeRef, (bool, usize)>>,
}

/// Where a cell is placed and what it is.
pub(in crate::draw::copy::diagram_copy) struct Place<'n, 'd> {
    pub node: &'n Node,
    pub id: String,
    pub parent: String,
    pub origin: P,
    pub shape: &'d Arc<Shape>,
    pub sheet: SheetRef,
}

/// A shape's own cell, where its connector label sits and whether it shows.
pub(in crate::draw::copy::diagram_copy) type Drawn = (Cell, Option<diacraft_mxfile::write_file::LabelPlace>, bool);

impl<'a, 'd> Mapper<'a, 'd> {
    pub(in crate::draw::copy::diagram_copy) fn n(&self, sheet: &SheetRef, name: &str) -> f64 {
        let n = self.reader.number(sheet, name);
        if n.is_finite() { n } else { 0.0 }
    }

    /// A point of the page in px, y down from the page's top, less `origin`.
    pub(in crate::draw::copy::diagram_copy) fn px(&self, p: P, origin: P) -> P {
        (p.0 * PX - origin.0, (self.height - p.1) * PX - origin.1)
    }

    /// What names a shape in the summary: its name, or `Sheet.<ID>`.
    pub(in crate::draw::copy::diagram_copy) fn case(&self, shape: &Shape) -> String {
        let name = shape.name.as_deref().filter(|n| !n.is_empty()).or_else(|| shape.name_u.as_deref().filter(|n| !n.is_empty()));
        name.map_or_else(|| format!("Sheet.{}", shape.id), |n| shown(n, CASE_CHARS))
    }

    /// Counts one case of `class` for `shape`.
    pub(in crate::draw::copy::diagram_copy) fn count(&mut self, class: &'static str, shape: &Shape) {
        let case = self.case(shape);
        self.written.note(class, || case);
    }

    /// The cell of the shape of `node`, with the id `id` and the parent `parent`, its place measured from `origin` (px), and the label cell that follows it for a connector
    /// whose text is turned on the page. A label tied to a connector's route is that connector's label cell and has its parent instead ([`tied`]).
    pub(in crate::draw::copy::diagram_copy) fn cell(
        &mut self,
        node: &Node,
        id: String,
        parent: String,
        origin: P,
    ) -> Result<(FileCell, Option<FileCell>), Problem> {
        let reader = self.reader;
        let sheet = node.sheet();
        let shape: &'d Arc<Shape> = reader.resolver().shape(node.at()).ok_or_else(|| Problem::failed("a shape of the page is not in the drawing"))?;
        let (wrapper, link, props) = data::wrapper(reader, node.at(), &self.page_ids, &mut self.written, self.data_rows)?;
        // A one-dimensional group glued at neither end is a group, written and its text placed as any group's, and a draw.io arrow that is a line here is a box again; every other
        // one-dimensional shape is a line.
        let way = edge::group_way(self, node, shape);
        let boxed = is_boxed_line(self, node, &sheet, shape).then(|| node.boxed());
        let one_d = boxed.is_none() && reader.is_one_d(&sheet) && way != Some(edge::GroupWay::Group);
        let node = boxed.as_ref().unwrap_or(node);
        let wrapped = link.is_some() || wrapper != Wrapper::default();
        let tied = (!one_d && way.is_none()).then(|| tied::of(self, node, shape, wrapped)).flatten();
        // An annotation that was opened turned by a `direction` is written by its name with it, and its box, turn and flips said against it.
        let turned = if one_d || tied.is_some() { None } else { self.turned_node(node, &sheet, shape) };
        let node = turned.as_ref().unwrap_or(node);
        // A label cell's text is placed as a connector's: its box does not hold it as a shape's does.
        let hidden = self.is_hidden(&sheet);
        let label = text::label(reader, node, &props, one_d || tied.is_some(), &mut self.written, hidden);
        self.count_losses(&sheet, shape);
        if way == Some(edge::GroupWay::Line) {
            self.count("drawio_write_group_as_line", shape);
        }
        let place = Place { node, id, parent, origin, shape, sheet };
        let ((mut cell, label_place, visible), text_cell) = match tied {
            Some(tied) => (self.tied_label(place, label, tied), None),
            None if one_d => self.one_d(place, label),
            None => (self.two_d(place, label), None),
        };
        cell.link = link;
        let text_cell = text_cell.map(|(cell, placeholders)| FileCell {
            cell,
            wrapper: Wrapper { placeholders, ..Wrapper::default() },
            label_place: None,
            visible: true,
        });
        Ok((FileCell { cell, wrapper, label_place, visible }, text_cell))
    }

    /// The losses a shape is counted for, whatever it is: behaviour, protection the file has no place for, and a container or list.
    fn count_losses(&mut self, sheet: &SheetRef, shape: &Shape) {
        if self.has_behaviour(sheet) {
            self.count("drawio_write_behaviour_dropped", shape);
        }
        if other_locks(self, sheet) {
            self.count("drawio_write_lock_dropped", shape);
        }
        let structure = CellAddr::in_row("User", None, RowKey::name("msvStructureType"), "Value");
        let kind = self.reader.resolver().resolve(sheet, &structure).and_then(|found| self.reader.worked().text_of(sheet, &structure, &found));
        if kind.is_some_and(|t| matches!(t.trim(), "Container" | "List")) {
            self.count("drawio_write_container_flattened", shape);
        }
    }

    fn has_behaviour(&self, sheet: &SheetRef) -> bool {
        let rows = |name: &str| match self.reader.resolver().effective_rows_within(sheet, &SectionKey::new(name, None), 1) {
            Some(Ok(rows)) => !rows.is_empty(),
            Some(Err(_)) => true,
            None => false,
        };
        rows("Actions") || rows("Control") || rows("ActionTag") || double_click_is_its_own(self.reader, sheet)
    }

    /// The keys of a shape's fill.
    pub(in crate::draw::copy::diagram_copy) fn fill(
        &mut self,
        sheet: &SheetRef,
        shape: &Shape,
        sections: &[Section],
        style: &mut Vec<(&'static str, String)>,
    ) {
        let no_fill = !sections.is_empty() && sections.iter().all(|s| s.no_fill);
        let pattern = self.n(sheet, "FillPattern").round();
        if no_fill || pattern == 0.0 {
            style.push(("fillColor", "none".to_owned()));
            return;
        }
        if self.n(sheet, "FillGradientEnabled") != 0.0 {
            self.gradient(sheet, shape, style);
        } else {
            if pattern != 1.0 {
                self.count("drawio_write_fill_pattern", shape);
            }
            if let Some(colour) = paint(self.reader, sheet, "FillForegnd") {
                style.push(("fillColor", colour));
            }
        }
        opacity(self, sheet, "FillForegndTrans", "fillOpacity", style);
    }

    /// A gradient as the two colours and the nearest of the four directions the file holds, counted where that is not what the shape draws.
    #[expect(clippy::cast_possible_truncation, reason = "the angle is wrapped to 0 to 360, so its quarter is 0 to 4 (0 for a non-number)")]
    fn gradient(&mut self, sheet: &SheetRef, shape: &Shape, style: &mut Vec<(&'static str, String)>) {
        let stops = gradient_stops(self.reader, sheet);
        let degrees = self.n(sheet, "FillGradientAngle").to_degrees().rem_euclid(360.0);
        let quarter = ((degrees / 90.0).round() as i64).rem_euclid(4);
        let exact = self.n(sheet, "FillGradientDir") == 0.0 && stops.len() == 2 && (degrees - (degrees / 90.0).round() * 90.0).abs() < 0.5;
        if !exact {
            self.count("drawio_write_gradient_approximated", shape);
        }
        let first = stops.first().cloned().or_else(|| paint(self.reader, sheet, "FillForegnd"));
        let Some(first) = first else { return };
        let last = stops.last().cloned().unwrap_or_else(|| first.clone());
        style.push(("fillColor", first));
        style.push(("gradientColor", last));
        style.push(("gradientDirection", super::gradient_direction::direction(quarter).to_owned()));
    }

    /// The keys of a shape's line. `effect` is set when the line pattern is one the file does not have.
    #[expect(clippy::cast_possible_truncation, reason = "the line pattern is rounded to a whole number, saturating at i64's range")]
    pub(in crate::draw::copy::diagram_copy) fn line(&self, sheet: &SheetRef, none: bool, style: &mut Vec<(&'static str, String)>, effect: &mut bool) {
        let pattern = self.n(sheet, "LinePattern").round();
        if none || pattern == 0.0 {
            style.push(("strokeColor", "none".to_owned()));
            return;
        }
        if let Some(colour) = paint(self.reader, sheet, "LineColor") {
            style.push(("strokeColor", colour));
        }
        style.push(("strokeWidth", number(self.n(sheet, "LineWeight") * PX)));
        if pattern > 1.0 {
            style.push(("dashed", "1".to_owned()));
            match diacraft_render::line_pattern_lengths(pattern as i64) {
                Some(lengths) => style.push(("dashPattern", lengths.iter().map(|n| number(*n)).collect::<Vec<_>>().join(" "))),
                None => *effect = true,
            }
        }
        opacity(self, sheet, "LineColorTrans", "strokeOpacity", style);
    }

    /// The shadow key and the count of effects the file has no place for, a shape once.
    pub(in crate::draw::copy::diagram_copy) fn shadow_and_effects(
        &mut self,
        sheet: &SheetRef,
        shape: &Shape,
        style: &mut Vec<(&'static str, String)>,
        mut effect: bool,
    ) {
        if self.n(sheet, "ShdwPattern") != 0.0 {
            style.push(("shadow", "1".to_owned()));
            self.count("drawio_write_shadow_approximated", shape);
        }
        let set = |name: &str| self.n(sheet, name) != 0.0;
        effect = effect
            || self.n(sheet, "GlowSize") > 0.0
            || self.n(sheet, "SoftEdgesSize") > 0.0
            || self.n(sheet, "ReflectionSize") > 0.0
            || set("BevelTopType")
            || set("BevelBottomType")
            || set("RotationXAngle")
            || set("RotationYAngle")
            || set("RotationZAngle")
            || set("SketchEnabled");
        if effect {
            self.count("drawio_write_effect_dropped", shape);
        }
    }

    /// The connection points: each `Connection` row as shares of the box from its top left, in order; `[]` for none. `None` when the shape is past its own
    /// [`MAX_ROWS`](super::super::MAX_ROWS) or past what is left of the drawing's budget: it is written with no `points` key, so the editor offers its own points, and counted once for
    /// the shape.
    pub(in crate::draw::copy::diagram_copy) fn points(&mut self, sheet: &SheetRef, shape: &Shape, w: f64, h: f64) -> Option<String> {
        // A library shape drawn as a master of DiaCraft's writes the points of its own only: the master's are its library shape's own in draw.io (S-R52, the one exception to this rule).
        let own = drawn_as_master(self.reader, sheet, shape).is_some();
        let rows = self.connection_rows(sheet, shape, own)?;
        if own && rows.is_empty() {
            return None;
        }
        let reader = self.reader;
        let shares = rows.into_iter().map(|key| {
            let value = |name: &str| reader.addr_number(sheet, &CellAddr::in_row("Connection", None, key.clone(), name));
            let x = if w.abs() > 1e-12 { value("X") / w } else { 0.0 };
            let y = if h.abs() > 1e-12 { 1.0 - value("Y") / h } else { 0.0 };
            (x, y)
        });
        Some(join_shares(shares))
    }

    /// The `Connection` row keys of `shape` on `sheet` within the shape's and the drawing's budgets: its own rows for a library shape drawn as a master (`own`), else the effective rows.
    /// A library shape's own row holds cells of its own; an instance also holds its master's rows, inherited with the values they have on the shape, and its own rows are its points in draw.io.
    /// `None` after counting the shape when it is past either budget; a list with no rows when there are none.
    fn connection_rows(&mut self, sheet: &SheetRef, shape: &Shape, own: bool) -> Option<Vec<RowKey>> {
        let key = SectionKey::new("Connection", None);
        let (count, own_keys) = if own {
            let Some(section) = shape.sheet.section(&key) else { return Some(Vec::new()) };
            let own_row = |row: &diacraft_doc::Row| !row.del && row.cells.values().any(|cell| cell.origin() == diacraft_doc::Origin::Local);
            let keys: Vec<RowKey> = section.rows.iter().filter(|row| own_row(row)).filter_map(|row| row.key("Connection")).collect();
            (keys.len(), Some(keys))
        } else {
            let Some(held) = self.reader.resolver().rows_held(sheet, &key) else { return Some(Vec::new()) };
            (held, None)
        };
        if count > super::super::MAX_ROWS || count > self.point_rows.left() {
            self.count("drawio_write_points_dropped", shape);
            return None;
        }
        let keys = match own_keys {
            Some(keys) => keys,
            None => match self.reader.resolver().effective_rows_within(sheet, &key, super::super::MAX_ROWS) {
                Some(Ok(rows)) => rows.iter().map(|row| row.key.clone()).collect(),
                Some(Err(_)) => {
                    self.count("drawio_write_points_dropped", shape);
                    return None;
                }
                None => return Some(Vec::new()),
            },
        };
        self.point_rows.take(count);
        Some(keys)
    }

    /// The connection points of a shape whose cell is the box `rect` (page px) and not its own frame: each `Connection` row's place on the page as shares of that box. `None` as
    /// [`Mapper::points`] gives it.
    pub(in crate::draw::copy::diagram_copy) fn points_in(
        &mut self,
        node: &Node,
        sheet: &SheetRef,
        shape: &Shape,
        rect: diacraft_geom::kurbo::Rect,
    ) -> Option<String> {
        let rows = self.connection_rows(sheet, shape, false)?;
        let reader = self.reader;
        let shares = rows.into_iter().map(|key| {
            let value = |name: &str| reader.addr_number(sheet, &CellAddr::in_row("Connection", None, key.clone(), name));
            let at = self.px(node.to_page(reader, (value("X"), value("Y"))), (0.0, 0.0));
            let x = if rect.width() > 1e-12 { (at.0 - rect.x0) / rect.width() } else { 0.0 };
            let y = if rect.height() > 1e-12 { (at.1 - rect.y0) / rect.height() } else { 0.0 };
            (x, y)
        });
        Some(join_shares(shares))
    }

    /// The box the cell of the shape `id` is when that is not its own frame, and whether it is an edge, found once for the shape.
    fn written_box(&mut self, id: u32) -> Option<(Rect, bool)> {
        if let Some(held) = self.boxes.get(&id) {
            return *held;
        }
        let at = self.refs.get(&id)?.clone();
        let found = edge::written_box(self, &at, id);
        self.boxes.insert(id, found);
        found
    }

    /// Whether the shape `id` is written as an edge.
    pub(in crate::draw::copy::diagram_copy) fn is_edge(&mut self, id: u32) -> bool {
        self.written_box(id).is_some_and(|(_, edge)| edge)
    }

    /// Whether an end glued to connection point `index` of shape `id` floats on it: the point is the middle of the shape's own path and the shape is written as an edge.
    pub(in crate::draw::copy::diagram_copy) fn floats_on(&mut self, id: u32, index: u32) -> bool {
        let Some(sheet) = self.refs.get(&id).map(|at| SheetRef::Shape(at.clone())) else { return false };
        edge::is_middle(self, &sheet, index) && self.written_box(id).is_some_and(|(_, edge)| edge)
    }

    /// The place `at` (page px) as shares of the box the cell of the shape `id` is, from the top left: `None` for a shape whose cell is its own frame.
    pub(in crate::draw::copy::diagram_copy) fn share_in_box(&mut self, id: u32, at: P) -> Option<P> {
        self.written_box(id).map(|(rect, _)| share_of(rect, at))
    }

    /// Where connection point `index` of shape `id` is, as shares of the box its cell is, from the top left: its own frame's, or for a curve written as a vertex its path's box,
    /// as its `points` are.
    pub(in crate::draw::copy::diagram_copy) fn point_share(&mut self, id: u32, index: u32) -> Option<P> {
        let at = self.refs.get(&id)?.clone();
        let rect = self.written_box(id).map(|(rect, _)| rect);
        // The points are on the page.
        let point = self.reader.connection_points_within(&at, super::super::MAX_ROWS)?.into_iter().find(|p| p.index == index)?;
        if let Some(rect) = rect {
            return Some(share_of(rect, self.px((point.x, point.y), (0.0, 0.0))));
        }
        Some(self.frame_share(&at, (point.x, point.y)))
    }

    /// Where the place `at` of the page (drawing units, y up) is in the own frame of shape `id`, as shares of its box from the top left: `None` for a shape whose cell is not its own
    /// frame (a one-dimensional one, written as an edge or as a vertex of its path). The shape's turn and flips are taken back, as draw.io puts them on a constraint point again.
    pub(in crate::draw::copy::diagram_copy) fn share_in_frame(&mut self, id: u32, at: P) -> Option<P> {
        let shape = self.refs.get(&id)?.clone();
        if self.written_box(id).is_some() {
            return None;
        }
        Some(self.frame_share(&shape, at))
    }

    /// The place `at` of the page (drawing units) carried back into the own frame of `shape`, as shares of its box from the top left.
    fn frame_share(&self, shape: &ShapeRef, at: P) -> P {
        let sheet = SheetRef::Shape(shape.clone());
        let (w, h) = (self.n(&sheet, "Width"), self.n(&sheet, "Height"));
        let (x, y) = self.reader.pose(&sheet).down(self.reader.point_from_page(shape, at));
        let over = |v: f64, size: f64| if size.abs() > 1e-12 { v / size } else { 0.0 };
        (over(x, w), if h.abs() > 1e-12 { 1.0 - over(y, h) } else { 0.0 })
    }

    /// The `locked` and other keys of protection, and `aspect=fixed` for `LockAspect` (S-R21): a connector's cell takes the same keys, which DiaCraft's reader takes from
    /// its edges too.
    pub(in crate::draw::copy::diagram_copy) fn locks(&self, sheet: &SheetRef, style: &mut Vec<(&'static str, String)>) {
        let locked = |name: &str| self.n(sheet, name) != 0.0;
        if LOCK_CELLS.iter().all(|name| locked(name)) {
            style.push(("locked", "1".to_owned()));
        } else {
            for (keys, key) in [
                (&["LockMoveX", "LockMoveY"][..], "movable"),
                (&["LockWidth", "LockHeight"][..], "resizable"),
                (&["LockRotate"][..], "rotatable"),
                (&["LockDelete"][..], "deletable"),
                (&["LockTextEdit"][..], "editable"),
            ] {
                if keys.iter().all(|name| locked(name)) {
                    style.push((key, "0".to_owned()));
                }
            }
        }
        if locked("LockAspect") {
            style.push(("aspect", "fixed".to_owned()));
        }
    }

    /// Whether the shape is not to be seen: its own text and every `Geometry` section are hidden, and every member is hidden too.
    pub(in crate::draw::copy::diagram_copy) fn is_hidden(&self, sheet: &SheetRef) -> bool {
        let SheetRef::Shape(at) = sheet else { return false };
        self.is_hidden_at(at, 0)
    }

    /// Whether the shape at `at` is hidden, its own sections and text and every member at any depth: a group with a shown member is not hidden.
    fn is_hidden_at(&self, at: &ShapeRef, depth: usize) -> bool {
        if let Some(&(hidden, at_depth)) = self.hidden.borrow().get(at)
            && (if hidden { depth <= at_depth } else { depth >= at_depth })
        {
            return hidden;
        }
        let hidden = self.hidden_below(at, depth);
        self.hidden.borrow_mut().insert(at.clone(), (hidden, depth));
        hidden
    }

    /// Whether the shape at `at` is hidden, its own sections and text and every member below it.
    fn hidden_below(&self, at: &ShapeRef, depth: usize) -> bool {
        let sheet = SheetRef::Shape(at.clone());
        if !self.own_hidden(&sheet) || depth >= diacraft_doc::MAX_SHAPE_DEPTH {
            return false;
        }
        let Some(members) = self.reader.resolver().effective_members(at) else { return true };
        members.into_iter().all(|member| {
            let child = match member {
                Member::Local(at) | Member::Omitted(at) => at,
            };
            self.is_hidden_at(&child, depth.saturating_add(1))
        })
    }

    /// Whether the shape's own text and every `Geometry` section say it is hidden, whatever its members say.
    fn own_hidden(&self, sheet: &SheetRef) -> bool {
        if self.n(sheet, "HideText") == 0.0 {
            return false;
        }
        let Some(Ok(keys)) = self.reader.resolver().effective_sections_within(sheet, "Geometry", 1_024) else { return false };
        keys.iter().all(|key| self.reader.addr_number(sheet, &CellAddr::in_section("Geometry", key.ix, "NoShow")) != 0.0)
    }

    /// Whether `node` is a member, at any depth, of a hidden shape: its `visible="0"` is then the outermost hidden shape's alone.
    pub(in crate::draw::copy::diagram_copy) fn has_hidden_ancestor(&self, node: &Node) -> bool {
        let prefixes = |last: usize| {
            (1..=last)
                .filter_map(|k| Some(ShapeRef { owner: node.base.owner, path: node.base.path.get(..k)?.to_vec() }))
                .any(|at| self.is_hidden_at(&at, 0))
        };
        if node.left_out.is_empty() {
            return prefixes(node.base.path.len().saturating_sub(1));
        }
        prefixes(node.base.path.len()) || node.left_out.split_last().is_some_and(|(_, above)| above.iter().any(|at| self.is_hidden_at(at, 0)))
    }
}

impl<'d> Mapper<'_, 'd> {
    /// A two-dimensional shape: a vertex.
    fn two_d(&mut self, place: Place<'_, 'd>, label: text::Label) -> Drawn {
        let reader = self.reader;
        let (w, h) = (self.n(&place.sheet, "Width"), self.n(&place.sheet, "Height"));
        let centre = self.px(place.node.to_page(reader, (w / 2.0, h / 2.0)), place.origin);
        // The cell is the box the drawing fills on the page: for a frame turned a quarter, its sides are the frame's swapped.
        let made = phases::vertex_style(self, &place, &label, (w, h), centre);
        // A group has no arrowheads: those on a one-dimensional group's own outline are lost, and counted with the effects as any one-dimensional vertex's are.
        phases::vertex_cell(self, place, label, made)
    }

    /// The node of the shape `shape` at `sheet` with the `direction` it is written with, when it is a library annotation that was opened turned by one and a save writes by its name: it
    /// holds `User.drawio_turned`, has no member, and is still the master's instance or still the box it was read as. `None` for every other shape.
    fn turned_node(&self, node: &Node, sheet: &SheetRef, shape: &Shape) -> Option<Node> {
        let reader = self.reader;
        if shape.kind == ShapeType::Group {
            return None;
        }
        let quarters = match user_text(reader, sheet, library::TURNED_ROW).as_deref() {
            Some("south") => 1,
            Some("west") => 2,
            Some("north") => 3,
            _ => return None,
        };
        stand_in(reader, sheet)?;
        let by_name = drawn_as_master(reader, sheet, shape).is_some() || shape.master.is_none() && self.is_still_the_box(sheet);
        by_name.then(|| node.turned(quarters))
    }

    /// Whether the outline of a shape with no master is still the box it was read as, or none: a save then writes the shape by its name (see [`Mapper::outline`]).
    fn is_still_the_box(&self, sheet: &SheetRef) -> bool {
        let (sections, cut) = outline::shown_for(self.reader, sheet, self.rows, self.is_hidden(sheet));
        let size = Size::new(self.n(sheet, "Width"), self.n(sheet, "Height"));
        let walked = outline::walk_all(&sections, size);
        let named = match (sections.as_slice(), walked.as_slice()) {
            ([section], [Some(steps)]) if !cut => outline::named(section, steps, size, self.n(sheet, "Rounding").max(0.0)),
            _ => None,
        };
        sections.is_empty() && !cut || named.is_some_and(|keys| keys.iter().any(|(k, _)| *k == "rounded"))
    }

    /// The keys of the outline of a shape that is no picture (M-OUT-GEO).
    fn outline(&mut self, sheet: &SheetRef, shape: &Shape, sections: &[Section], cut: bool, size: Size, style: &mut Vec<(&'static str, String)>) {
        let reader = self.reader;
        let rounding = self.n(sheet, "Rounding").max(0.0);
        let walked: Vec<Option<Vec<Step>>> = outline::walk_all(sections, size);
        // An outline that was not all read is no named one, whatever is left of it: it is the box, counted.
        let named = match (sections, walked.as_slice()) {
            ([section], [Some(steps)]) if !cut => outline::named(section, steps, size, rounding),
            _ => None,
        };
        let is_box = named.as_ref().is_some_and(|keys| keys.iter().any(|(k, _)| *k == "rounded"));
        // A library shape drawn as one of DiaCraft's masters goes back to its name while it is still that master's instance (S-R52): the outline shown is the master's, not the box.
        let master_row = drawn_as_master(reader, sheet, shape);
        let master_drawn = master_row.is_some();
        if let Some((name, icon)) = stand_in(reader, sheet) {
            // So does one drawn as a figure, while its outline is still the figure's: the outline's own key would draw over the library shape's, so it is not written.
            let figure_drawn = drawn_as_figure(shape, &name, icon.as_ref().map(|(_, value)| value.as_str()), named.as_deref());
            // A stand-in has no master: one that was drawn as a master and no longer is (an edit, a Replace Shape) is written by its outline.
            if master_drawn || figure_drawn || shape.master.is_none() && (sections.is_empty() && !cut || is_box) {
                style.push(("shape", name.clone()));
                if let Some((key, value)) = icon {
                    style.push((key, value));
                }
                // What chose the master among the rows of its name (a block arrow's `direction`, its notch; a BPMN event's `outline`) goes back with it, so that draw.io draws it the
                // same way. A block arrow, a BPMN or a C4 shape that stayed a box has what drew it kept beside its name.
                if let Some(row) = master_row {
                    style.extend(row.written_from(user_text(reader, sheet, library::VALUES_ROW).as_deref()));
                } else if shape.master.is_none() {
                    if let Some(kept) = user_text(reader, sheet, library::ARROW_VALUES_ROW) {
                        style.extend(library::arrow_values_of(&kept).map(|(key, value)| (key, value.to_owned())));
                    }
                    if let Some(kept) = user_text(reader, sheet, library::VALUES_ROW) {
                        style.extend(library::values_of(&name, &kept).map(|(key, value)| (key, value.to_owned())));
                    }
                }
                if !master_drawn && !figure_drawn {
                    style.extend(named.into_iter().flatten().filter(|(k, v)| !(*k == "rounded" && v == "0")));
                }
                return;
            }
        }
        if sections.is_empty() && !cut {
            style.push(("text", String::new()));
            return;
        }
        if let Some(keys) = named {
            style.extend(keys);
            return;
        }
        let has_fill = self.n(sheet, "FillPattern") != 0.0;
        let has_line = self.n(sheet, "LinePattern") != 0.0;
        let mut parts = Vec::new();
        let mut failed = cut;
        for (section, steps) in sections.iter().zip(walked) {
            let Some(steps) = steps else {
                failed = true;
                continue;
            };
            let steps = outline::rounded(steps, rounding);
            parts.extend(outline::part(section, &steps, size, outline::own_px(size.height), has_fill, has_line));
        }
        if !failed && parts.is_empty() {
            style.push(("text", String::new()));
            return;
        }
        let value = (!failed)
            .then(|| outline::stencil(size.width.abs() * PX, size.height.abs() * PX, parts))
            .and_then(|stencil| diacraft_mxfile::write_stencil::stencil_value(&stencil).ok());
        match value {
            Some(value) => style.push(("shape", value)),
            None => {
                self.count("drawio_write_outline_as_box", shape);
                style.push(("rounded", "0".to_owned()));
            }
        }
    }

    /// The vertex or edge of a one-dimensional shape (`edge.rs`).
    fn one_d(&mut self, place: Place<'_, '_>, label: text::Label) -> (Drawn, Option<(Cell, bool)>) {
        let visible = !self.is_hidden(&place.sheet) || self.has_hidden_ancestor(place.node);
        let made = edge::cell(self, place, label);
        ((made.cell, made.place, visible), made.label)
    }
}

/// The place `at` as shares of the box `rect`, from its top left. A box of no height or width (a line, or its frame) has the place at the start of it: what is left of a turn's rounding
/// is no size.
fn share_of(rect: Rect, at: P) -> P {
    let share = |v: f64, from: f64, size: f64| if size > 1e-6 { (v - from) / size } else { 0.0 };
    (share(at.0, rect.x0, rect.width()), share(at.1, rect.y0, rect.height()))
}

/// The shares `(x, y)` as a `points` value: each pair from its top left, rounded to four decimals, joined.
fn join_shares(points: impl IntoIterator<Item = (f64, f64)>) -> String {
    let pairs: Vec<String> = points.into_iter().map(|(x, y)| format!("[{},{}]", share(x), share(y))).collect();
    format!("[{}]", pairs.join(","))
}

/// Locks that the file has no place for, any of which is set.
fn other_locks(mapper: &Mapper<'_, '_>, sheet: &SheetRef) -> bool {
    let locked = |name: &str| mapper.n(sheet, name) != 0.0;
    let whole = LOCK_CELLS.iter().all(|name| locked(name));
    let half = !whole && (locked("LockMoveX") != locked("LockMoveY") || locked("LockWidth") != locked("LockHeight") || locked("LockSelect"));
    half || [
        "LockBegin",
        "LockEnd",
        "LockCrop",
        "LockFormat",
        "LockGroup",
        "LockCustProp",
        "LockVtxEdit",
        "LockCalcWH",
        "LockFromGroupFormat",
        "LockThemeColors",
        "LockThemeEffects",
        "LockThemeConnectors",
        "LockThemeFonts",
        "LockThemeIndex",
        "LockReplace",
        "LockVariation",
    ]
    .iter()
    .any(|name| locked(name))
}

/// Whether the shape's double click does something of its own: a formula that is not the default's call.
fn double_click_is_its_own(reader: &Reader<'_>, sheet: &SheetRef) -> bool {
    let Some(found) = reader.resolver().resolve(sheet, &CellAddr::direct("EventDblClick")) else { return false };
    let Some(diacraft_doc::FormulaSlot::Local(formula)) = found.formula.cell.map(|c| &c.formula) else { return false };
    match &formula.ast {
        Ok(diacraft_formula::Expr::Call(call)) => !["OPENTEXTWIN", "_OPENTEXTWIN", "DEFAULTEVENT"].iter().any(|name| call.is(name)),
        Ok(diacraft_formula::Expr::Number(_)) => false,
        _ => true,
    }
}

/// The `…Opacity` key of the transparency a cell holds: 100 times what is left, a whole number, only when below 100 (S-W2).
fn opacity(mapper: &Mapper<'_, '_>, sheet: &SheetRef, cell: &str, key: &'static str, style: &mut Vec<(&'static str, String)>) {
    let t = mapper.n(sheet, cell).clamp(0.0, 1.0);
    let left = (100.0 * (1.0 - t)).round();
    if left < 100.0 {
        style.push((key, number(left)));
    }
}

/// The row of the key table the shape is still drawn by, if it is a library shape of draw.io's that was drawn as one of DiaCraft's masters and still is (S-R52): it keeps its draw.io name in
/// its `User` rows, a row of that name has the master it is an instance of, and it holds no `Geometry` section of its own (no edit of its outline), nor does a part of it. An edit of its
/// fill, line, text, size, turn or data leaves it so. A name whose master the style's values choose (a block arrow) has a row for each, and the shape is drawn by the first whose
/// master it has.
fn drawn_as_master(reader: &Reader<'_>, sheet: &SheetRef, shape: &Shape) -> Option<&'static library::Row> {
    let (name, icon) = stand_in(reader, sheet)?;
    if shape.sheet.sections.iter().any(|s| s.name.as_str() == "Geometry" && edits_outline(s)) || !parts_are_the_masters(shape) {
        return None;
    }
    let master = shape.master.and_then(|id| reader.doc().master(id));
    let id = master.and_then(|m| m.raw.get("BaseID")).and_then(crate::stencil::builtin_master_id)?;
    let icon = icon.as_ref().map(|(_, value)| value.as_str());
    library::rows_of(&name, icon).find(|row| row.kind == library::Kind::Master && row.target == id)
}

/// Whether the shape is a line that is written as the box of the library shape it is drawn as (the notched and the striped arrow): it is still that master's
/// instance, it has a height for the box, and neither of its ends is glued, which only an edge can say.
pub(in crate::draw::copy::diagram_copy) fn is_boxed_line(mapper: &Mapper<'_, '_>, node: &Node, sheet: &SheetRef, shape: &Shape) -> bool {
    mapper.reader.is_one_d(sheet)
        && mapper.n(sheet, "Height") > 1e-9
        && edge::ends_are_free(mapper, node, sheet, shape)
        && drawn_as_master(mapper.reader, sheet, shape).is_some()
}

/// Whether the members of the shape are the parts of the master a library shape of draw.io's is drawn by (a cube's faces, a smiling face's eyes), which draw.io draws itself from the
/// shape's name: they are not written, so that the file holds one cell, which reads back as the library shape (S-R52).
pub(in crate::draw::copy::diagram_copy) fn parts_are_the_library_shapes(reader: &Reader<'_>, sheet: &SheetRef, shape: &Shape) -> bool {
    shape.kind == ShapeType::Group && drawn_as_master(reader, sheet, shape).is_some()
}

/// Whether every shape below `shape` is a part of its master as the open made it: it stands for a shape of the master, holds no text of its own, and neither it nor its outline was
/// changed. An instance of a master that is a group lists a part for each shape of the master, and each holds the master's outline as cells of its own whose formulas are inherited
/// So a part's change of outline is a formula of its own, or a row or section taken out.
fn parts_are_the_masters(shape: &Shape) -> bool {
    let changed = |section: &diacraft_doc::Section| {
        let formula = |cell: &diacraft_doc::Cell| cell.owns_formula();
        section.del || section.cells.values().any(formula) || section.rows.iter().any(|row| row.del || row.cells.values().any(formula))
    };
    let mut left: Vec<&Shape> = shape.children.iter().map(|part| &**part).collect();
    while let Some(part) = left.pop() {
        if part.del
            || part.master_shape.is_none()
            || part.text.is_some()
            || part.sheet.sections.iter().any(|s| s.name.as_str() == "Geometry" && changed(s))
        {
            return false;
        }
        left.extend(part.children.iter().map(|part| &**part));
    }
    true
}

/// Whether the shape is a library shape of draw.io's that a `figure` row drew and still is (S-R52): it has no master (a Replace Shape gives it one), and `named`, the keys of
/// the one outline it shows, name the figure the key table gives its draw.io name.
fn drawn_as_figure(shape: &Shape, name: &str, icon: Option<&str>, named: Option<&[(&'static str, String)]>) -> bool {
    let Some(row) = library::find(name, icon).filter(|row| row.kind == library::Kind::Figure) else { return false };
    shape.master.is_none() && named.is_some_and(|keys| keys.iter().any(|(key, _)| *key == row.target))
}

/// Whether a `Geometry` section of a shape's own sheet is an edit of its outline: it is taken out, or holds a cell of its own (a formula or a value, not the master's formula inherited
/// with the value it works out to on the shape, which every instance holds once its cells are worked out), or a row taken out.
fn edits_outline(section: &diacraft_doc::Section) -> bool {
    let own = |cell: &diacraft_doc::Cell| cell.origin() == diacraft_doc::Origin::Local;
    section.del || section.cells.values().any(own) || section.rows.iter().any(|row| row.del || row.cells.values().any(own))
}

/// Whether the shape keeps the name of a draw.io library shape (`User.drawio_shape`): it was read from one, a stand-in or a master's instance, and a save writes it back under that name.
pub(in crate::draw::copy::diagram_copy) fn keeps_library_name(reader: &Reader<'_>, sheet: &SheetRef) -> bool {
    user_text(reader, sheet, "drawio_shape").is_some()
}

/// The text of the `User` row `name` of a shape, if it holds one.
pub(in crate::draw::copy::diagram_copy) fn user_text(reader: &Reader<'_>, sheet: &SheetRef, name: &str) -> Option<String> {
    let addr = CellAddr::in_row("User", None, RowKey::name(name), "Value");
    let found = reader.resolver().resolve(sheet, &addr)?;
    reader.worked().text_of(sheet, &addr, &found).filter(|t| !t.is_empty())
}

/// The draw.io shape name a stand-in keeps (M-KEEP), and its icon key and value.
fn stand_in(reader: &Reader<'_>, sheet: &SheetRef) -> Option<(String, Option<(&'static str, String)>)> {
    let user = |name: &str| user_text(reader, sheet, name);
    let name = user("drawio_shape")?;
    let icon = user("drawio_icon").map(|value| {
        let key = match user("drawio_icon_key").as_deref() {
            Some("resIcon") => "resIcon",
            Some("prIcon") => "prIcon",
            Some("grIcon") => "grIcon",
            // A drawing read before the reader kept the key: by the shape's name.
            _ if name.ends_with("productIcon") => "prIcon",
            _ if name.contains(".group") => "grIcon",
            _ => "resIcon",
        };
        (key, value)
    });
    Some((name, icon))
}
