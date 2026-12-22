//! The shape extension lines: the dotted lines that run out from a shape the pointer came near, for a drawing tool's point to be pulled along
//! (`docs/commands/page.md`, "Extension lines"). The thirteen options of the Advanced tab are the
//! thirteen kinds of [`Extension`], offered while the Snap switch and Snap to shape extensions are on, and pulling from as far as the Extensions
//! strength says.
//!
//! **From which shape**: the lines are those of the segments the pointer came near last ([`hover`]), from the end of
//! each that is nearer; the sides and centre axes of the alignment box are those of the same shapes. **How they run**: a
//! side, a centre axis, a tangent, a perpendicular, a level or upright line and an isometric line run both ways, the linear extension from the end
//! alone. An arc goes on as its ellipse, with its centre as a whole ellipse's, and another curve as the circle that fits its
//! end. An isometric angle is counterclockwise from level, and two half a turn apart are one line.

pub mod hover;

mod extension;
pub(super) mod round;
pub(super) mod segment;

pub use extension::Extension;

use kurbo::{Point, Vec2};

use super::index::Item;
use super::offers::{Form, Kind, Offer};
use super::settings::SnapSettings;
pub(super) use extension::offered;
use segment::{GoesOn, Segment, Spot};

/// The most pieces of outline whose nearest place to the pointer is worked out in one call.
pub(super) const MAX_WEIGHED: usize = 4_096;

/// The most segments that are nearest to a place together: the ones that meet at a corner.
const MAX_MEETING: usize = 4;

/// The offers of one shape, each kept if the settings have its kind on.
struct Offers<'a> {
    settings: &'a SnapSettings,
    shape: u32,
    out: Vec<Offer>,
}

/// A shape the pointer came near, as its lines are made of it.
struct Shape<'a> {
    item: &'a Item,
    /// Whether it has an alignment box: a line has none.
    boxed: bool,
    segments: &'a [Segment],
}

impl Offers<'_> {
    fn add(&mut self, kind: Extension, form: Form) {
        let offer = Offer { form, kind: Kind::Extension(kind), shape: self.shape };
        // Two sides that meet offer their corner once, and the lines through it.
        if kind.on(self.settings) && !self.out.contains(&offer) {
            self.out.push(offer);
        }
    }

    /// The line through `from` both ways along `way`, a unit vector.
    fn through(&mut self, kind: Extension, from: Point, way: Vec2) {
        self.add(kind, Form::Line { from, way, both: true });
    }
}

/// The lines of the alignment box of `item`, for a place at `p`: each side from its corner nearer to `p`, and the centre axes from the middle.
fn of_box(item: &Item, p: Point, offers: &mut Offers<'_>) {
    let b = hover::box_of(item);
    let nearer = |lo: f64, hi: f64, at: f64| if (at - lo).abs() <= (at - hi).abs() { lo } else { hi };
    let (right, up) = (Vec2::new(1.0, 0.0), Vec2::new(0.0, 1.0));
    for x in [b.x0, b.x1] {
        offers.through(Extension::AlignmentBox, Point::new(x, nearer(b.y0, b.y1, p.y)), up);
    }
    for y in [b.y0, b.y1] {
        offers.through(Extension::AlignmentBox, Point::new(nearer(b.x0, b.x1, p.x), y), right);
    }
    let (x, y) = b.centre();
    offers.through(Extension::CentreAxis, Point::new(x, y), up);
    offers.through(Extension::CentreAxis, Point::new(x, y), right);
}

/// The lines and places of `segment`, the pointer having come near it at `over`.
fn of_segment(segment: &Segment, over: &segment::Near, offers: &mut Offers<'_>) {
    if let Some(round) = segment.round() {
        offers.add(Extension::EllipseCentre, Form::Place(round.centre));
    }
    if let (false, Some(way)) = (segment.is_straight(), over.along) {
        offers.through(Extension::Tangent, over.at, way);
    }
    // The middle is measured along the curve, which a look does only for the options that ask for it.
    let wanted = Extension::SegmentMidpoint.on(offers.settings) || Extension::PerpendicularMid.on(offers.settings);
    if let Some(middle) = wanted.then(|| segment.middle()).flatten() {
        offers.add(Extension::SegmentMidpoint, Form::Place(middle.at));
        offers.through(Extension::PerpendicularMid, middle.at, middle.out.turn_90());
    }
    let Some(ends) = segment.ends() else { return };
    for end in &ends {
        offers.add(Extension::SegmentEnd, Form::Place(end.at));
    }
    let [start, last] = ends;
    let at_last = (last.at - over.at).hypot() <= (start.at - over.at).hypot();
    of_end(segment, if at_last { &last } else { &start }, at_last, offers);
}

/// The lines that run out from the end `end` of `segment` (its last when `at_last`).
fn of_end(segment: &Segment, end: &Spot, at_last: bool, offers: &mut Offers<'_>) {
    let on = Form::Line { from: end.at, way: end.out, both: false };
    match segment.goes_on(at_last) {
        None => offers.add(Extension::Linear, on),
        Some(GoesOn::Straight) => offers.add(Extension::Curved, on),
        Some(GoesOn::Round(round)) => {
            let from = round.nearest(end.at);
            let way = if round.heading(from).dot(end.out) >= 0.0 { 1.0 } else { -1.0 };
            offers.add(Extension::Curved, Form::Round { round, from, way });
        }
    }
    offers.through(Extension::PerpendicularEnd, end.at, end.out.turn_90());
    offers.through(Extension::Horizontal, end.at, Vec2::new(1.0, 0.0));
    offers.through(Extension::Vertical, end.at, Vec2::new(0.0, 1.0));
    let angles = offers.settings.angles;
    for angle in angles.lines() {
        let (sin, cos) = angle.to_radians().sin_cos();
        // A quarter turn is an axis to the bit, as the level and upright lines are.
        let exact = |v: f64| if v.abs() < 1.0e-12 { 0.0 } else { v };
        offers.through(Extension::Isometric, end.at, Vec2::new(exact(cos), exact(sin)));
    }
}

/// The offers of `shape`, come near at `over`: the lines of its box, and those of the segment that `over` is on, if it is nearer to one than `reach`.
fn offers_of(shape: &Shape<'_>, over: Point, p: Point, reach: f64, settings: &SnapSettings, weighed: &mut usize) -> Vec<Offer> {
    let mut offers = Offers { settings, shape: shape.item.id, out: Vec::new() };
    if shape.boxed {
        of_box(shape.item, p, &mut offers);
    }
    for (_, segment, near) in nearest(shape.segments, over, reach, weighed) {
        of_segment(segment, &near, &mut offers);
    }
    offers.out
}

/// The segment nearest to `p`, within `reach`, with its number, and where: more than one when `p` is nearest to a corner where they meet.
fn nearest<'a>(segments: &'a [Segment], p: Point, reach: f64, weighed: &mut usize) -> Vec<(usize, &'a Segment, segment::Near)> {
    // As near as makes no difference, in paper inches.
    const TIE: f64 = 1.0e-7;
    let mut best: Vec<(usize, &Segment, segment::Near)> = Vec::new();
    for (i, segment) in segments.iter().enumerate() {
        let within = best.first().map_or(reach, |(.., near)| near.distance + TIE);
        let Some(near) = segment.nearest(p, within, weighed, MAX_WEIGHED) else { continue };
        if best.first().is_some_and(|(.., b)| near.distance < b.distance - TIE) {
            best.clear();
        }
        if best.len() < MAX_MEETING {
            best.push((i, segment, near));
        }
    }
    best
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/engine/src/snap/extend/tests.rs"]
mod tests;
