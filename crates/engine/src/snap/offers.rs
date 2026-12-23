//! The lines, curves and places worked out for one place that is asked about, beside the targets a page holds for every query
//! (`docs/commands/page.md`, "Extension lines").
//!
//! **Where a new kind of candidate goes.** A target that is on the page wherever the pointer is (a guide, a margin, a side of a shape) goes to the
//! library with the others, in `adapter.rs`: `build` adds its line or place, `Rules::table` says when it is on and how far it pulls, and `target_of`
//! gives it its word. One that comes of where the pointer is or has been goes **here**: a variant of [`Kind`] with its [`Target`] (ranked by
//! `rank_of`) and its strength, and a source of [`Offer`]s called from `Call::offer` (`adapter/call.rs`). What an offer is pulled against, where two
//! cross, what is drawn and how it is told are this module's, whatever the kind: the library takes no line in a direction of its own for one query
//! alone, and no curve. **How an offer competes**: an offered place takes both axes, as every place does (`place`), and the lines and
//! curves are weighed with the lines the library pulled the place to (`follow`, `land`).

mod kind;

pub(super) use kind::Kind;

use std::f64::consts::{FRAC_PI_2, TAU};

use kurbo::{BezPath, Line, ParamCurve as _, Point, Rect, Vec2};

use super::adapter::rank_of;
use super::extend::Extension;
use super::extend::round::Round;
use super::extend::segment::control_box;
use super::{Anchor, Axis, Hit, P, SnapMark, Snapped, Strength, Target};

/// How far off a line a place may be and lie on it, in paper inches, for the arithmetic.
const ON: f64 = 1.0e-7;

/// Two lines that cross at less than this (the sine of a degree) are one direction: where they meet is nowhere near the place.
const LEAST_CROSSING: f64 = 0.017;

/// How long, in screen pixels, the stub of a line is that shows where it may be followed.
const STUB: f64 = 60.0;

/// How far from where it touches its curve, in screen pixels, a tangent begins to pull. The pointer that goes along the curve is on the tangent at every place of it,
/// and would be held to the curve.
const TOUCH: f64 = 2.0;

/// How far, in screen pixels, a piece of the line drawn of an ellipse may stand off it, and the most pieces a whole turn is drawn with.
const FLATNESS: f64 = 0.25;
const MOST_PIECES: f64 = 1_440.0;

/// The form of an offer, in paper inches on the page.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum Form {
    /// The straight line out of `from` the way `way` (a unit vector) runs, and the other way too when it runs `both` ways.
    Line { from: Point, way: Vec2, both: bool },
    /// An ellipse, drawn from its place `from` the way `way` goes round (1 as its parameter grows, -1 against it).
    Round { round: Round, from: f64, way: f64 },
    /// A place.
    Place(Point),
}

/// One thing the place asked about may be pulled to.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Offer {
    pub form: Form,
    pub kind: Kind,
    /// The shape it comes of.
    pub shape: u32,
}

/// What a place is asked with.
pub(super) struct Asked<'a> {
    pub at: Point,
    /// The page axis the place keeps to, if it does.
    pub lock: Option<Axis>,
    pub zoom: f64,
    pub strength: Strength,
    pub offers: &'a [Offer],
    /// How many of the first of `offers` show as stubs: those of the newest source.
    pub stubs: usize,
    /// Where the lines offered cross the outlines of other shapes ([`crossings`]), with the shape crossed: places of the kind of crossings.
    pub crossings: &'a [(Point, u32)],
}

/// A line or curve that pulls the place: one offered, or a line the library pulled it to.
#[derive(Clone, Copy)]
struct Track {
    form: Form,
    rank: u8,
    /// How far it pulls, in paper inches, and how far off it lies.
    reach: f64,
    off: f64,
    of: Of,
}

#[derive(Clone, Copy, PartialEq)]
enum Of {
    Offer(usize),
    Found(Hit),
}

impl Form {
    /// Where the form comes nearest to `p`; `None` behind the start of a line that runs one way.
    pub fn nearest(&self, p: Point) -> Option<Point> {
        let at = match *self {
            Form::Line { from, way, both } => {
                let t = (p - from).dot(way);
                (both || t >= 0.0).then(|| from + way * t)?
            }
            Form::Round { round, .. } => round.at(round.nearest(p)),
            Form::Place(at) => at,
        };
        at.is_finite().then_some(at)
    }

    /// Whether `p` lies on the form.
    fn holds(&self, p: Point) -> bool {
        self.nearest(p).is_some_and(|at| (at - p).hypot() <= ON * (1.0 + p.x.abs().max(p.y.abs())))
    }

    /// Where the form crosses the line of the points `x` with `normal · x = offset`, nearest to `p`.
    fn crossed_by(&self, normal: Vec2, offset: f64, p: Point) -> Option<Point> {
        let at = match *self {
            Form::Line { from, way, both } => {
                let across = normal.dot(way);
                let t = (offset - normal.dot(from.to_vec2())) / across;
                (across.abs() >= LEAST_CROSSING && (both || t >= 0.0)).then(|| from + way * t)?
            }
            Form::Round { round, .. } => {
                let found = round.crossed_by(normal, offset).into_iter().map(|t| round.at(t));
                found.min_by(|a, b| (*a - p).hypot2().total_cmp(&(*b - p).hypot2()))?
            }
            Form::Place(_) => return None,
        };
        at.is_finite().then_some(at)
    }

    /// The normal and the offset of a straight form.
    fn line(&self) -> Option<(Vec2, f64)> {
        let Form::Line { from, way, .. } = self else { return None };
        let normal = way.turn_90();
        Some((normal, normal.dot(from.to_vec2())))
    }

    /// What is drawn of the form out to `to`, a place on it, at `zoom` screen pixels to an inch: at least a stub long (both ways from its start for one that runs both ways and is
    /// not followed yet).
    #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "the piece count is clamped to 1 to MOST_PIECES")]
    fn drawn(&self, to: Point, zoom: f64) -> Vec<P> {
        let pair = |p: Point| (p.x, p.y);
        let stub = STUB / zoom;
        match *self {
            Form::Line { from, way, both } => {
                let t = (to - from).dot(way);
                if both && t.abs() < stub {
                    vec![pair(from - way * stub), pair(from + way * stub)]
                } else {
                    vec![pair(from), pair(from + way * if t < 0.0 { t } else { t.max(stub) })]
                }
            }
            Form::Round { round, from, way } => {
                let wide = round.u.hypot().max(round.v.hypot());
                let least = stub / wide;
                let turn = (way * (round.nearest(to) - from)).rem_euclid(TAU);
                // A place at the start, or a hair behind it, is not a whole turn away.
                let turn = if turn < least || TAU - turn < 1.0e-6 { least.min(TAU) } else { turn };
                // A piece of `step` stands off the curve by the half-diameter times 1 - cos(step / 2).
                let step = 2.0 * (1.0 - (FLATNESS / (wide * zoom)).min(1.0)).acos();
                let pieces = (turn / step).ceil().clamp(1.0, MOST_PIECES);
                (0..=pieces as u32).map(|i| pair(round.at(from + way * turn * f64::from(i) / pieces))).collect()
            }
            Form::Place(at) => vec![pair(at)],
        }
    }
}

/// Where the lines `asked` offers within reach of the place cross the `outlines` of other shapes than their own, within reach of the pull of crossings. Each piece of outline looked
/// at takes one from `left`, and none is looked at past it.
pub(super) fn crossings(asked: &Asked<'_>, outlines: &[(u32, &Vec<BezPath>)], left: &mut u64) -> Vec<(Point, u32)> {
    let (p, reach) = (asked.at, f64::from(asked.strength.geometry) / asked.zoom);
    let window = Rect::new(p.x - reach, p.y - reach, p.x + reach, p.y + reach);
    let mut out = Vec::new();
    for offer in asked.offers {
        let Form::Line { way, .. } = offer.form else { continue };
        // The stretch of the line near the place, if it has one.
        let Some(near) = offer.form.nearest(p).filter(|at| (*at - p).hypot() <= reach) else { continue };
        let stretch = Line::new(near - way * (2.0 * reach), near + way * (2.0 * reach));
        for (shape, paths) in outlines.iter().filter(|(id, _)| *id != offer.shape) {
            for piece in paths.iter().flat_map(BezPath::segments) {
                if *left == 0 {
                    return out;
                }
                *left -= 1;
                if control_box(&piece).overlaps(window) {
                    let met = piece.intersect_line(stretch).into_iter().map(|at| piece.eval(at.segment_t));
                    out.extend(met.filter(|at| offer.form.holds(*at)).map(|at| (at, *shape)));
                }
            }
        }
    }
    out
}

/// Pulls the place `asked.at` to what is offered, where that is stronger than what the library found (`found`), and says what is drawn.
pub(super) fn settle(asked: &Asked<'_>, found: &mut Snapped) {
    if !place(asked, found) {
        follow(asked, found);
    }
    show(asked, found);
}

/// The line the place travels along when it keeps to an axis.
fn travel(asked: &Asked<'_>) -> Option<(Vec2, f64)> {
    asked.lock.map(|axis| match axis {
        Axis::X => (Vec2::new(0.0, 1.0), asked.at.y),
        Axis::Y => (Vec2::new(1.0, 0.0), asked.at.x),
    })
}

/// Puts the place on the best offered place, when that is stronger than what the library found, or as strong and nearer. → whether it did.
fn place(asked: &Asked<'_>, found: &mut Snapped) -> bool {
    let offered = asked.offers.iter().filter_map(|offer| match offer.form {
        Form::Place(at) => Some((at, offer.kind.pull(&asked.strength), hit_on(Some(offer), at))),
        _ => None,
    });
    let crossed = asked.crossings.iter().map(|(at, shape)| {
        let hit = Hit { target: Target::Intersection, at: Some((at.x, at.y)), line: at.x, shape: Some(*shape), ..bare() };
        (*at, asked.strength.geometry, hit)
    });
    let travel = travel(asked);
    let best = offered
        .chain(crossed)
        .filter(|(at, ..)| travel.is_none_or(|(normal, offset)| (normal.dot(at.to_vec2()) - offset).abs() <= ON))
        .map(|(at, pull, hit)| ((at - asked.at).hypot(), at, pull, hit))
        .filter(|(off, _, pull, _)| off * asked.zoom <= f64::from(*pull))
        .min_by(|a, b| rank_of(a.3.target).cmp(&rank_of(b.3.target)).then(a.0.total_cmp(&b.0)).then(a.3.shape.cmp(&b.3.shape)));
    let Some((off, at, _, hit)) = best else { return false };
    let before = (rank_of(hit.target), found.dx.hypot(found.dy));
    if found.hits.iter().filter(|h| h.is_place()).any(|h| rank_of(h.target) < before.0 || (rank_of(h.target) == before.0 && before.1 <= off)) {
        return false;
    }
    (found.dx, found.dy) = (at.x - asked.at.x, at.y - asked.at.y);
    found.hits = vec![hit];
    found.marks.clear();
    if hit.target == Target::Intersection {
        found.marks.push(SnapMark::Place { at: (at.x, at.y), target: hit.target, shape: hit.shape, point: None, hit: true });
    }
    true
}

/// A hit of a place on nothing yet.
fn bare() -> Hit {
    Hit {
        target: Target::Extension,
        axis: None,
        normal: None,
        line: 0.0,
        at: None,
        anchor: Anchor::Point,
        shape: None,
        point: None,
        span: None,
        gap: None,
        extension: None,
    }
}

/// Whether the hit is on a line of the grid or a mark of the ruler.
fn is_step(hit: &Hit) -> bool {
    matches!(hit.target, Target::Grid | Target::Ruler)
}

/// Puts the place on the strongest of the lines and curves offered and the lines the library pulled it to, and where two of them cross. The grid and
/// the ruler pull a place along a level or upright line, as they do along an alignment, and have no part in a slanted line or a curve.
fn follow(asked: &Asked<'_>, found: &mut Snapped) {
    if found.hits.iter().any(Hit::is_place) {
        return;
    }
    let travel = travel(asked);
    let mut tracks: Vec<Track> = Vec::new();
    for (i, offer) in asked.offers.iter().enumerate().filter(|(_, o)| !matches!(o.form, Form::Place(_))) {
        let at = travel.map_or_else(|| offer.form.nearest(asked.at), |(normal, offset)| offer.form.crossed_by(normal, offset, asked.at));
        let Some(off) = at.filter(|at| !touches(offer, *at, asked.zoom)).map(|at| (at - asked.at).hypot()) else { continue };
        let reach = f64::from(offer.kind.pull(&asked.strength)) / asked.zoom;
        if off <= reach {
            tracks.push(Track { form: offer.form, rank: rank_of(offer.kind.target()), reach, off, of: Of::Offer(i) });
        }
    }
    if tracks.is_empty() {
        return;
    }
    tracks.extend(found.hits.iter().filter_map(|hit| found_track(asked, hit)));
    let order = |t: &Track| if let Of::Offer(i) = t.of { i } else { usize::MAX };
    tracks.sort_by(|a, b| a.rank.cmp(&b.rank).then(a.off.total_cmp(&b.off)).then(order(a).cmp(&order(b))));
    let Some((at, chosen)) = land(asked, &tracks, travel) else { return };
    if !chosen.iter().any(|t| matches!(t.of, Of::Offer(_))) {
        return;
    }
    let before = (asked.at.x + found.dx, asked.at.y + found.dy);
    let hits = chosen.iter().map(|track| match track.of {
        Of::Found(hit) => hit,
        Of::Offer(i) => hit_on(asked.offers.get(i), at),
    });
    found.hits = hits.collect();
    found.hits.sort_by_key(|h| (h.axis != Some(Axis::X), h.axis != Some(Axis::Y)));
    (found.dx, found.dy) = (at.x - asked.at.x, at.y - asked.at.y);
    keep_marks(found, before, (at.x, at.y));
}

/// Whether `at` is where a tangent touches its curve.
fn touches(offer: &Offer, at: Point, zoom: f64) -> bool {
    matches!((offer.kind, offer.form), (Kind::Extension(Extension::Tangent), Form::Line { from, .. }) if (at - from).hypot() * zoom <= TOUCH)
}

/// A line the library pulled the place to, as one to weigh.
fn found_track(asked: &Asked<'_>, hit: &Hit) -> Option<Track> {
    let (from, way) = match hit.axis? {
        Axis::X => (Point::new(hit.line, asked.at.y), Vec2::new(0.0, 1.0)),
        Axis::Y => (Point::new(asked.at.x, hit.line), Vec2::new(1.0, 0.0)),
    };
    let off = (from - asked.at).hypot();
    Some(Track { form: Form::Line { from, way, both: true }, rank: rank_of(hit.target), reach: off, off, of: Of::Found(*hit) })
}

/// Where the place comes to: on the first of `tracks` (the strongest first), and where that crosses the next one that it meets within the farther of their two reaches.
fn land(asked: &Asked<'_>, tracks: &[Track], travel: Option<(Vec2, f64)>) -> Option<(Point, Vec<Track>)> {
    let first = tracks.first()?;
    if let Some((normal, offset)) = travel {
        return first.form.crossed_by(normal, offset, asked.at).map(|at| (at, vec![*first]));
    }
    // A slanted line or a curve has the place to itself: no line of the grid and no mark of the ruler moves it along.
    let steps = along_axis(&first.form);
    for other in tracks.iter().skip(1).filter(|t| steps || !matches!(&t.of, Of::Found(hit) if is_step(hit))) {
        // Two curves are not crossed: the first alone is followed.
        let met = match (other.form.line(), first.form.line()) {
            (Some((normal, offset)), _) => first.form.crossed_by(normal, offset, asked.at).filter(|at| other.form.holds(*at)),
            (None, Some((normal, offset))) => other.form.crossed_by(normal, offset, asked.at).filter(|at| first.form.holds(*at)),
            (None, None) => None,
        };
        if let Some(at) = met.filter(|at| (*at - asked.at).hypot() <= first.reach.max(other.reach)) {
            return Some((at, vec![*first, *other]));
        }
    }
    first.form.nearest(asked.at).map(|at| (at, vec![*first]))
}

/// Whether the form is a level or an upright line.
fn along_axis(form: &Form) -> bool {
    matches!(form, Form::Line { way, .. } if way.x.abs().min(way.y.abs()) <= 1.0e-9)
}

/// The hit on `offer` of a place that came to `at`: a line along an axis is told by its axis, any other by its normal, and a curve or a place by where it is.
fn hit_on(offer: Option<&Offer>, at: Point) -> Hit {
    let Some(offer) = offer else { return bare() };
    let Kind::Extension(extension) = offer.kind;
    let hit = Hit { target: offer.kind.target(), shape: Some(offer.shape), extension: Some(extension), ..bare() };
    let Some((normal, _)) = offer.form.line() else { return Hit { at: Some((at.x, at.y)), line: at.x, ..hit } };
    if normal.y.abs() <= 1.0e-9 {
        return Hit { axis: Some(Axis::X), line: at.x, ..hit };
    }
    if normal.x.abs() <= 1.0e-9 {
        return Hit { axis: Some(Axis::Y), line: at.y, ..hit };
    }
    // The angle of the normal is folded to half a turn, and the offset goes with it.
    let angle = normal.y.atan2(normal.x).rem_euclid(2.0 * FRAC_PI_2);
    Hit { normal: Some(angle), line: at.x * angle.cos() + at.y * angle.sin(), ..hit }
}

/// Keeps the marks of the lines the place is still on, each drawn to where it came to (`to`) and not to where the library had put it (`before`).
fn keep_marks(found: &mut Snapped, before: P, to: P) {
    let on: Vec<(Axis, f64)> = found.hits.iter().filter_map(|h| h.axis.map(|axis| (axis, h.line))).collect();
    let same = |a: f64, b: f64| (a - b).abs() <= ON * (1.0 + a.abs());
    found
        .marks
        .retain(|mark| matches!(mark, SnapMark::Line { axis, normal: None, at, .. } if on.iter().any(|(a, line)| a == axis && same(*at, *line))));
    for mark in &mut found.marks {
        let SnapMark::Line { from, to: end, .. } = mark else { continue };
        for p in [from, end] {
            if same(p.0, before.0) && same(p.1, before.1) {
                *p = to;
            }
        }
    }
}

/// Adds what is drawn of the offers: each one the place lies on, from where it starts to the place, and a stub of each other one of the newest source, which shows where
/// it may be followed.
fn show(asked: &Asked<'_>, found: &mut Snapped) {
    let at = Point::new(asked.at.x + found.dx, asked.at.y + found.dy);
    for (i, offer) in asked.offers.iter().enumerate() {
        let Kind::Extension(kind) = offer.kind;
        let on = offer.form.holds(at);
        let points = if on {
            offer.form.drawn(at, asked.zoom)
        } else if i < asked.stubs {
            let start = match offer.form {
                Form::Line { from, .. } => from,
                Form::Round { round, from, .. } => round.at(from),
                Form::Place(at) => at,
            };
            offer.form.drawn(start, asked.zoom)
        } else {
            continue;
        };
        let hit = on && found.hits.iter().any(|h| names(h, offer, at));
        found.marks.push(SnapMark::Extension { kind, points, shape: offer.shape, hit });
    }
}

/// Whether the hit `h` of a place at `at` is the one on `offer`.
fn names(h: &Hit, offer: &Offer, at: Point) -> bool {
    let told = hit_on(Some(offer), at);
    let same = (h.shape, h.extension, h.axis) == (told.shape, told.extension, told.axis);
    same && h.normal.map(f64::to_bits) == told.normal.map(f64::to_bits)
}

#[cfg(test)]
#[path = "../../../../unit-tests/crates/engine/src/snap/offers/tests.rs"]
mod tests;
