//! The shapes of a page, indexed by area, for the snaps that reach other shapes (`docs/commands/page.md`).
//!
//! A drag asks what is near the pointer at every move, and a page may hold 100,000 shapes (`MAX_SHAPES_PER_PAGE` is a million), so the page is read
//! **once** into a [`ShapeIndex`]: the box of each of its first [`MAX_INDEXED`] top-level shapes, in paper inches, put into the buckets of a uniform
//! grid it covers. A query is the buckets its window touches and the shapes in them: its cost is the shapes near the window, and not the shapes of
//! the page, and a hostile page costs a capped number of visits ([`MAX_VISITS`], [`MAX_BUCKETS_PER_SHAPE`], [`COORD_LIMIT`]). A shape deleted from
//! its master, a guide, a one-dimensional shape (a connector), one whose box is not a finite number and the members of a group (a group is one box,
//! as if its `IsSnapTarget` were 0) are not indexed. The counts are plain fields, so that a test holds the
//! work to a number and not to a time ([`ShapeIndex::read`], and [`Gathered::examined`] for a query).

mod rect;

pub use rect::Rect;

use std::collections::HashMap;

use diacraft_doc::{CellAddr, Document, Owner, ShapeRef, ShapeType, SheetRef};

use super::geometry::{OutlineWork, PathBox};
use crate::draw::Reader;
use crate::draw::connector_split::is_connector;

/// The most top-level shapes of a page that are read into the index, in page order: 10,000 (the window makes the page's index ready off its own
/// thread). Reading a shape's frame is a handful of cells resolved through its master and styles, 8 to 12 microseconds: 10,000 shapes cost about 100
/// milliseconds, which the window pays on a thread of its own (`ui-egui` `snap_reader.rs`) and a command on the thread that runs it. A page with more
/// has [`ShapeIndex::truncated`] set, and the shapes after these are not snap targets.
pub const MAX_INDEXED: usize = 10_000;

/// The most buckets one shape may cover before it is a big shape, one of a list every query looks at first. **None is left out**: the list has no
/// size of its own, and each of its entries is a visit counted against the same [`MAX_VISITS`] as a bucket entry is, so a page of thousands of huge
/// shapes costs the cap and a query that reaches it is cut (and says so), as it is in a crowded bucket.
pub const MAX_BUCKETS_PER_SHAPE: usize = 16;

/// The most bucket entries one query looks at (a shape in several buckets is an entry in each): the cap that bounds a gather, whatever sits in the
/// buckets it meets. A query that reaches it is cut, and says so. A shape is in at most [`MAX_BUCKETS_PER_SHAPE`] buckets, so a window of a few
/// inches on a crowded page is far under it (2,500 squares over one spot made a gather push and sort a million ids). The buckets are visited from the
/// middle of the window outward (the ring of buckets at each distance from the middle one in turn), so that when the visits run out it is the shapes
/// farthest from the pointer that are not looked at, and not the ones under it.
pub const MAX_VISITS: usize = 4_096;

/// The farthest a coordinate may be from the origin, in paper inches, to name a bucket: a box beyond it is put in the farthest one.
pub const COORD_LIMIT: f64 = 1.0e6;

/// The most buckets in each direction a query window may cover: a window wider than this many buckets is cut to the part round its middle.
const MAX_WINDOW_BUCKETS: i64 = 48;

/// The heap block of an item's path, a bucket's table entry and entries, a big shape's entry and a table entry of an `ID`, in bytes ([`price_index`]).
pub(super) const ITEM_HEAP: usize = 16;
pub(super) const BUCKET: usize = 64;
pub(super) const BUCKET_ENTRY: usize = 4;
pub(super) const BIG_ENTRY: usize = 4;
pub(super) const ID_ENTRY: usize = 16;

/// How many steps of the largest coordinate a corner may lie off from where its shape's own sides put it, for the rounding of the numbers it was made of (a corner is a sum
/// of a pin as far from the origin as the page goes and a product by the shape's turn, through a group's transform or several).
const CORNER_STEPS: f64 = 16.0;

/// One indexed shape.
#[derive(Clone, Debug)]
pub struct Item {
    pub id: u32,
    /// The corners of the shape's box on the page, in the order of its own frame: (0, 0) first.
    pub corners: [P; 4],
    /// The axis-aligned box round the corners: the shape's alignment box.
    pub bbox: Rect,
    /// Where the shape is, to read what a query needs of it (connection points, geometry).
    pub at: ShapeRef,
    /// Whether the shape draws a line: its `LinePattern`, read through its master and styles, is not 0 (spec R48). A cell found nowhere is no
    /// pattern set, and the shape keeps its lines: only a pattern of 0 takes them.
    pub line: bool,
    /// The shape's `Angle` cell, in radians: what a turn matches (row 7). It is the shape's own turn, a flipped shape's included.
    pub angle: f64,
    /// The direction of the shape's own x axis on the page, from the cells: its `Angle`, and a half turn more for a flip in x. The corners say it too (`atan2` of the x edge), but far
    /// from the origin only to the rounding of the corners, and a line along the shape's own side is that angle times its distance from the origin off.
    pub frame_angle: f64,
    /// For a shape turned by other than whole quarter turns: the level and upright box round every path it draws, built when the index is
    /// made under the page's budget. `None` for a shape that is not turned, one that draws no path, and one the budget could not pay for (`bounds_by_corners`).
    pub path_box: Option<Rect>,
    /// Whether the shape is turned and its box round its paths was left out for what it costs: the page's budget could not pay for a section, or the tree is of more than
    /// [`super::geometry::MAX_BOX_MEMBERS`] shapes. A shape that draws no path is not cut: it has nothing to pay for.
    pub path_cut: bool,
}

/// The indexed shapes of one page.
#[derive(Debug)]
pub struct ShapeIndex {
    cell: f64,
    items: Vec<Item>,
    buckets: HashMap<(i64, i64), Vec<u32>>,
    big: Vec<u32>,
    /// Where each indexed shape is in `items`, by its `ID` (the adapter asks for a shape by the `Id` the targets name).
    by_id: HashMap<u32, u32>,
    /// How many top-level shapes of the page were read to make the index: at most [`MAX_INDEXED`], whatever the page holds.
    pub read: usize,
    /// How many top-level shapes the page holds.
    pub total: usize,
    /// Whether some shape of the page is not in the index: the page holds more than [`MAX_INDEXED`].
    pub truncated: bool,
    /// How many turned shapes have the box round their paths, and how many turned shapes keep the box round their corners because the page's budget could not pay for
    /// their paths, they draw none, or they are a group of too many members.
    pub bounds_by_paths: usize,
    pub bounds_by_corners: usize,
    /// How many of the turned shapes kept the box round their corners for what their paths cost (`Item::path_cut`): the page budget spent, and not a shape that draws
    /// nothing. A result that lines up by these boxes says so (`truncated`).
    pub bounds_cut: usize,
    /// What the page's boxes cost: the page's budget, spent.
    pub box_cost: OutlineWork,
    /// How many members of groups are in the index, within the cap of [`MAX_INDEXED`] shapes in all: those of the groups that read `IsSnapTarget` 1.
    pub members: usize,
    /// The group each indexed member is in, by `ID`: the shapes that a move leaves out are those named and what they hold.
    pub(super) parents: HashMap<u32, u32>,
}

/// What a query found near a window.
#[derive(Debug, Default)]
pub struct Gathered<'a> {
    /// The shapes whose box meets the window, the nearest to the window's middle first, at most the limit asked for.
    pub items: Vec<&'a Item>,
    /// How many shapes the query looked at, each once: the work it did, whatever the page holds.
    pub examined: usize,
    /// How many bucket entries it visited, a shape in several buckets once for each: at most [`MAX_VISITS`].
    pub visited: usize,
    /// Whether the window held more than the limit, or the visits ran out before the buckets did.
    pub cut: bool,
}

/// A point in paper inches, x right and y up.
pub type P = (f64, f64);

impl ShapeIndex {
    /// Reads page `page`: the box of each top-level shape (up to `limit`, which is [`MAX_INDEXED`] for a page the engine reads), in paper inches, `k` being the drawing
    /// units to a paper inch.
    /// The size of a bucket follows the shapes: twice the median of their longer sides, between a quarter of an inch and eight, so that a bucket holds a
    /// few shapes on a crowded page and a few inches of an empty one.
    pub(crate) fn build(doc: &Document, page: u32, k: f64, limit: usize) -> ShapeIndex {
        let mut index = ShapeIndex::empty();
        let Some(page_ref) = doc.page(page) else { return index };
        index.total = page_ref.shapes.len();
        let reader = Reader::new(doc);
        let mut found: Vec<Item> = Vec::new();
        for (i, shape) in page_ref.shapes.iter().enumerate() {
            if i >= limit {
                index.truncated = true;
                break;
            }
            index.read += 1;
            if shape.del || shape.kind == ShapeType::Guide {
                continue;
            }
            let Ok(position) = u32::try_from(i) else { break };
            let at = ShapeRef { owner: Owner::Page(page), path: vec![position] };
            if reader.is_one_d(&SheetRef::Shape(at.clone())) {
                continue;
            }
            if let Some(item) = item_at(&reader, shape.id, at, k) {
                found.push(item);
            }
        }
        // The members of the groups that read `IsSnapTarget` 1 are targets too, within the same cap.
        let members = super::members::read(&reader, page, &page_ref.shapes, (index.read, k, limit), &mut found);
        index.parents = members.parents;
        index.members = members.count;
        index.truncated |= members.cut;
        // The box round the paths of each turned shape, under one budget for the page, charged before each section is built.
        let mut budget = super::geometry::Budget::page();
        for item in &mut found {
            if !is_turned(&item.corners) {
                continue;
            }
            match super::geometry::path_box(&reader, doc, &item.at, k, &mut budget) {
                PathBox::Box(b) => {
                    item.path_box = Some(Rect { x0: b.x0, y0: b.y0, x1: b.x1, y1: b.y1 });
                    index.bounds_by_paths += 1;
                }
                PathBox::Nothing => index.bounds_by_corners += 1,
                PathBox::Cut => {
                    item.path_cut = true;
                    index.bounds_by_corners += 1;
                    index.bounds_cut += 1;
                }
            }
        }
        index.box_cost = budget.spent();
        index.filled(found)
    }

    /// The lines of page `page` (its one-dimensional shapes that are no connectors), up to `limit` shapes of the page: each by the box round what it draws, or the box round its
    /// corners for one whose paths the page's budget cannot pay for. They are no targets of their own: the pointer is looked for near them (`extend/hover.rs`).
    pub(crate) fn of_lines(doc: &Document, page: u32, k: f64, limit: usize) -> ShapeIndex {
        let mut index = ShapeIndex::empty();
        let Some(page_ref) = doc.page(page) else { return index };
        index.total = page_ref.shapes.len();
        let reader = Reader::new(doc);
        let mut budget = super::geometry::Budget::page();
        let mut found: Vec<Item> = Vec::new();
        for (i, shape) in page_ref.shapes.iter().enumerate() {
            if i >= limit {
                index.truncated = true;
                break;
            }
            index.read += 1;
            let Ok(position) = u32::try_from(i) else { break };
            let at = ShapeRef { owner: Owner::Page(page), path: vec![position] };
            let sheet = SheetRef::Shape(at.clone());
            if shape.del || shape.kind == ShapeType::Guide || !reader.is_one_d(&sheet) || is_connector(&reader, &sheet) {
                continue;
            }
            let corners = reader.corners(&at).map(|p| (p.0 / k, p.1 / k));
            let drawn = super::geometry::path_box(&reader, doc, &at, k, &mut budget);
            let bbox = if let PathBox::Box(b) = drawn { Some(Rect { x0: b.x0, y0: b.y0, x1: b.x1, y1: b.y1 }) } else { Rect::round(&corners) };
            let Some(bbox) = bbox else { continue };
            let line = draws_line(&reader, &at);
            found.push(Item {
                id: shape.id,
                corners,
                bbox,
                at,
                line,
                angle: 0.0,
                frame_angle: 0.0,
                path_box: None,
                path_cut: matches!(drawn, PathBox::Cut),
            });
        }
        index.box_cost = budget.spent();
        index.filled(found)
    }

    fn empty() -> ShapeIndex {
        ShapeIndex {
            cell: 1.0,
            items: Vec::new(),
            buckets: HashMap::new(),
            big: Vec::new(),
            by_id: HashMap::new(),
            read: 0,
            total: 0,
            truncated: false,
            bounds_by_paths: 0,
            bounds_by_corners: 0,
            bounds_cut: 0,
            box_cost: OutlineWork::default(),
            members: 0,
            parents: HashMap::new(),
        }
    }

    /// The index with `found` in it, its buckets sized by them.
    fn filled(mut self, found: Vec<Item>) -> ShapeIndex {
        let mut sides: Vec<f64> = found.iter().map(|i| i.bbox.width().max(i.bbox.height())).filter(|s| s.is_finite()).collect();
        sides.sort_by(f64::total_cmp);
        let median = sides.get(sides.len() / 2).copied().unwrap_or(1.0);
        self.cell = (2.0 * median).clamp(0.25, 8.0);
        for item in found {
            self.insert(item);
        }
        self
    }

    fn insert(&mut self, item: Item) {
        let Ok(number) = u32::try_from(self.items.len()) else {
            self.truncated = true;
            return;
        };
        self.by_id.entry(item.id).or_insert(number);
        let (x0, x1) = (bucket_of(item.bbox.x0, self.cell), bucket_of(item.bbox.x1, self.cell));
        let (y0, y1) = (bucket_of(item.bbox.y0, self.cell), bucket_of(item.bbox.y1, self.cell));
        let count = (x1 - x0 + 1).saturating_mul(y1 - y0 + 1);
        if count > MAX_BUCKETS_PER_SHAPE as i64 {
            self.big.push(number);
        } else {
            for bx in x0..=x1 {
                for by in y0..=y1 {
                    self.buckets.entry((bx, by)).or_default().push(number);
                }
            }
        }
        self.items.push(item);
    }

    /// The shapes whose box meets `window`, nearest to the window's middle first, at most `limit` of them. `skip` says which `ID`s never count (the
    /// shapes being moved).
    pub fn gather(&self, window: &Rect, limit: usize, skip: &dyn Fn(u32) -> bool) -> Gathered<'_> {
        let mut out = Gathered::default();
        // Which shapes were looked at: a bit for each, so that a shape in many buckets is looked at once and nothing is sorted.
        let mut seen = vec![0u64; self.items.len().div_ceil(64)];
        let mut hits: Vec<(f64, &Item)> = Vec::new();
        // The big shapes first: every query meets them. Each is a visit.
        let mut more = self.big.iter().all(|number| self.visit(*number, window, skip, &mut seen, &mut out, &mut hits));
        if more && window.x0.is_finite() && window.y0.is_finite() && window.x1.is_finite() && window.y1.is_finite() {
            let (mut x0, mut x1) = (bucket_of(window.x0, self.cell), bucket_of(window.x1, self.cell));
            let (mut y0, mut y1) = (bucket_of(window.y0, self.cell), bucket_of(window.y1, self.cell));
            // A window wider than the bound is cut to the part round its middle.
            for (lo, hi) in [(&mut x0, &mut x1), (&mut y0, &mut y1)] {
                if *hi - *lo + 1 > MAX_WINDOW_BUCKETS {
                    let mid = *lo + (*hi - *lo) / 2;
                    *lo = mid - MAX_WINDOW_BUCKETS / 2;
                    *hi = mid + MAX_WINDOW_BUCKETS / 2 - 1;
                }
            }
            // The buckets in rings round the middle one: the middle, then the eight round it, then the sixteen round those, and so on to the window's edge.
            let (cx, cy) = (x0 + (x1 - x0) / 2, y0 + (y1 - y0) / 2);
            let rings = (cx - x0).max(x1 - cx).max(cy - y0).max(y1 - cy);
            'rings: for r in 0..=rings {
                for (bx, by) in ring(cx, cy, r) {
                    if bx < x0 || bx > x1 || by < y0 || by > y1 {
                        continue;
                    }
                    let Some(list) = self.buckets.get(&(bx, by)) else { continue };
                    more = list.iter().all(|number| self.visit(*number, window, skip, &mut seen, &mut out, &mut hits));
                    if !more {
                        break 'rings;
                    }
                }
            }
        }
        hits.sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.id.cmp(&b.1.id)));
        out.cut |= hits.len() > limit;
        hits.truncate(limit);
        out.items = hits.into_iter().map(|(_, item)| item).collect();
        out
    }

    /// One bucket entry of a gather: the shape `number`, looked at once however many buckets it is in. `false` when the visits have run out.
    fn visit<'a>(
        &'a self,
        number: u32,
        window: &Rect,
        skip: &dyn Fn(u32) -> bool,
        seen: &mut [u64],
        out: &mut Gathered<'a>,
        hits: &mut Vec<(f64, &'a Item)>,
    ) -> bool {
        if out.visited >= MAX_VISITS {
            out.cut = true;
            return false;
        }
        out.visited += 1;
        let (word, bit) = (number as usize / 64, number % 64);
        let Some(slot) = seen.get_mut(word) else { return true };
        if *slot >> bit & 1 == 1 {
            return true;
        }
        *slot |= 1 << bit;
        let Some(item) = self.items.get(number as usize) else { return true };
        out.examined += 1;
        if !self.skipped(item.id, skip) && item.bbox.meets(window) {
            hits.push((item.bbox.distance_to(window.centre()), item));
        }
        true
    }

    /// Whether the shape `id` is one `skip` names or a member of one, at any depth: the members of a group that moves move with it.
    pub(super) fn skipped(&self, id: u32, skip: &dyn Fn(u32) -> bool) -> bool {
        let mut at = id;
        // A chain of parents is as long as the groups nest, which the walk read to at most MAX_SHAPE_DEPTH levels.
        for _ in 0..=diacraft_doc::MAX_SHAPE_DEPTH {
            if skip(at) {
                return true;
            }
            match self.parents.get(&at) {
                Some(parent) => at = *parent,
                None => return false,
            }
        }
        false
    }

    /// The groups that the members among `ids` are in, at any depth: what a drag of a member does not snap to, since the box of the group is the box of the shapes it holds, this one's among them.
    pub(super) fn groups_of(&self, ids: &[u32]) -> std::collections::HashSet<u32> {
        let mut out = std::collections::HashSet::new();
        for id in ids {
            let mut at = *id;
            for _ in 0..=diacraft_doc::MAX_SHAPE_DEPTH {
                match self.parents.get(&at) {
                    Some(parent) if out.insert(*parent) => at = *parent,
                    _ => break,
                }
            }
        }
        out
    }

    /// What the index holds in memory, in bytes, **estimated** from the number of its entries (`price_index`): each item with the heap block of its path, each bucket with its
    /// entries, the list of big shapes and the table of `ID`s. On pages of 10,000 shapes the index takes 398 to 455 bytes a shape of the heap (`reads.rs`:
    /// `measure_what_a_kept_read_holds`) and this says 380 to 404, up to 15 percent less. A kept page is charged more than it holds all the same, since its targets are
    /// priced over what they take ([`SnapPage::held_bytes`](super::SnapPage::held_bytes)).
    pub fn held_bytes(&self) -> usize {
        let in_buckets: usize = self.buckets.values().map(Vec::len).sum();
        price_index(self.items.len(), self.buckets.len(), in_buckets, self.big.len(), self.by_id.len().saturating_add(self.parents.len()))
    }

    /// The indexed shapes, in page order.
    pub fn items(&self) -> &[Item] {
        &self.items
    }

    /// The indexed shape with `ID` `id`.
    pub fn find(&self, id: u32) -> Option<&Item> {
        self.by_id.get(&id).and_then(|n| self.items.get(*n as usize))
    }

    /// How many shapes are in the index.
    pub fn len(&self) -> usize {
        self.items.len()
    }

    /// Whether no shape is in the index.
    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }
}

/// What an index of `items` shapes holds in memory, in bytes: each item (its size and 16 bytes for the heap block of its path), each of the `buckets` (64 bytes), each of the
/// `in_buckets` entries of the buckets (4), each of the `big` shapes (4) and each of the `ids` of the table of `ID`s (16), and **half again** over the sum.
pub(super) fn price_index(items: usize, buckets: usize, in_buckets: usize, big: usize, ids: usize) -> usize {
    let item = std::mem::size_of::<Item>().saturating_add(ITEM_HEAP);
    let bytes = items
        .saturating_mul(item)
        .saturating_add(buckets.saturating_mul(BUCKET))
        .saturating_add(in_buckets.saturating_mul(BUCKET_ENTRY))
        .saturating_add(big.saturating_mul(BIG_ENTRY))
        .saturating_add(ids.saturating_mul(ID_ENTRY));
    bytes.saturating_add(bytes / 2)
}

/// The buckets at the distance `r` (the larger of the two differences in x and y) from the bucket `(cx, cy)`: that one alone for 0, else the sides of the square
/// round it, each bucket once. At most `8 r` of them.
fn ring(cx: i64, cy: i64, r: i64) -> impl Iterator<Item = (i64, i64)> {
    let across = (cx - r..=cx + r).flat_map(move |bx| if r == 0 { vec![(bx, cy)] } else { vec![(bx, cy - r), (bx, cy + r)] });
    let down = (cy - r + 1..=cy + r - 1).flat_map(move |by| [(cx - r, by), (cx + r, by)]);
    across.chain(down)
}

/// Whether the shape draws a line ([`Item::line`]).
fn draws_line(reader: &Reader<'_>, at: &ShapeRef) -> bool {
    let sheet = SheetRef::Shape(at.clone());
    !(reader.is_set(&sheet, &CellAddr::direct("LinePattern")) && reader.number(&sheet, "LinePattern") == 0.0)
}

/// The indexed form of the shape `id` at `at` on the page, `k` being the drawing units to a paper inch: its box, its line and its turn. `None` for a shape whose box is no finite number.
pub(super) fn item_at(reader: &Reader<'_>, id: u32, at: ShapeRef, k: f64) -> Option<Item> {
    let corners = reader.corners(&at).map(|p| (p.0 / k, p.1 / k));
    let bbox = Rect::round(&corners)?;
    let sheet = SheetRef::Shape(at.clone());
    let line = draws_line(reader, &at);
    let angle = reader.number(&sheet, "Angle");
    let pose = reader.pose(&sheet);
    let frame_angle = pose.angle + if pose.flip_x { std::f64::consts::PI } else { 0.0 };
    Some(Item { id, corners, bbox, at, line, angle, frame_angle, path_box: None, path_cut: false })
}

#[expect(clippy::cast_possible_truncation, reason = "the coordinate is clamped to COORD_LIMIT and the cell to 0.25-8, so it fits i64")]
fn bucket_of(v: f64, cell: f64) -> i64 {
    let v = v.clamp(-COORD_LIMIT, COORD_LIMIT);
    (v / cell).floor() as i64
}

/// The rounding noise on the corners of a shape's box, in paper inches: [`CORNER_STEPS`] steps of the largest coordinate, a step being `f64::EPSILON` times
/// the number. A box held square to itself and to the page by a fixed tolerance in its own length is no box at 1e8 inches, where a corner is only known to 1.5e-8: the
/// tolerance is that and the noise.
pub(super) fn corner_noise(c: &[P; 4]) -> f64 {
    CORNER_STEPS * f64::EPSILON * c.iter().map(|p| p.0.abs().max(p.1.abs())).fold(0.0, f64::max)
}

/// Whether the box a shape's corners make is turned by other than whole quarter turns (a box that is not a rectangle is not turned: it is framed by its bounds). Its sides are
/// square to each other within a billionth of the longer one's length and the noise of the corners ([`corner_noise`]), and it is turned when its angle is off a quarter turn by more
/// than a billionth of a radian and the noise over its side. A box smaller than the noise of its corners has no angle to read: it is not turned.
pub(super) fn is_turned(c: &[P; 4]) -> bool {
    let (u, v) = ((c[1].0 - c[0].0, c[1].1 - c[0].1), (c[3].0 - c[0].0, c[3].1 - c[0].1));
    let (lu, lv) = (u.0.hypot(u.1), v.0.hypot(v.1));
    if !(lu.is_finite() && lv.is_finite() && lu > 0.0 && lv > 0.0) {
        return false;
    }
    let (noise, longest) = (corner_noise(c), lu.max(lv));
    if noise >= lu.min(lv) || (u.0 * v.0 + u.1 * v.1).abs() > 1.0e-9 * longest * longest + 4.0 * noise * longest {
        return false;
    }
    let tolerance = 1.0e-9 + 2.0 * noise / lu;
    let q = u.1.atan2(u.0).rem_euclid(std::f64::consts::FRAC_PI_2);
    q > tolerance && std::f64::consts::FRAC_PI_2 - q > tolerance
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/engine/src/snap/index/tests.rs"]
mod tests;
