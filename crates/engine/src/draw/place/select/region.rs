//! The polygon of a selection by region: its checks, its box and the scans of the shapes it takes.

use std::collections::{HashMap, HashSet};

use diacraft_doc::{Document, Shape, ShapeList, ShapeRef, ShapeType, SheetRef};
use diacraft_sort::SharedSort as _;
use kurbo::Shape as _;

use super::{
    MAX_SELECT_POINTS, MAX_SELECT_REGION_SHAPES, MAX_SHAPE_POINTS, Picked, as_rect, box_inside, flatten, normalised, partly, pieces_of, top_ref,
    wholly,
};
use crate::draw::layers::{Layer, MemberBudget, read_layers, shape_layers_worked, standing_of};
use crate::draw::protect::unselectable;
use crate::draw::{Problem, Reader, units_per_inch};
use crate::snap::{Budget, P, Purpose, Rect, outline_for};

/// The polygon of a region, its box and the net it may be.
pub(super) struct Region {
    poly: Vec<P>,
    pbox: Rect,
    rect: Option<Rect>,
    partial: bool,
}

/// A shape of the page that passed the checks before its paths are read.
struct Placed {
    at: ShapeRef,
    corners: [P; 4],
    cbox: Rect,
    one_d: bool,
}

/// The page, layers and budgets one selection by region reads its shapes with.
struct Scan<'a, 'd> {
    page: u32,
    reader: &'a Reader<'d>,
    k: f64,
    table: &'a HashMap<u32, &'a Layer>,
    needs_lists: bool,
    protected: &'a HashSet<u32>,
    region: &'a Region,
    budget: Budget,
    tally: MemberBudget,
    out: Picked,
}

impl Scan<'_, '_> {
    /// Takes one top shape of the page when its box, its layers, `LockSelect` and its paths leave it in the region.
    fn shape(&mut self, index: usize, shape: &Shape) -> Result<(), Problem> {
        self.out.looked_at += 1;
        if shape.del || shape.kind == ShapeType::Guide {
            return Ok(());
        }
        let Some(at) = top_ref(self.page, index) else { return Ok(()) };
        let corners = self.reader.corners(&at).map(|p| (p.0 / self.k, p.1 / self.k));
        let Some(cbox) = Rect::round(&corners) else { return Ok(()) };
        let sheet = SheetRef::Shape(at.clone());
        // A shape that is to lie wholly inside has its box inside the polygon's, and one that is to be touched has its box meeting the polygon's: **but a connector's box is the
        // line between its ends and its route bends away from it**, so a connector is tried by its path whatever its box.
        if !self.region.partial && !box_inside(&cbox, &self.region.pbox) {
            return Ok(());
        }
        let one_d = self.reader.is_one_d(&sheet);
        if self.region.partial && !one_d && !cbox.meets(&self.region.pbox) {
            return Ok(());
        }
        if self.needs_lists {
            let standing = standing_of(&shape_layers_worked(self.reader.worked(), || sheet.clone(), shape, &mut self.tally)?, self.table);
            if standing.locked {
                self.out.locked += 1;
                return Ok(());
            }
            if standing.hidden {
                return Ok(());
            }
        }
        if self.protected.contains(&shape.id) {
            self.out.protected += 1;
            return Ok(());
        }
        self.take(shape.id, Placed { at, corners, cbox, one_d })
    }

    /// Whether the paths and box of the placed shape are in the region, and its coarse count.
    fn take(&mut self, id: u32, placed: Placed) -> Result<(), Problem> {
        let built = outline_for(self.reader, &placed.at, self.k, &mut self.budget, Purpose::Box);
        // Whether the shape is taken by less than all it draws: a path the budget could not pay for, or paths that came to too many pieces.
        let mut coarse = built.too_big > 0;
        let taken = match (self.region.rect, self.region.partial) {
            // A net, wholly: the box round the corners and the paths, in one test.
            (Some(net), false) => {
                let mut all = placed.cbox;
                for path in &built.paths {
                    let b = path.bounding_box();
                    if b.x0.is_finite() && b.y0.is_finite() && b.x1.is_finite() && b.y1.is_finite() {
                        all = Rect { x0: all.x0.min(b.x0), y0: all.y0.min(b.y0), x1: all.x1.max(b.x1), y1: all.y1.max(b.y1) };
                    }
                }
                box_inside(&all, &net)
            }
            _ => {
                let tolerance = (placed.cbox.width().hypot(placed.cbox.height()) / 1000.0).clamp(0.002, 50.0);
                let drawn = flatten(&built.paths, tolerance, MAX_SHAPE_POINTS, &mut self.out.steps).unwrap_or_else(|| {
                    coarse = true;
                    Vec::new()
                });
                let pieces = pieces_of(&placed.corners, placed.one_d, drawn);
                if self.region.partial {
                    partly(&self.region.poly, &self.region.pbox, &pieces, &mut self.out.work)?
                } else {
                    wholly(&self.region.poly, &pieces, &mut self.out.work)?
                }
            }
        };
        self.out.coarse += usize::from(coarse);
        if taken {
            self.out.ids.push(id);
        }
        Ok(())
    }
}

/// The polygon's checks: at most [`MAX_SELECT_POINTS`] finite points, at least three different ones, and the net it may be.
pub(super) fn polygon_of(polygon: &[P], partial: bool) -> Result<Region, Problem> {
    if polygon.len() > MAX_SELECT_POINTS {
        return Err(Problem::bad(format!("`polygon` holds at most {MAX_SELECT_POINTS} points, and this has {}", polygon.len())));
    }
    if polygon.iter().any(|p| !(p.0.is_finite() && p.1.is_finite())) {
        return Err(Problem::bad("each point of `polygon` must be a pair of finite numbers"));
    }
    let poly = normalised(polygon);
    let mut distinct = poly.clone();
    distinct.shared_sort_by(|a, b| a.0.total_cmp(&b.0).then(a.1.total_cmp(&b.1)));
    distinct.dedup();
    let Some(pbox) = Rect::round(&poly).filter(|_| distinct.len() >= 3) else {
        return Err(Problem::bad("a region needs at least three different points"));
    };
    let rect = as_rect(&poly);
    Ok(Region { poly, pbox, rect, partial })
}

/// The shapes of the page top of `shapes` that the region takes, up to its limit.
pub(super) fn scan(doc: &Document, page: u32, shapes: &ShapeList, region: &Region) -> Result<Picked, Problem> {
    let k = units_per_inch(doc, page);
    let reader = Reader::new(doc);
    let layers = read_layers(doc, page)?;
    let table: HashMap<u32, &Layer> = layers.iter().map(|l| (l.ix, l)).collect();
    let needs_lists = layers.iter().any(|l| l.lock || !l.visible);
    let budget = Budget::page();
    let tally = MemberBudget::default();
    let out = Picked { page, unread: shapes.len().saturating_sub(MAX_SELECT_REGION_SHAPES), ..Picked::default() };
    // A shape whose `LockSelect` is on is not taken while the drawing protects shapes.
    let protected = unselectable(doc, page)?;
    let mut scan = Scan { page, reader: &reader, k, table: &table, needs_lists, protected: &protected, region, budget, tally, out };
    for (index, shape) in shapes.iter().enumerate().take(MAX_SELECT_REGION_SHAPES) {
        scan.shape(index, shape)?;
    }
    (scan.out.read, scan.out.overlong) = (scan.tally.read, scan.tally.overlong);
    Ok(scan.out)
}
