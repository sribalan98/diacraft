//! What a metafile picture's clips, and the edge of its frame, leave of an item.
//!
//! An item is first held to the boxes of the clip's parts: one wholly inside them ignores the clip, and one outside any of them shows nothing. What the boxes do not tell is laid on the clip by the
//! path library, within [`Sweeps`].

mod sweeps;

pub(in super::super) use sweeps::Sweeps;

use std::collections::HashMap;
use std::rc::Rc;

use craft_geom::{FillRule, PathData};
use craft_pathops::{BoolOp, try_area, try_boolean, try_outline_stroke, with_limits};
use diacraft_metafile as mf;
use diacraft_render::without_points;
use kurbo::{Affine, BezPath, Rect, Shape as _};

use super::outline::bez_of;

/// The larger side of the frame while the path library works on it, so that its fixed precision (a hundredth) is a hundred-thousandth of the picture.
const WORK_SIDE: f64 = 1_000.0;
/// The precision the path library is asked for, in work units.
const PRECISION: f64 = 1.0e-3;
/// An area no larger than this, in work units, shows nothing.
const SLIVER: f64 = 1.0e-6;
/// How far an item may reach past a clip and still be inside it: one unit of the frame (a device pixel), and never more than this share of the frame's larger side.
const SLACK_SHARE: f64 = 0.005;
/// The most of an item that a clip may take away and still be said to hold it all, as a share of its area.
const SLACK_AREA: f64 = 0.02;

/// An area an item paints, in frame units.
pub(super) struct Region {
    pub path: BezPath,
    pub rule: FillRule,
}

/// What a clip leaves of an item that is kept whole or not at all.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Held {
    Whole,
    Nothing,
    /// The clip cuts it, or it could not be told whether it does.
    Cut,
}

/// What a clip leaves of a fill.
pub(super) enum Kept {
    Whole,
    Nothing,
    /// The area both cover, by the even-odd rule.
    Cut(BezPath),
    /// The path library did not take it.
    Unknown,
}

/// One thing an item is cut by.
#[derive(Clone, Copy)]
enum Side {
    Frame,
    Part(usize),
}

/// The box of a part of a clip, and whether the part is that box.
struct PartBox {
    bounds: Rect,
    upright: bool,
}

/// What the boxes alone tell.
enum Told {
    Inside,
    Outside,
    /// These may cut it: for certain, when one of them is a rectangle and the box asked about fits its item.
    Unsure(Vec<Side>),
}

pub(super) struct Clips<'p> {
    picture: &'p mf::Picture,
    frame: Rect,
    slack: f64,
    boxes: HashMap<u32, Rc<[PartBox]>>,
}

impl<'p> Clips<'p> {
    pub fn new(picture: &'p mf::Picture) -> Clips<'p> {
        let frame = Rect::new(0.0, 0.0, picture.width, picture.height);
        let slack = (picture.width.max(picture.height) * SLACK_SHARE).min(1.0);
        Clips { picture, frame, slack, boxes: HashMap::new() }
    }

    fn part(&self, clip: u32, n: usize) -> Option<&'p mf::ClipPart> {
        self.picture.clips.get(usize::try_from(clip).ok()?)?.parts.get(n)
    }

    fn boxes_of(&mut self, clip: u32) -> Rc<[PartBox]> {
        let picture = self.picture;
        let made = self.boxes.entry(clip).or_insert_with(|| {
            let parts = usize::try_from(clip).ok().and_then(|i| picture.clips.get(i)).map_or(&[][..], |c| c.parts.as_slice());
            parts
                .iter()
                .map(|part| match upright_rect(&part.path) {
                    Some(bounds) => PartBox { bounds, upright: true },
                    None => PartBox { bounds: bez_of(&part.path).control_box(), upright: false },
                })
                .collect()
        });
        Rc::clone(made)
    }

    /// What the boxes say of an item that paints within `bounds`. An empty part of a clip lets nothing through.
    fn told(&mut self, clip: u32, bounds: Rect) -> Told {
        let boxes = self.boxes_of(clip);
        let frame = [(Side::Frame, self.frame, true)];
        let parts = boxes.iter().enumerate().map(|(i, b)| (Side::Part(i), b.bounds, b.upright));
        let mut unsure = Vec::new();
        for (side, part, upright) in frame.into_iter().chain(parts) {
            let apart = bounds.x1 <= part.x0 || bounds.x0 >= part.x1 || bounds.y1 <= part.y0 || bounds.y0 >= part.y1;
            if apart || part.width() <= 0.0 || part.height() <= 0.0 {
                return Told::Outside;
            }
            let room = part.inflate(self.slack, self.slack);
            let inside = bounds.x0 >= room.x0 && bounds.x1 <= room.x1 && bounds.y0 >= room.y0 && bounds.y1 <= room.y1;
            if !(upright && inside) {
                unsure.push(side);
            }
        }
        if unsure.is_empty() { Told::Inside } else { Told::Unsure(unsure) }
    }

    /// Whether an item that paints within `bounds` is certain to show whole.
    pub fn holds(&mut self, clip: u32, bounds: Rect) -> bool {
        matches!(self.told(clip, bounds), Told::Inside)
    }

    /// Frame units to work units.
    fn to_work(&self) -> f64 {
        WORK_SIDE / self.frame.width().max(self.frame.height())
    }

    fn side_path(&self, clip: u32, side: Side) -> Option<(BezPath, FillRule)> {
        match side {
            Side::Frame => Some((self.frame.to_path(0.1), FillRule::NonZero)),
            Side::Part(n) => self.part(clip, n).map(|p| (bez_of(&p.path), if p.even_odd { FillRule::EvenOdd } else { FillRule::NonZero })),
        }
    }

    /// The area `region` and every one of `sides` cover, by the even-odd rule in frame units, with the area of the region and of the result in work units. `None` when the library does not take it.
    fn meet(&self, region: &Region, clip: u32, sides: &[Side], sweeps: &mut Sweeps) -> Option<(BezPath, f64, f64)> {
        let up = Affine::scale(self.to_work());
        let (mut left, mut rule) = (up * region.path.clone(), region.rule);
        let before = with_limits(sweeps.allow(left.elements().len())?, || try_area(&PathData::from_bezpath(&left), rule)).ok()?;
        for side in sides {
            let count = match side {
                Side::Frame => 5,
                Side::Part(n) => self.part(clip, *n)?.path.segs.len(),
            };
            let limits = sweeps.allow(left.elements().len().saturating_add(count))?;
            let (by, by_rule) = self.side_path(clip, *side)?;
            let (a, b) = (PathData::from_bezpath(&left), PathData::from_bezpath(&(up * by)));
            left = with_limits(limits, || try_boolean(&a, rule, &b, by_rule, BoolOp::Intersect, PRECISION)).ok()?.to_bezpath();
            rule = FillRule::EvenOdd;
            if left.elements().is_empty() {
                return Some((left, before, 0.0));
            }
        }
        let after = with_limits(sweeps.allow(left.elements().len())?, || try_area(&PathData::from_bezpath(&left), rule)).ok()?;
        Some((Affine::scale(1.0 / self.to_work()) * left, before, after))
    }

    /// Whether what `sides` took away, of `before` the rest of which is `after`, is more than nothing to speak of. A rectangle an item reaches out of takes something away.
    fn takes(&mut self, clip: u32, sides: &[Side], extent: Rect, before: f64, after: f64) -> bool {
        let boxes = self.boxes_of(clip);
        let certain = sides.iter().any(|side| match side {
            Side::Frame => true,
            Side::Part(n) => boxes.get(*n).is_some_and(|b| b.upright),
        });
        let k = self.to_work();
        let band = self.slack * k * extent.width().max(extent.height()) * k;
        certain || before - after > band.min(before * SLACK_AREA)
    }

    /// What the clip leaves of a fill.
    pub fn fill(&mut self, clip: u32, region: &Region, sweeps: &mut Sweeps) -> Kept {
        let extent = region.path.bounding_box();
        let sides = match self.told(clip, extent) {
            Told::Inside => return Kept::Whole,
            Told::Outside => return Kept::Nothing,
            Told::Unsure(sides) => sides,
        };
        match self.meet(region, clip, &sides, sweeps) {
            None => Kept::Unknown,
            Some((_, _, after)) if after <= SLIVER => Kept::Nothing,
            Some((path, before, after)) => {
                if self.takes(clip, &sides, extent, before, after) {
                    Kept::Cut(path)
                } else {
                    Kept::Whole
                }
            }
        }
    }

    /// What the clip leaves of an item that is not cut: one that paints within `loose`, and no more than `exact` says, which is asked only when the boxes do not tell.
    pub fn other(&mut self, clip: u32, loose: Rect, sweeps: &mut Sweeps, exact: impl FnOnce(&Self, &mut Sweeps) -> Option<Vec<Region>>) -> Held {
        match self.told(clip, loose) {
            Told::Inside => return Held::Whole,
            Told::Outside => return Held::Nothing,
            Told::Unsure(_) => {}
        }
        let Some(regions) = exact(self, sweeps) else { return Held::Cut };
        let Some(extent) = regions.iter().map(|r| r.path.bounding_box()).reduce(|a, b| a.union(b)) else { return Held::Cut };
        let sides = match self.told(clip, extent) {
            Told::Inside => return Held::Whole,
            Told::Outside => return Held::Nothing,
            Told::Unsure(sides) => sides,
        };
        let (mut shows, mut cut) = (false, false);
        for region in &regions {
            let Some((_, before, after)) = self.meet(region, clip, &sides, sweeps) else { return Held::Cut };
            shows |= after > SLIVER;
            cut |= self.takes(clip, &sides, region.path.bounding_box(), before, after);
        }
        match (shows, cut) {
            (false, _) => Held::Nothing,
            (true, false) => Held::Whole,
            (true, true) => Held::Cut,
        }
    }

    /// The area a line along `path` paints.
    pub fn line(&self, path: &BezPath, line: &mf::Stroke, sweeps: &mut Sweeps) -> Option<Region> {
        let cap = match line.cap {
            mf::Cap::Butt => kurbo::Cap::Butt,
            mf::Cap::Round => kurbo::Cap::Round,
            mf::Cap::Square => kurbo::Cap::Square,
        };
        let join = match line.join {
            mf::Join::Miter => kurbo::Join::Miter,
            mf::Join::Round => kurbo::Join::Round,
            mf::Join::Bevel => kurbo::Join::Bevel,
        };
        let up = self.to_work();
        let path = Affine::scale(up) * path.clone();
        let limits = sweeps.allow(path.elements().len().saturating_mul(4))?;
        let spine = PathData::from_bezpath(&without_points(&path));
        let outline = with_limits(limits, || try_outline_stroke(&spine, line.width * up, cap, join, line.miter_limit.clamp(1.0, 100.0))).ok()?;
        (!outline.is_empty()).then(|| Region { path: Affine::scale(1.0 / up) * outline.to_bezpath(), rule: FillRule::EvenOdd })
    }
}

/// The rectangle a path is, when its sides run across and down.
fn upright_rect(path: &mf::Path) -> Option<Rect> {
    let mut points: Vec<mf::Pt> = Vec::with_capacity(5);
    for (i, seg) in path.segs.iter().enumerate() {
        match seg {
            mf::Seg::Move(p) if i == 0 => points.push(*p),
            mf::Seg::Line(p) if points.len() < 5 => points.push(*p),
            mf::Seg::Close if i + 1 == path.segs.len() => {}
            _ => return None,
        }
    }
    if points.len() == 5 && points.first() == points.last() {
        points.pop();
    }
    let [a, b, c, d] = points.as_slice() else { return None };
    let across = a[1] == b[1] && b[0] == c[0] && c[1] == d[1] && d[0] == a[0];
    let down = a[0] == b[0] && b[1] == c[1] && c[0] == d[0] && d[1] == a[1];
    (across || down).then(|| Rect::from_points((f64::from(a[0]), f64::from(a[1])), (f64::from(c[0]), f64::from(c[1]))))
}

#[cfg(test)]
#[path = "../../../../../../../unit-tests/crates/engine/src/draw/group/convert_group/metafile/clips/tests.rs"]
mod tests;
