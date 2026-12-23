//! The page as the pointer sees it: each shape's box, outline and connector ends, read from the model.
//!
//! **Hit-testing never looks at the picture**, which is stale while a drag goes on: what a click meets is the shape's frame and geometry
//! rows, read through the resolver the engine's commands use, so a shape that inherits its geometry from a master is found where its
//! instance is. Everything is in paper inches with y up, the unit of the window's view and of the editing commands. **A cell that holds a
//! formula and no saved value is read by what its formula works out to**, as the picture draws it (`diacraft_engine::draw::Worked`), in one
//! budget for the build and its connection points ([`Scene::points`]), paid once for the revision. A scene is built when the pointer first
//! needs it after a change, and kept until the next edit. It reads the page's top-level shapes, up to [`MAX_ITEMS`], and apart from them the
//! members of its groups ([`Scene::members`], up to [`MAX_MEMBERS`] and [`MAX_GROUP_DEPTH`] levels down).
//! Where a click meets a shape is `docs/commands/shapes.md`, "Where a click meets a shape".

mod carry;
mod ink;
mod item;
mod look;
mod merged;
mod polylines;
mod read;

pub use ink::Ink;
pub use item::Item;

use std::borrow::Cow;
use std::cell::{Cell, RefCell};
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use diacraft_engine::doc::{CellAddr, Document, Owner, Resolver, SectionKey, Shape, ShapeRef, ShapeType, SheetRef, Value};
use diacraft_engine::draw::layers::{Standing, page_standing};
use diacraft_engine::draw::worked::{WORKED_STEPS, Worked, WorkedBudget};
use diacraft_engine::draw::{Pose, connection_points_within, text_block_in_frame, units_per_inch};
use diacraft_engine::snap::MAX_CONNECTION_ROWS;
use diacraft_geom::SectionFlags;
use diacraft_render::{CellValue, read_cell};

use self::carry::{Carry, Room, Stamp, copy_of};
use super::geom::{self, P, bounds_of, distance};
use look::Look;
use merged::Merged;
use polylines::{Polylines, VERTEX_BYTES};

/// The most top-level shapes of a page the pointer reads: reading ten thousand shapes at every edit would stall a frame, so a page with more is left to the
/// keyboard and the commands, and the window says so. It is also the most shapes a command names, so that a command takes all that Select All takes.
pub const MAX_ITEMS: usize = diacraft_engine::draw::MAX_SHAPES_NAMED;

/// The most members of groups a page's scene reads, and how many levels of groups down it goes: a page of huge groups is left to the
/// commands, and a group inside a group inside a group is no deeper than a person goes with the mouse.
pub const MAX_MEMBERS: usize = 5_000;
pub const MAX_GROUP_DEPTH: usize = 8;

/// The most text blocks one item holds (a group holds those of its members), and the most members of groups the scene looks into **for their text blocks alone** (the members of a group set to
/// group only are not read as items, and its labels are still met): a hostile group is met at the labels read and no further.
pub const MAX_BLOCKS: usize = 256;
const MAX_BLOCK_VISITS: usize = 20_000;

/// The most `Geometry` sections, rows of a section and points of a shape read for its outline. [`MAX_SECTIONS`] there are, hidden ones among them, as many as one built-in master holds, so that
/// a sign cut from its plate keeps every hole. What they cost is bounded by [`MAX_POINTS`] and [`Merged`].
const MAX_SECTIONS: usize = 64;
const MAX_ROWS: usize = 400;
const MAX_POINTS: usize = 2_000;

/// The most vertices of `PolylineTo` constructors (`A`) the outline of one shape holds, and of all the shapes of one page together; the tile reading and the page's keep the same two.
/// **These differ from [`MAX_POINTS`]**, which counts rows and what rows of other kinds add: one `PolylineTo` row holds a whole ring of its points, and the bundled crop Lion's Mane Mushroom has one of
/// 2,593. A row that would take a shape or a page past these is read as a straight piece to where it ends, a constructor that cannot be read.
const MAX_SHAPE_VERTICES: usize = 8_192;

/// The most `Connect` rows looked at.
pub(crate) const MAX_CONNECTS: usize = 200_000;

/// How many straight pieces an ellipse is cut into for hit-testing and for the preview.
const ELLIPSE_SEGMENTS: usize = 48;

/// `FromPart` of the `Connect` row of a connector's begin and end and the `ToPart` of the first connection point.
const FROM_BEGIN: u32 = 9;
const FROM_END: u32 = 12;
const TO_PART_BASE: u32 = 100;

/// The lowest channel of a colour that white paper hides: the paper's own white, and a theme's near-white (`#fcfbf8`).
const PAPER_WHITE: u8 = 245;

/// What a shape is to the pointer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// A shape with two dimensions: eight handles when it is not turned.
    Shape,
    /// A group: moved, resized, turned and deleted as one shape.
    Group,
    /// A one-dimensional shape with a begin and an end.
    Connector,
}

/// A connection point of a shape on the page, in inches.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Point {
    /// The row's `IX`: what `connector.add` calls `point`.
    pub index: u32,
    pub at: P,
}

/// The shapes of one page at one revision.
pub struct Scene {
    pub page: u32,
    pub revision: u64,
    /// Drawing units to a paper inch.
    pub per_inch: f64,
    /// The shapes in the page's order: a later one is in front of an earlier one.
    pub items: Vec<Item>,
    /// How many top-level shapes were left unread because the page has more than [`MAX_ITEMS`].
    pub unread: usize,
    /// The members of the page's groups, to any depth read, the members of a group together and in the group's order.
    pub members: Vec<Item>,
    /// Where each `ID` is: in `items`, or (counted after them) in `members`.
    index: HashMap<u32, usize>,
    points: RefCell<HashMap<u32, Vec<Point>>>,
    /// What the page's layers make of the shapes that are on a layer that is hidden, locked or otherwise not as a plain shape's, by `ID` (`layers::page_standing`): a shape on a
    /// hidden or a locked layer is not selectable, so a click, a rubber band and Select All pass over it.
    standing: HashMap<u32, Standing>,
    /// The shapes a click, a rubber band and Select All pass over for their `LockSelect`, while the drawing's Protect Document protects shapes: the
    /// engine's answer (`protect::unselectable`), read once per scene; empty, and nothing walked, while shapes are not protected.
    protected: HashSet<u32>,
    /// The steps the cells that hold a formula and no saved value may be worked out in, for this scene and the connection points it reads later.
    worked: WorkedBudget,
    /// How many of the page's shapes this build read from their cells, and how many it copied from the scene before it.
    pub reads: Reads,
    /// What the scene before this one may be used for, in the one built after it ([`Scene::build_after`]).
    carry: Carry,
}

/// How a scene was built: the shapes of the page, top-level and members, whose cells it read, and the ones it copied from the scene it was built after, which is what the cells it would have
/// read gave (`carry.rs`). A scene built from nothing copies none.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Reads {
    pub read: usize,
    pub kept: usize,
}

/// One path of a shape's geometry, in the shape's own frame (drawing units), and whether the page paints anything of it.
struct Run {
    points: Vec<P>,
    painted: bool,
    ink: Ink,
    /// The most points the path keeps: [`MAX_POINTS`] and the vertices its `PolylineTo` rows read.
    most: usize,
}

/// What [`paths_of`] found.
struct Geometry {
    runs: Vec<Run>,
    /// The shape has `Geometry` sections, and every one is hidden.
    all_hidden: bool,
}

/// Where a shape is among the shapes around it: the poses of the groups it is in (the innermost first), the group it is directly in, and the
/// path to it.
struct Place<'a> {
    path: Vec<u32>,
    groups: &'a [Pose],
    parent: Option<u32>,
}

/// What reading the shapes of a page needs to know.
struct Reading<'a> {
    doc: &'a Document,
    res: &'a Resolver<'a>,
    worked: &'a Worked<'a>,
    page: u32,
    per_inch: f64,
    /// Whether the members of a group are read whatever its `SelectMode` says (a tile draws them all).
    all_members: bool,
    /// How many more shapes may be looked into for their text blocks alone ([`MAX_BLOCK_VISITS`] to begin with, for all the page).
    visits: Cell<usize>,
    /// What `PolylineTo` rows may still read, for all the page.
    polylines: Polylines,
}

impl Scene {
    /// The shapes of page `page` of `doc`, read at `revision`. `None` for a page the document does not have.
    pub fn build(doc: &Document, page: u32, revision: u64) -> Option<Scene> {
        Scene::build_within(doc, page, revision, WORKED_STEPS)
    }

    /// [`Scene::build`] after `previous`, the scene last built of the drawing, if there is one: **a top-level shape the document still holds as the scene before read it, with
    /// the members it holds, is copied from that scene and its cells are not read again** (`carry.rs` says when that is what a read gives). A scene built after a change reads the shapes
    /// the change wrote and the shapes that ask for a cell that holds a formula and no saved value, and what it gives is what [`Scene::build`] gives.
    pub fn build_after(previous: Option<&Scene>, doc: &Document, page: u32, revision: u64) -> Option<Scene> {
        Scene::build_with(doc, page, revision, false, WORKED_STEPS, previous)
    }

    /// [`Scene::build`] with `steps` for the cells that hold a formula and no saved value to be worked out in, in all (a test gives few): when they run out the cells left are read
    /// as saved, which is no value.
    pub fn build_within(doc: &Document, page: u32, revision: u64, steps: u64) -> Option<Scene> {
        Scene::build_with(doc, page, revision, false, steps, None)
    }

    /// [`Scene::build`] with **the members of every group read, whatever its `SelectMode` says**: a pointer is not offered a member of a group set to group only, but a
    /// tile that draws the group draws them (`stencils.rs`).
    pub(crate) fn build_all(doc: &Document, page: u32, revision: u64) -> Option<Scene> {
        Scene::build_with(doc, page, revision, true, WORKED_STEPS, None)
    }

    fn build_with(doc: &Document, page: u32, revision: u64, all_members: bool, steps: u64, previous: Option<&Scene>) -> Option<Scene> {
        let part = doc.page(page)?;
        let per_inch = units_per_inch(doc, page);
        let res = Resolver::new(doc);
        // The cells with a formula and no saved value are worked out with steps of this scene's own: its build, and the connection points it reads later.
        let budget = WorkedBudget::new(steps);
        let _scope = budget.enter();
        let worked = Worked::new(doc);
        let reading = Reading {
            doc,
            res: &res,
            worked: &worked,
            page,
            per_inch,
            all_members,
            visits: Cell::new(MAX_BLOCK_VISITS),
            polylines: Polylines::new(),
        };
        let stamp = Stamp { page, per_inch, all_members, masters: doc.masters.clone(), styles: doc.styles.clone() };
        let before = previous.filter(|scene| scene.carry.fits(&stamp));
        let mut carry = Carry::new(stamp);
        let mut items = Vec::new();
        let mut members = Vec::new();
        let mut kept = 0;
        for (index, shape) in part.shapes.iter().enumerate().take(MAX_ITEMS) {
            let Ok(at) = u32::try_from(index) else { continue };
            let start = Room::of(&reading, members.len());
            let (item_at, members_from) = (items.len(), members.len());
            let copied = before.and_then(|old| old.copy_for(shape, start));
            if let Some((span, item, below)) = copied {
                items.extend(item.map(copy_of));
                members.extend(below.iter().map(copy_of));
                kept += items.len().saturating_sub(item_at) + members.len().saturating_sub(members_from);
                carry.note_copy(&reading, span, start, (items.len() > item_at).then_some(item_at), members_from..members.len());
                continue;
            }
            let asked = worked.consulted();
            read_top(&reading, shape, at, &mut items, &mut members);
            // A shape that asked for a cell with a formula and no saved value is read again whenever it is wanted: what that gives depends on cells that are not its own.
            if worked.consulted() == asked {
                carry.note(
                    shape,
                    (start, Room::of(&reading, members.len())),
                    (items.len() > item_at).then_some(item_at),
                    members_from..members.len(),
                );
            }
        }
        let reads = Reads { read: (items.len() + members.len()).saturating_sub(kept), kept };
        let unread = part.shapes.len().saturating_sub(MAX_ITEMS);
        let mut index: HashMap<u32, usize> = items.iter().enumerate().rev().map(|(at, item)| (item.id, at)).collect();
        for (at, member) in members.iter().enumerate().rev() {
            // A member whose `ID` a top-level shape has too is reached through the top-level one (a hostile file).
            index.entry(member.id).or_insert(items.len() + at);
        }
        for connect in part.connects.iter().take(MAX_CONNECTS) {
            let which = match connect.from_part {
                Some(FROM_BEGIN) => 0,
                Some(FROM_END) => 1,
                _ => continue,
            };
            let Some(point) = connect.to_part.and_then(|to| to.checked_sub(TO_PART_BASE)) else { continue };
            let slot = index.get(&connect.from_sheet).copied().and_then(|at| items.get_mut(at)).and_then(|item| item.glue.get_mut(which));
            if let Some(slot) = slot {
                *slot = Some((connect.to_sheet, point));
            }
        }
        // A page whose layers are all plain costs nothing; a table of too many rows is read as having no standing (the engine's commands say so in words).
        let standing = page_standing(doc, page).unwrap_or_default();
        // A page too big to walk is read as protecting none: the engine's commands refuse it in words.
        let protected = diacraft_engine::draw::protect::unselectable(doc, page).unwrap_or_default();
        Some(Scene {
            page,
            revision,
            per_inch,
            items,
            unread,
            members,
            index,
            points: RefCell::new(HashMap::new()),
            standing,
            protected,
            worked: budget,
            reads,
            carry,
        })
    }

    /// What a read of `shape` with `room` left would give, taken from this scene if it read that very shape and the read would give the same (`carry.rs`): the span that read it, its item
    /// if it gave one, and its members. `None` where the shape has to be read.
    fn copy_for(&self, shape: &Arc<Shape>, room: Room) -> Option<(&carry::Span, Option<&Item>, &[Item])> {
        let span = self.carry.find(shape, room)?;
        let item = match span.item {
            Some(at) => Some(self.items.get(at)?),
            None => None,
        };
        Some((span, item, self.members.get(span.members.clone())?))
    }

    /// The shape with this `ID`: a top-level one, or a member of a group.
    pub fn get(&self, id: u32) -> Option<&Item> {
        let at = *self.index.get(&id)?;
        match at.checked_sub(self.items.len()) {
            Some(member) => self.members.get(member),
            None => self.items.get(at),
        }
    }

    /// Whether the shape is a snap and glue target for what it is in: a shape in no group is, and a member is when every group above it reads `IsSnapTarget` 1.
    pub(crate) fn is_snap_target(&self, item: &Item) -> bool {
        let mut at = item;
        // A chain of parents is as long as the groups nest, which the scene read to at most MAX_GROUP_DEPTH levels.
        for _ in 0..=MAX_GROUP_DEPTH + 1 {
            let Some(parent) = at.parent else { return true };
            match self.get(parent) {
                Some(group) if group.snap_members => at = group,
                _ => return false,
            }
        }
        false
    }

    /// The members of group `id`, in the group's order: a later one is in front of an earlier one.
    pub fn children_of(&self, id: u32) -> impl DoubleEndedIterator<Item = &Item> {
        self.members.iter().filter(move |member| member.parent == Some(id))
    }

    /// The top-level shape that `id` is, or is a member of at some depth.
    pub fn root_of(&self, id: u32) -> Option<u32> {
        let mut at = self.get(id)?;
        // A chain of parents is as long as the groups nest, which the scene read to at most MAX_GROUP_DEPTH levels.
        for _ in 0..=MAX_GROUP_DEPTH + 1 {
            match at.parent {
                Some(parent) => at = self.get(parent)?,
                None => return Some(at.id),
            }
        }
        None
    }

    /// What the page's layers make of the shape `id` (plain for a shape on no layer).
    pub fn standing(&self, id: u32) -> Standing {
        self.standing.get(&id).copied().unwrap_or_default()
    }

    /// Whether a click, a rubber band or Select All may pick the shape `id`: not when it is on a locked layer, or on hidden ones only, nor when its `LockSelect` is on while
    /// the drawing protects shapes (the engine's answer).
    pub fn selectable(&self, id: u32) -> bool {
        let st = self.standing(id);
        !(st.locked || st.hidden || self.protected.contains(&id))
    }

    /// The `ID`s of the top-level shapes that can be picked (see [`Scene::selectable`]), in the page's order.
    pub(crate) fn selectable_ids(&self) -> Vec<u32> {
        self.items.iter().filter(|item| self.selectable(item.id)).map(|item| item.id).collect()
    }

    /// The front-most member of group `group` at `p` (one level down), with `tol` inches of reach round a line: by its geometry, and where no member's geometry is there, by its text block.
    pub fn hit_child(&self, group: u32, p: P, tol: f64) -> Option<&Item> {
        met_first(|| self.children_of(group).rev(), p, tol, |member| self.selectable(member.id))
    }

    /// The front-most shape at `p`, with `tol` inches of reach round a line. **By its geometry first, and only where no shape's geometry is at `p` by its text block**: the topmost shape
    /// whose geometry is there is met exactly as it always was, and a click that is on no geometry meets the topmost shape that has a text block there (the name that sits under a shape,
    /// outside its frame). A shape's own text block, which the geometry of an ordinary shape covers, is never in the way of the shapes behind it.
    pub fn hit(&self, p: P, tol: f64) -> Option<&Item> {
        self.hit_where(p, tol, |_| true)
    }

    /// The front-most shape at `p` that `takes` and the layers allow a click to pick, by [`Scene::hit`]'s order: geometry first, then text blocks.
    pub(crate) fn hit_where(&self, p: P, tol: f64, takes: impl Fn(&Item) -> bool) -> Option<&Item> {
        met_first(|| self.items.iter().rev(), p, tol, |item| self.selectable(item.id) && takes(item))
    }

    /// The connection points of shape `id`, in inches, as the engine finds them. Read once per scene. **A `Connection` section of more than
    /// [`MAX_CONNECTION_ROWS`] rows (256), counted over the shape, its master and the styles before any is merged, is not read**, and the shape has
    /// none here, as the engine's snap reads them (a file can turn View > Connection Points on, and the reader allows 320,000
    /// rows a section). The Connector tool's marks and its pick of a point under the pointer read them here too.
    pub fn points(&self, doc: &Document, id: u32) -> Vec<Point> {
        if let Some(found) = self.points.borrow().get(&id) {
            return found.clone();
        }
        // The steps the points' cells may be worked out in are the scene's: all the shapes' points of a revision together are no more than the scene was given.
        let _scope = self.worked.enter();
        let read: Vec<Point> = connection_points_within(doc, self.page, id, MAX_CONNECTION_ROWS)
            .unwrap_or_default()
            .into_iter()
            .map(|p| Point { index: p.index, at: inches((p.x, p.y), self.per_inch) })
            .filter(|p| p.at.0.is_finite() && p.at.1.is_finite())
            .collect();
        self.points.borrow_mut().insert(id, read.clone());
        read
    }

    /// The place on the path of the connector or line `item` nearest `p`, within `reach` inches of it: the nearest point of any piece of its outline.
    pub(crate) fn nearest_on_path(&self, item: &Item, p: P, reach: f64) -> Option<P> {
        let mut best: Option<(f64, P)> = None;
        for piece in item.outline.iter().filter(|piece| piece.len() >= 2) {
            for w in piece.windows(2) {
                let ab = (w[1].0 - w[0].0, w[1].1 - w[0].1);
                let squared = ab.0 * ab.0 + ab.1 * ab.1;
                let t = if squared > 0.0 && squared.is_finite() {
                    (((p.0 - w[0].0) * ab.0 + (p.1 - w[0].1) * ab.1) / squared).clamp(0.0, 1.0)
                } else {
                    0.0
                };
                let q = (w[0].0 + ab.0 * t, w[0].1 + ab.1 * t);
                let d = distance(q, p);
                if d.is_finite() && best.is_none_or(|(least, _)| d < least) {
                    best = Some((d, q));
                }
            }
        }
        best.filter(|(d, _)| *d <= reach).map(|(_, q)| q)
    }

    /// The connection point of `id` nearest `p` and within `reach` inches of it.
    pub(crate) fn nearest_point(&self, doc: &Document, id: u32, p: P, reach: f64) -> Option<Point> {
        self.points(doc, id)
            .into_iter()
            .map(|point| (distance(point.at, p), point))
            .filter(|(d, _)| *d <= reach)
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, point)| point)
    }
}

/// The number a cell holds as the pointer reads it: saved, or for a cell with a formula and no saved value what the formula works out to; 0 for a cell that holds none and for one
/// that is not a finite number.
fn number(res: &Resolver<'_>, worked: &Worked<'_>, sheet: &SheetRef, name: &str) -> f64 {
    worked.number_at(res, sheet, &CellAddr::direct(name)).filter(|n| n.is_finite()).unwrap_or(0.0)
}

fn is_set(res: &Resolver<'_>, sheet: &SheetRef, name: &str) -> bool {
    res.resolve(sheet, &CellAddr::direct(name)).is_some_and(|found| found.formula.cell.is_some() || found.value.cell.is_some())
}

/// A page-space point in inches, from drawing units.
fn inches(p: P, per_inch: f64) -> P {
    (p.0 / per_inch, p.1 / per_inch)
}

/// The number the cell `name` of the shape `sheet` holds **as the renderer reads a cell of its look**: saved, or worked out; and for a shape that finds no value anywhere on the way **the root style's**
/// ("No Style" is the style every object has: `Resolver::root_standin`, the one rule the renderer and the formatting controls read by), and `default` for a cell the root style holds no
/// value of either. A shape of a stencil file that links to no style, or a document whose styles hold no line pattern, is read as the picture draws it.
fn look_number(res: &Resolver<'_>, worked: &Worked<'_>, sheet: &SheetRef, name: &str, default: f64) -> f64 {
    let addr = CellAddr::direct(name);
    let Some(found) = res.resolve(sheet, &addr) else { return default };
    if found.holds_unsaved_formula() || found.value.cell.is_some() {
        return worked.number_of(sheet, &addr, &found).filter(|n| n.is_finite()).unwrap_or(default);
    }
    let root = res.root_standin(sheet, &addr, &found);
    root.and_then(|root| root.value.cell.and_then(|cell| cell.value.as_ref().and_then(Value::number))).filter(|n| n.is_finite()).unwrap_or(default)
}

/// Whether the fill of the shape `sheet` shows on white paper: a pattern or a gradient does, and so does a solid colour that is neither the paper's white nor wholly clear. The colour is
/// read as the renderer reads it ([`read_cell`]): an index is one of the drawing's colours, and a shape with none is filled white.
fn fill_shows(doc: &Document, res: &Resolver<'_>, worked: &Worked<'_>, sheet: &SheetRef) -> bool {
    let n = |name: &str| look_number(res, worked, sheet, name, 0.0);
    let pattern = n("FillPattern");
    if pattern == 0.0 {
        return false;
    }
    if pattern != 1.0 || n("FillGradientEnabled") != 0.0 {
        return true;
    }
    if n("FillForegndTrans") >= 0.995 {
        return false;
    }
    let colour = match read_cell(doc, sheet, &CellAddr::direct("FillForegnd")) {
        CellValue::Color(colour) => Some(colour),
        CellValue::Num(at) => {
            let at = if at.is_finite() && (0.0..1.0e9).contains(&at) { at.round() as i64 } else { 0 };
            doc.color(at).or_else(|| doc.color(0))
        }
        CellValue::Text(_) | CellValue::Missing => None,
    };
    colour.is_some_and(|c| c.r.min(c.g).min(c.b) < PAPER_WHITE)
}

/// Whether the flag cell `name` of the section `key` is set, as the renderer reads a flag: any number but 0.
fn section_flag(res: &Resolver<'_>, worked: &Worked<'_>, sheet: &SheetRef, key: &SectionKey, name: &str) -> bool {
    worked.number_at(res, sheet, &CellAddr::in_section("Geometry", key.ix, name)).is_some_and(|n| n != 0.0)
}

/// The geometry of a shape as paths of points in its own frame (drawing units). Moves start a path, lines continue it, an ellipse is a
/// path of its own, an arc of an ellipse (angle 0) is walked, and every other kind of curve is followed by a straight piece to where it ends
/// (a hit test needs no more). **A `PolylineTo` walks the vertices of its `A`** as the page draws it, as far as `polylines` has room for them, and is a straight piece past that.
///
/// **A section that is hidden (`NoShow`) is left out**, as the renderer leaves it (a marker a group's member shows only for some Shape Data is there, in every variant, and hidden), and the points
/// of the others are all the budget is spent on. **A section's paths are painted** when [`SectionFlags::paint`] says the section has a stroke the shape draws (`LinePattern` not 0) or a fill (`FillPattern`
/// not 0): the page's rule, so a tile and a picture of the page agree on what is there.
fn paths_of(res: &Resolver<'_>, worked: &Worked<'_>, sheet: &SheetRef, size: (f64, f64), look: Look, polylines: &Polylines) -> Geometry {
    let (width, height) = size;
    let Some(keys) = res.effective_sections(sheet, "Geometry") else { return Geometry { runs: Vec::new(), all_hidden: false } };
    let mut runs: Vec<Run> = Vec::new();
    let mut budget = MAX_POINTS;
    let mut vertices = MAX_SHAPE_VERTICES;
    let mut shown = 0;
    let mut merged = Merged::default();
    for key in keys.iter().take(MAX_SECTIONS) {
        if section_flag(res, worked, sheet, key, "NoShow") {
            continue;
        }
        shown += 1;
        let flags = SectionFlags {
            no_fill: section_flag(res, worked, sheet, key, "NoFill"),
            no_line: section_flag(res, worked, sheet, key, "NoLine"),
            no_show: false,
        };
        let paint = flags.paint(look.fill_none);
        let ink = look.ink(paint.fill, paint.stroke);
        let painted = look.shown && (paint.fill || paint.stroke && look.line);
        let Some(rows) = merged.rows(res, sheet, key, budget) else { break };
        // Each path with the vertices it read from constructors.
        let mut paths: Vec<(Vec<P>, usize)> = Vec::new();
        let mut current: Vec<P> = Vec::new();
        let mut held = 0_usize;
        for row in rows.iter().take(MAX_ROWS) {
            let cell = |name: &str| row_number(worked, sheet, key, row, name);
            let kind = row.row_type.as_deref().unwrap_or("");
            match kind {
                "MoveTo" | "RelMoveTo" => {
                    paths.push((std::mem::take(&mut current), std::mem::take(&mut held)));
                    let (x, y) = (cell("X"), cell("Y"));
                    current.push(if kind == "RelMoveTo" { (x * width, y * height) } else { (x, y) });
                }
                // An arc of an ellipse whose axes lie along the shape's (angle 0), through a middle point `A`, `B`: walked, so that a round
                // end is round to the eye and to the pointer. At another angle it is followed by a straight piece like any other curve.
                "EllipticalArcTo" if cell("C").abs() < 1.0e-9 && !current.is_empty() => {
                    let from = current.last().copied().unwrap_or((0.0, 0.0));
                    current.extend(geom::elliptical_arc(from, (cell("A"), cell("B")), (cell("X"), cell("Y")), cell("D")));
                }
                "LineTo" | "ArcTo" | "EllipticalArcTo" | "PolylineTo" | "NURBSTo" | "SplineStart" | "SplineKnot" | "RelCubBezTo" | "RelLineTo" => {
                    // A polyline walks its own vertices on the way to where it ends.
                    if kind == "PolylineTo"
                        && let Some(polyline) = row_text(worked, sheet, key, row, "A").and_then(|text| polylines.read(&text, &mut vertices))
                    {
                        let (sx, sy) = (if polyline.x_is_share { width } else { 1.0 }, if polyline.y_is_share { height } else { 1.0 });
                        held = held.saturating_add(polyline.points.len());
                        current.extend(polyline.points.iter().map(|(x, y)| (x * sx, y * sy)));
                    }
                    let (x, y) = (cell("X"), cell("Y"));
                    current.push(if kind.starts_with("Rel") { (x * width, y * height) } else { (x, y) });
                }
                "Ellipse" => {
                    paths.push((std::mem::take(&mut current), std::mem::take(&mut held)));
                    paths.push((ellipse(cell("X"), cell("Y"), cell("A"), cell("B"), cell("C"), cell("D")), 0));
                }
                _ => {}
            }
            budget = budget.saturating_sub(1);
            if budget == 0 {
                break;
            }
        }
        paths.push((current, held));
        runs.extend(paths.into_iter().map(|(points, held)| Run { points, painted, ink, most: MAX_POINTS.saturating_add(held) }));
    }
    runs.retain(|run| !run.points.is_empty() && run.points.iter().all(|p| p.0.is_finite() && p.1.is_finite()));
    runs.iter_mut().for_each(|run| run.points.truncate(run.most));
    // Hidden for certain only when every section was looked at.
    Geometry { runs, all_hidden: !keys.is_empty() && keys.len() <= MAX_SECTIONS && shown == 0 }
}

/// The number the cell `name` of a geometry row holds: saved, or worked out for a cell with a formula and no saved value (on the row of the section `key`); 0 for a cell the row
/// does not hold and for one that is not a finite number.
fn row_number(worked: &Worked<'_>, sheet: &SheetRef, key: &SectionKey, row: &diacraft_engine::doc::EffectiveRow<'_>, name: &str) -> f64 {
    row.cells
        .iter()
        .find(|(n, _)| n.as_str() == name)
        .and_then(|(n, found)| {
            let addr = CellAddr { section: Some(key.clone()), row: Some(row.key.clone()), cell: n.clone() };
            worked.number_of(sheet, &addr, found)
        })
        .filter(|n| n.is_finite())
        .unwrap_or(0.0)
}

/// The text of the cell `name` of a geometry row, read as [`row_number`] reads a number: saved, or worked out for a cell with a formula and no saved value. `None` for a cell the row
/// does not hold and one with no value. A saved text is borrowed, so a long one costs no copy.
fn row_text<'a>(
    worked: &Worked<'_>,
    sheet: &SheetRef,
    key: &SectionKey,
    row: &diacraft_engine::doc::EffectiveRow<'a>,
    name: &str,
) -> Option<Cow<'a, str>> {
    let (n, found) = row.cells.iter().find(|(n, _)| n.as_str() == name)?;
    // The address is made only for a cell that is a cache of a formula or has none: a cell read as saved costs no clone of the names.
    if found.needs_working_out() || found.inherits_formula_cache() {
        let addr = CellAddr { section: Some(key.clone()), row: Some(row.key.clone()), cell: n.clone() };
        if worked.needs_working_out(sheet, &addr, found) {
            return worked.text_of(sheet, &addr, found).map(Cow::Owned);
        }
    }
    found.value.cell.and_then(|c| c.value.as_ref()).map(|v| Cow::Borrowed(v.text()))
}

/// An ellipse as a closed path: its centre, a point on its right and a point on its top, taken as axis-aligned. **The first point is repeated at the end**, as the corners of a polygon
/// are (a tile draws a path that comes back to where it began as an outline, and one that does not as a line with a gap in it).
fn ellipse(x: f64, y: f64, a: f64, _b: f64, _c: f64, d: f64) -> Vec<P> {
    let (rx, ry) = ((a - x).abs(), (d - y).abs());
    let mut points: Vec<P> = (0..ELLIPSE_SEGMENTS)
        .map(|i| {
            let angle = std::f64::consts::TAU * i as f64 / ELLIPSE_SEGMENTS as f64;
            (x + rx * angle.cos(), y + ry * angle.sin())
        })
        .collect();
    if let Some(first) = points.first().copied() {
        points.push(first);
    }
    points
}

/// What a click on the group at `sheet` picks: its `SelectMode`, found by inheritance, 1 when no cell gives one. A number that
/// is not 0 or 2 reads 1 (MS-VSDX treats 1 and 2 alike).
fn select_mode_of(res: &Resolver<'_>, worked: &Worked<'_>, sheet: &SheetRef) -> u8 {
    let held = worked.number_at(res, sheet, &CellAddr::direct("SelectMode")).filter(|n| n.is_finite());
    match held.map(|n| n.round() as i64) {
        Some(0) => 0,
        Some(2) => 2,
        _ => 1,
    }
}

/// Whether the shape shows any text: its own, or when it has none its master shape's (the renderer's rule: an own text with nothing in it shows nothing, and the master's plays no part).
fn shows_text(res: &Resolver<'_>, at: &ShapeRef, shape: &Shape) -> bool {
    let shows = |s: &Shape| !super::typing::text::shape_text(s).is_empty();
    if shape.text.is_some() {
        return shows(shape);
    }
    match res.master_step(at) {
        Ok(Some(step)) => res.shape(&step.shape).is_some_and(|master| shows(master)),
        _ => false,
    }
}

/// The box the shape's picture is drawn in, in the shape's own frame, cut to the frame as the renderer clips it (`crates/render/src/painting/picture.rs` `draw_picture`): for a shape
/// that holds a picture (`ForeignData` with a picture, its own or its master's, on a `Foreign` shape or one with data of its own) whose frame and box have a size above 0 and
/// cells that are numbers. **A picture is met inside this box whatever the shape's geometry says** (an org chart position's picture member draws no frame of its own);
/// `None` for a shape that draws no picture.
fn picture_box(res: &Resolver<'_>, worked: &Worked<'_>, sheet: &SheetRef, at: &ShapeRef, shape: &Shape, (w, h): (f64, f64)) -> Option<[P; 4]> {
    let holds = |s: &Shape| s.foreign.as_ref().is_some_and(|f| f.picture.is_some());
    let own = shape.foreign.is_some();
    if !(shape.kind == ShapeType::Foreign || own) {
        return None;
    }
    let pictured = if own { holds(shape) } else { matches!(res.master_step(at), Ok(Some(step)) if res.shape(&step.shape).is_some_and(|m| holds(m))) };
    if !pictured {
        return None;
    }
    // A cell that is no number reads 0, as the renderer reads it: a box of no size is no picture.
    let n = |name: &str| number(res, worked, sheet, name);
    let (iw, ih, ox, oy) = (n("ImgWidth"), n("ImgHeight"), n("ImgOffsetX"), n("ImgOffsetY"));
    if !(w > 0.0 && h > 0.0 && iw > 0.0 && ih > 0.0 && [w, h, iw, ih, ox, oy].iter().all(|v| v.is_finite())) {
        return None;
    }
    let (x0, y0, x1, y1) = (ox.max(0.0), oy.max(0.0), (ox + iw).min(w), (oy + ih).min(h));
    (x0 < x1 && y0 < y1).then_some([(x0, y0), (x1, y0), (x1, y1), (x0, y1)])
}

/// The pose of the shape at `sheet`.
fn read_pose(res: &Resolver<'_>, worked: &Worked<'_>, sheet: &SheetRef) -> Pose {
    let n = |name: &str| number(res, worked, sheet, name);
    Pose { pin: (n("PinX"), n("PinY")), loc: (n("LocPinX"), n("LocPinY")), angle: n("Angle"), flip_x: n("FlipX") != 0.0, flip_y: n("FlipY") != 0.0 }
}

/// The text block of the shape `shape` at `at` on the page, in inches, when it shows text (the corners in the order of the block's own frame): the frame, with the flips of the groups
/// the shape is in (`groups` are their poses), by the engine's own rule ([`text_block_in_frame`]) and carried through the shape's pose and the groups' as its outline is. `None` for a shape that
/// shows no text, and for a block whose corners are not numbers.
fn text_block_of(reading: &Reading<'_>, at: &ShapeRef, shape: &Shape, pose: &Pose, groups: &[Pose]) -> Option<[P; 4]> {
    if !shows_text(reading.res, at, shape) {
        return None;
    }
    let flips = groups.iter().fold((false, false), |(x, y), group| (x != group.flip_x, y != group.flip_y));
    let corners = text_block_in_frame(reading.res, reading.worked, &SheetRef::Shape(at.clone()), pose, flips);
    let on_page = corners.map(|corner| inches(groups.iter().fold(pose.up(corner), |q, group| group.up(q)), reading.per_inch));
    on_page.iter().all(|p| p.0.is_finite() && p.1.is_finite()).then_some(on_page)
}

/// One shape as an item, and its own pose: `None` for a shape that is not drawn (deleted from its master, or a guide). The item holds the shape's own text block; a group's members' are added
/// by whoever reads the members ([`read_members`], [`blocks_below`]).
fn read_item(reading: &Reading<'_>, place: &Place<'_>, shape: &Shape) -> Option<(Item, Pose)> {
    let (res, worked, page) = (reading.res, reading.worked, reading.page);
    if shape.del || shape.kind == ShapeType::Guide {
        return None;
    }
    let at = ShapeRef { owner: Owner::Page(page), path: place.path.clone() };
    let sheet = SheetRef::Shape(at.clone());
    let n = |name: &str| number(res, worked, &sheet, name);
    let pose = read_pose(res, worked, &sheet);
    let mut read = read::read_shape_parts(reading, place, shape, &pose, &at, &sheet);
    read::add_straight_connector(&mut read);
    read::add_picture(reading, place, &pose, &mut read);
    let open_line = read::is_open_line(reading, shape, &read, &sheet);
    let all: Vec<P> =
        read.corners.iter().copied().chain(read.outline.iter().flatten().copied()).chain(read.ends.into_iter().flat_map(|(a, b)| [a, b])).collect();
    let bounds = bounds_of(&all)?;
    let is_group = read.kind == Kind::Group || !shape.children.is_empty();
    let item = Item {
        id: shape.id,
        kind: read.kind,
        corners: read.corners,
        frame: read.frame,
        turned: pose.is_turned_or_flipped(),
        in_turned_group: place.groups.iter().any(Pose::is_turned_or_flipped),
        rotate_locked: read::turn_locked(read.kind, &n),
        size_locks: read::size_locks(read.kind, &n),
        no_obj_handles: n("NoObjHandles") != 0.0,
        no_align_box: n("NoAlignBox") != 0.0,
        select_mode: if read.kind == Kind::Group { select_mode_of(res, worked, &sheet) } else { 1 },
        holds_members: is_group && n("DontMoveChildren") != 0.0,
        snap_members: !is_group || !is_set(res, &sheet, "IsSnapTarget") || n("IsSnapTarget") != 0.0,
        pin: read.pin,
        parent: place.parent,
        degrees: pose.angle.to_degrees(),
        open_line,
        outline: read.outline,
        painted: read.painted,
        inks: read.inks,
        hidden: read.hidden,
        text_blocks: read.own_block.into_iter().collect(),
        ends: read.ends,
        glue: [None, None],
        bounds,
    };
    Some((item, pose))
}

/// Appends `more` to `blocks` up to [`MAX_BLOCKS`].
fn add_blocks(blocks: &mut Vec<[P; 4]>, more: impl IntoIterator<Item = [P; 4]>) {
    let room = MAX_BLOCKS.saturating_sub(blocks.len());
    blocks.extend(more.into_iter().take(room));
}

/// The text blocks of the shapes below `group` (at `path`, with its own pose first among `groups`), at every depth, **without reading them as items**: the labels of a group whose members are
/// not offered to the pointer (`SelectMode` 0, here or above) are met all the same. Stops at [`MAX_GROUP_DEPTH`] levels, at [`MAX_BLOCKS`] blocks and when the page's visits are spent.
fn blocks_below(reading: &Reading<'_>, group: &Shape, path: &[u32], groups: &[Pose], out: &mut Vec<[P; 4]>) {
    if groups.len() > MAX_GROUP_DEPTH {
        return;
    }
    for (index, child) in group.children.iter().enumerate() {
        if out.len() >= MAX_BLOCKS || reading.visits.get() == 0 {
            return;
        }
        reading.visits.set(reading.visits.get().saturating_sub(1));
        let Ok(at) = u32::try_from(index) else { continue };
        if child.del || child.kind == ShapeType::Guide {
            continue;
        }
        let mut child_path = path.to_vec();
        child_path.push(at);
        let child_ref = ShapeRef { owner: Owner::Page(reading.page), path: child_path.clone() };
        let pose = read_pose(reading.res, reading.worked, &SheetRef::Shape(child_ref.clone()));
        add_blocks(out, text_block_of(reading, &child_ref, child, &pose, groups));
        if child.kind == ShapeType::Group {
            let mut inner = vec![pose];
            inner.extend_from_slice(groups);
            blocks_below(reading, child, &child_path, &inner, out);
        }
    }
}

/// Reads the members of `group` (at `path`, with its own pose first among `groups`) and, below them, the members of the groups among them, into
/// `out`. Stops at [`MAX_GROUP_DEPTH`] levels and when [`MAX_MEMBERS`] have been read. **Gives the text blocks of the members at every depth** (those of the groups that are not read
/// are looked into by [`blocks_below`]); each member that is a group holds those below it.
fn read_members(reading: &Reading<'_>, group: &Shape, path: &[u32], groups: &[Pose], out: &mut Vec<Item>) -> Vec<[P; 4]> {
    let mut blocks = Vec::new();
    if groups.len() > MAX_GROUP_DEPTH {
        return blocks;
    }
    for (index, child) in group.children.iter().enumerate() {
        if out.len() >= MAX_MEMBERS {
            return blocks;
        }
        let Ok(at) = u32::try_from(index) else { continue };
        let mut child_path = path.to_vec();
        child_path.push(at);
        let place = Place { path: child_path.clone(), groups, parent: Some(group.id) };
        let Some((item, pose)) = read_item(reading, &place, child) else { continue };
        // A group set to group only has no members to offer, and none of the groups inside it either (every ancestor counts).
        let is_group = item.kind == Kind::Group;
        let has_members = is_group && (item.select_mode != 0 || reading.all_members);
        add_blocks(&mut blocks, item.text_blocks.iter().copied());
        let slot = out.len();
        out.push(item);
        if is_group {
            let mut inner = vec![pose];
            inner.extend_from_slice(groups);
            let mut below = Vec::new();
            if has_members {
                below = read_members(reading, child, &child_path, &inner, out);
            } else {
                blocks_below(reading, child, &child_path, &inner, &mut below);
            }
            add_blocks(&mut blocks, below.iter().copied());
            if let Some(member) = out.get_mut(slot) {
                add_blocks(&mut member.text_blocks, below);
            }
        }
    }
    blocks
}

/// Reads the top-level shape `shape`, which is the shape at place `at` of the page, and the members of the group it is, onto `items` and `members`: nothing for a shape that is not drawn.
fn read_top(reading: &Reading<'_>, shape: &Shape, at: u32, items: &mut Vec<Item>, members: &mut Vec<Item>) {
    let place = Place { path: vec![at], groups: &[], parent: None };
    let Some((mut item, pose)) = read_item(reading, &place, shape) else { return };
    if item.kind == Kind::Group {
        // The labels of a group are its members' text blocks, at every depth, whether or not the members are offered to the pointer.
        let has_members = item.select_mode != 0 || reading.all_members;
        let mut below = Vec::new();
        if has_members {
            below = read_members(reading, shape, &[at], &[pose], members);
        } else {
            blocks_below(reading, shape, &[at], &[pose], &mut below);
        }
        add_blocks(&mut item.text_blocks, below);
    }
    items.push(item);
}

/// The first of the items `items` makes (front to back) that `takes` and whose geometry is at `p`, else the first that `takes` and has a text block at `p`.
fn met_first<'a, I: Iterator<Item = &'a Item>>(items: impl Fn() -> I, p: P, tol: f64, takes: impl Fn(&Item) -> bool) -> Option<&'a Item> {
    items().find(|item| takes(item) && item.hit(p, tol)).or_else(|| items().find(|item| takes(item) && item.hit_text(p, tol)))
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/ui-egui/src/edit/scene/hits.rs"]
mod hits;

#[cfg(test)]
#[path = "../../../../unit-tests/crates/ui-egui/src/edit/scene/tests.rs"]
mod tests;
