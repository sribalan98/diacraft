//! The pieces of paths that touch: the library cuts them with the stretches beside the touches left out, and those are put back, cut in the one place.
//!
//! The library is given each path without its zones ([`Gap`]) of the touches it is the later path of, so it never sees two paths it cannot tell apart, and of the paths that
//! meet in a place one is always there whole. Each piece it gives back is found on the path it is of ([`Stretch`]). Then, path by path in their order:
//!
//! - the place of a touch is where the earlier path is cut in the zone (another path crosses there, or ends), and else where the two touch, and the earlier path is cut there;
//! - the later path's pieces on both sides of the zone go on to that place. With several cuts in the zone, what lies between them is a stretch the two share, which the earlier
//!   path has;
//! - a cut the library made where a zone was left out of another path is no cut;
//! - a piece that lies along an earlier path's from end to end is dropped ([`once`]): the library keeps such a stretch once, but not where a zone was left out of one of the two.

use kurbo::{Point, Rect};

use super::track::Track;
use super::{MERGE, NEAREST, STEPS, Touch, too_many};
use crate::draw::Problem;
use crate::draw::shapeops::ops;
use crate::draw::shapeops::runs::Run;
use crate::draw::shapeops::snap::{Grid, charge};
use crate::draw::shapeops::trim::{ends_about, ends_of, met_at};

/// Two zones of a path with no more than this between them are one, and one that ends this near the end of the path ends with it.
const NARROW: f64 = 1.0e-4;

/// Two places of a path nearer than this, in the parameter of a segment, are one: what is lost where a place is found again from its point.
const SAME: f64 = 1.0e-7;

/// How near a point is to be the point a zone ends at.
const SEAM: f64 = 1.0e-8;

/// A part of a path left out of what the library is given: zones of the touches (their numbers) it is the later path of, those that meet as one.
#[derive(Clone, Debug)]
struct Gap {
    from: f64,
    to: f64,
    touches: Vec<usize>,
}

/// A piece of a path, from one place of it to another: on a closed path `to` may lie past the end.
#[derive(Clone, Copy, Debug)]
struct Stretch {
    from: f64,
    to: f64,
    /// The library's piece, when it is as the library made it.
    piece: Option<usize>,
    /// Whether it is a closed path that nothing cuts.
    whole: bool,
}

/// How far along a path the pieces of it that were looked at go: the library gives a path's pieces in order along it, from one cut on, and path after path.
#[derive(Clone, Copy, Debug)]
struct Walked {
    run: usize,
    first: f64,
    to: f64,
}

/// Stretches of one path, each from a place to a place.
type Spans = Vec<(f64, f64)>;

impl Walked {
    /// This one with the piece from `from` to `to` of the path `run`, or a new one with it. `None` for a stretch that is behind: what lies there is a copy of it on a later path.
    fn on(walked: Option<Walked>, run: usize, track: &Track, (from, to): (f64, f64)) -> Option<Walked> {
        let Some(before) = walked.filter(|before| before.run >= run) else { return Some(Walked { run, first: from, to }) };
        if before.run > run {
            return None;
        }
        let end = if track.closed() { before.first + track.count() } else { track.count() };
        let to = track.within(from, before.to - SAME, end)? + (to - from);
        (to <= end + SAME).then_some(Walked { to, ..before })
    }
}

/// The gaps of `track`, in order: none when they would leave nothing of it, and the library then has all of it.
fn gaps_of(track: &Track, touches: &[Touch], own: &[usize]) -> Vec<Gap> {
    let count = track.count();
    let mut gaps: Vec<Gap> = Vec::new();
    for (&i, zone) in own.iter().filter_map(|i| touches.get(*i).map(|t| (i, t.second))) {
        let from = if track.closed() { zone.from.rem_euclid(count) } else { zone.from };
        let mut gap = Gap { from, to: from + (zone.to - zone.from), touches: vec![i] };
        if let Some([start, end]) = track.tips() {
            gap.from = if track.short(start, gap.from, NARROW) { start } else { gap.from };
            gap.to = if track.short(gap.to, end, NARROW) { end } else { gap.to };
        }
        gaps.push(gap);
    }
    gaps.sort_by(|a, b| a.from.total_cmp(&b.from));
    let mut merged: Vec<Gap> = Vec::new();
    for gap in gaps {
        match merged.last_mut() {
            Some(last) if track.short(last.to, gap.from, NARROW) => {
                last.to = last.to.max(gap.to);
                last.touches.extend(gap.touches);
            }
            _ => merged.push(gap),
        }
    }
    if track.closed() {
        // The last gap may go on round the start of the path into the first.
        while merged.len() > 1 && merged.first().zip(merged.last()).is_some_and(|(first, last)| track.short(last.to, first.from + count, NARROW)) {
            let first = merged.remove(0);
            if let Some(last) = merged.last_mut() {
                last.to = last.to.max(first.to + count);
                last.touches.extend(first.touches);
            }
        }
    }
    let end = if track.closed() { merged.first().map_or(0.0, |g| g.from + count) } else { count };
    let all = match merged.as_slice() {
        [only] => (track.closed() || only.from <= 0.0) && track.short(only.to, end, NARROW),
        _ => false,
    };
    if all { Vec::new() } else { merged }
}

/// What is left of `track` between its gaps.
fn between(track: &Track, gaps: &[Gap]) -> Vec<Run> {
    let mut left = Vec::new();
    let last = gaps.last().map_or(0.0, |g| g.to);
    let mut from = if track.closed() { last - track.count() } else { 0.0 };
    for gap in gaps {
        left.push((from, gap.from));
        from = gap.to;
    }
    if !track.closed() {
        left.push((from, track.count()));
    }
    left.into_iter().filter(|(from, to)| to - from > SAME).map(|(from, to)| track.stretch(from, to)).collect()
}

/// The points of `sorted`, which is by x, within `reach` of `p`.
fn around(sorted: &[Point], p: Point, reach: f64) -> impl Iterator<Item = Point> + '_ {
    let first = sorted.partition_point(|q| q.x < p.x - reach);
    sorted.iter().skip(first).take_while(move |q| q.x <= p.x + reach).filter(move |q| q.distance(p) <= reach).copied()
}

fn by_x(mut points: Vec<Point>) -> Vec<Point> {
    points.sort_by(|p, q| p.x.total_cmp(&q.x));
    points
}

/// Whether two places of `track` are one, counted round on a closed path.
fn same(track: &Track, x: f64, y: f64) -> bool {
    let apart = x - y;
    let round = if track.closed() { (apart / track.count()).round() * track.count() } else { 0.0 };
    (apart - round).abs() <= SAME
}

/// Each of the library's `pieces` on the path it is a stretch of, by path: `None` when one is found on no path.
fn homes(tracks: &[Track], pieces: &[Run], steps: &mut u64) -> Result<Option<Vec<Vec<Stretch>>>, Problem> {
    let segments: Vec<(usize, f64, Rect)> = tracks
        .iter()
        .enumerate()
        .flat_map(|(run, track)| track.segments().map(move |(base, seg)| (run, base, kurbo::Shape::bounding_box(seg).inflate(MERGE, MERGE))))
        .collect();
    let rects: Vec<Rect> = segments.iter().map(|s| s.2).collect();
    let grid = Grid::build(&rects, steps)?;
    let ends = ends_of(pieces);
    let mut homes: Vec<Vec<Stretch>> = vec![Vec::new(); tracks.len()];
    let mut walked: Option<Walked> = None;
    for (k, piece) in pieces.iter().enumerate() {
        // The path it strays least from: of several that run along each other there, the earliest whose pieces have not gone past it.
        let mut best: Option<(Walked, Stretch, f64)> = None;
        for n in grid.at(piece.start) {
            charge(steps, NEAREST)?;
            let Some((run, base, track)) = segments.get(n).and_then(|(run, base, _)| tracks.get(*run).map(|t| (*run, *base, t))) else { continue };
            let (from, distance) = track.near(base + 0.5, piece.start);
            if distance > MERGE / 100.0 {
                continue;
            }
            charge(steps, 2 * NEAREST * piece.segs.len() as u64)?;
            let Some((to, strays)) = track.follow(from, piece, MERGE / 100.0) else { continue };
            let Some(now) = Walked::on(walked, run, track, (from, to)) else { continue };
            if best.as_ref().is_none_or(|(other, _, least)| strays < least - SEAM || strays <= least + SEAM && run < other.run) {
                let lap = if track.closed() { from - from.rem_euclid(track.count()) } else { 0.0 };
                best = Some((now, Stretch { from: from - lap, to: to - lap, piece: Some(k), whole: false }, strays));
            }
        }
        let Some((now, mut stretch, _)) = best else { return Ok(None) };
        stretch.whole = piece.closed() && !met_at(&ends, k, piece.start, steps)?;
        walked = Some(now);
        if let Some(home) = homes.get_mut(now.run) {
            home.push(stretch);
        }
    }
    Ok(Some(homes))
}

/// The stretches of `track` with those the library cut apart only because a zone of another path ends there (at one of the points `seams`) made one again.
fn joined(track: &Track, mut stretches: Vec<Stretch>, seams: &[Point]) -> Vec<Stretch> {
    let seam = |place: f64| around(seams, track.at(place), SEAM).next().is_some();
    stretches.sort_by(|a, b| a.from.total_cmp(&b.from));
    let mut out: Vec<Stretch> = Vec::new();
    for next in stretches {
        match out.last_mut() {
            Some(last) if (last.to - next.from).abs() <= SAME && seam(next.from) => {
                *last = Stretch { from: last.from, to: next.to, piece: None, whole: false }
            }
            _ => out.push(next),
        }
    }
    let Some((first, last)) = out.first().copied().zip(out.last().copied()) else { return out };
    if track.closed() && !first.whole && (last.to - first.from - track.count()).abs() <= SAME && seam(first.from) {
        if out.len() == 1 {
            return vec![Stretch { from: 0.0, to: track.count(), piece: None, whole: true }];
        }
        out.remove(0);
        if let Some(last) = out.last_mut() {
            *last = Stretch { from: last.from, to: first.to + track.count(), piece: None, whole: false };
        }
    }
    out
}

/// Cuts the stretch that goes through `place`, unless one ends within [`MERGE`] of it.
fn split(track: &Track, stretches: &mut Vec<Stretch>, place: f64) {
    for i in 0..stretches.len() {
        let Some(one) = stretches.get_mut(i) else { return };
        let Some(at) = track.within(place, one.from, one.to) else { continue };
        if one.whole {
            *one = Stretch { from: at, to: at + track.count(), piece: None, whole: false };
        } else if !track.short(one.from, at, MERGE) && !track.short(at, one.to, MERGE) {
            let rest = Stretch { from: at, to: one.to, piece: None, whole: false };
            *one = Stretch { from: one.from, to: at, piece: None, whole: false };
            stretches.push(rest);
        }
        return;
    }
}

/// The places the earlier path `a` of a touch is cut at in its zone, which are the places of the touch: where it is cut already, where one of the ends `tips` of the open paths
/// lies on either of the two, and with none of these where the two touch, where it is cut now. No place at all when `a` has no stretch there: a path before it has it.
fn places(a: &Track, b: &Track, touch: &Touch, stretches: &mut Vec<Stretch>, tips: &[Point], steps: &mut u64) -> Result<Vec<f64>, Problem> {
    let (first, second) = (touch.first, touch.second);
    charge(steps, 4 + stretches.len() as u64)?;
    if !stretches.iter().any(|s| a.within(first.at, s.from, s.to).is_some()) {
        return Ok(Vec::new());
    }
    let mut found: Vec<f64> = Vec::new();
    let add = |place: f64, found: &mut Vec<f64>| {
        if !found.iter().any(|other| a.short(place.min(*other), place.max(*other), MERGE)) {
            found.push(place);
        }
    };
    for end in stretches.iter().filter(|s| !s.whole).flat_map(|s| [s.from, s.to]) {
        if let Some(place) = a.within(end, first.from, first.to) {
            add(place, &mut found);
        }
    }
    let middle = a.at(first.at);
    let reach = [a.at(first.from), a.at(first.to), b.at(second.from), b.at(second.to)].iter().map(|p| p.distance(middle)).fold(0.0, f64::max);
    for tip in around(tips, middle, reach + MERGE) {
        charge(steps, 2 * NEAREST)?;
        let ((place, off), (_, other)) = (a.near(first.at, tip), b.near(second.at, tip));
        if off.min(other) <= MERGE
            && let Some(place) = a.within(place, first.from, first.to)
        {
            add(place, &mut found);
        }
    }
    if found.is_empty() {
        found.push(first.at);
    }
    for place in &found {
        split(a, stretches, *place);
    }
    Ok(found)
}

/// Puts the gap back into the later path `track`: its pieces on both sides go on to the first and the last of the `cuts`, and what lies between two cuts is a piece, unless it
/// is `shared` with an earlier path. When no piece ends at the gap, an earlier path has this one's stretch there.
fn fill(track: &Track, stretches: &mut Vec<Stretch>, gap: &Gap, cuts: &[f64], shared: &[(f64, f64)]) {
    let (Some(first), Some(last)) = (cuts.first(), cuts.last()) else { return };
    let tips = track.tips();
    // A path that starts or ends in the gap has no piece on that side of it but what lies in the gap.
    if tips.is_some_and(|[start, _]| gap.from <= start) {
        stretches.push(Stretch { from: gap.from, to: gap.from, piece: None, whole: false });
    }
    if tips.is_some_and(|[_, end]| gap.to >= end) {
        stretches.push(Stretch { from: gap.to, to: gap.to, piece: None, whole: false });
    }
    let before = stretches.iter().position(|s| same(track, s.to, gap.from));
    let after = stretches.iter().rposition(|s| same(track, s.from, gap.to));
    if let Some(piece) = before.and_then(|i| stretches.get_mut(i)) {
        *piece = Stretch { from: piece.from, to: piece.to + (first - gap.from), piece: None, whole: false };
    }
    if let Some(piece) = after.and_then(|i| stretches.get_mut(i)) {
        *piece = Stretch { from: piece.from + (last - gap.to), to: piece.to, piece: None, whole: false };
    }
    if before.is_some() || after.is_some() {
        for (from, to) in cuts.iter().zip(cuts.iter().skip(1)) {
            if !shared.iter().any(|(low, high)| *low <= from + SAME && to - SAME <= *high) {
                stretches.push(Stretch { from: *from, to: *to, piece: None, whole: false });
            }
        }
    }
}

/// The places of `gap` on the later path, in order, and the stretches of it that it shares with the earlier ones.
fn cuts_in(
    tracks: &[Track],
    touches: &[Touch],
    homes: &mut [Vec<Stretch>],
    gap: &Gap,
    tips: &[Point],
    steps: &mut u64,
) -> Result<(Vec<f64>, Spans), Problem> {
    let (mut cuts, mut shared): (Vec<f64>, Spans) = (Vec::new(), Vec::new());
    let own = |b: &Track, place: f64| b.within(place, gap.from, gap.to).unwrap_or(gap.from).clamp(gap.from, gap.to);
    for touch in gap.touches.iter().filter_map(|i| touches.get(*i)) {
        let (Some(a), Some(b), Some(stretches)) = (tracks.get(touch.first.run), tracks.get(touch.second.run), homes.get_mut(touch.first.run)) else {
            continue;
        };
        let mut on: Vec<f64> = Vec::new();
        for place in places(a, b, touch, stretches, tips, steps)? {
            charge(steps, NEAREST)?;
            on.push(own(b, b.near(touch.second.at, a.at(place)).0.clamp(touch.second.from, touch.second.to)));
        }
        if let (Some(low), Some(high)) = (on.iter().copied().reduce(f64::min), on.iter().copied().reduce(f64::max)) {
            shared.push((low, high));
        }
        cuts.extend(on);
    }
    let first = gap.touches.first().and_then(|i| touches.get(*i));
    let Some((b, second)) = first.and_then(|t| tracks.get(t.second.run).map(|b| (b, t.second))) else { return Ok((cuts, shared)) };
    if cuts.is_empty() {
        cuts.push(own(b, second.at));
    }
    cuts.sort_by(f64::total_cmp);
    cuts.dedup_by(|next, kept| b.short(*kept, *next, MERGE));
    // A cut a hair from an end of the path is that end.
    if let Some([start, end]) = b.tips() {
        for cut in &mut cuts {
            *cut = if b.short(start, *cut, MERGE) {
                start
            } else if b.short(*cut, end, MERGE) {
                end
            } else {
                *cut
            };
        }
    }
    Ok((cuts, shared))
}

/// Whether `piece` lies along `other` from end to end, one way or the other.
fn lies_along(other: &Run, piece: &Run) -> bool {
    let follows = |other: &Run| {
        other.start.distance(piece.start) <= MERGE
            && other.end().distance(piece.end()) <= MERGE
            && Track::of(other).follow(0.0, piece, MERGE).is_some()
    };
    follows(other) || follows(&other.reversed())
}

/// The `pieces` without those a touch cuts that lie along an earlier one: a stretch two paths share is kept once.
fn once(pieces: Vec<(Run, bool)>, steps: &mut u64) -> Result<Vec<(Run, bool)>, Problem> {
    let (runs, touched): (Vec<Run>, Vec<bool>) = pieces.into_iter().unzip();
    let ends = ends_of(&runs);
    let mut again = vec![false; runs.len()];
    for ((k, piece), again) in runs.iter().enumerate().zip(&mut again).filter(|((k, _), _)| touched.get(*k) == Some(&true)) {
        for entries in ends_about(&ends, piece.start) {
            charge(steps, entries.len() as u64)?;
            for (other, _) in entries.iter().filter(|(other, at)| *other < k && at.distance(piece.start) <= MERGE) {
                charge(steps, 2 * NEAREST * piece.segs.len() as u64)?;
                *again |= runs.get(*other).is_some_and(|other| lies_along(other, piece));
            }
        }
    }
    Ok(runs.into_iter().zip(touched).zip(again).filter(|(_, again)| !again).map(|(piece, _)| piece).collect())
}

/// The pieces of the paths `runs`, which touch at `touches`, in the order of R35, each with whether a touch cuts it. `None` when a piece of the library's lies on none of the
/// paths, and the paths are to be cut without the touches.
pub(in crate::draw::shapeops) fn cut(runs: &[Run], tracks: &[Track], touches: &[Touch]) -> Result<Option<Vec<(Run, bool)>>, Problem> {
    let mut steps = STEPS;
    let mut own: Vec<Vec<usize>> = vec![Vec::new(); tracks.len()];
    for (i, touch) in touches.iter().enumerate() {
        if let Some(list) = own.get_mut(touch.second.run) {
            list.push(i);
        }
    }
    let gaps: Vec<Vec<Gap>> = tracks.iter().zip(&own).map(|(track, own)| gaps_of(track, touches, own)).collect();
    let mut given: Vec<Run> = Vec::new();
    let (mut seams, mut tips): (Vec<Point>, Vec<Point>) = (Vec::new(), Vec::new());
    for ((run, track), gaps) in runs.iter().zip(tracks).zip(&gaps) {
        if gaps.is_empty() {
            given.push(run.clone());
        } else {
            given.extend(between(track, gaps));
        }
        seams.extend(
            gaps.iter().flat_map(|g| [g.from, g.to]).filter(|end| track.tips().is_none_or(|tips| !tips.contains(end))).map(|end| track.at(end)),
        );
        tips.extend(track.tips().into_iter().flatten().map(|tip| track.at(tip)));
    }
    let (seams, tips) = (by_x(seams), by_x(tips));
    let made = ops::trim_pieces(&given)?;
    let Some(homes) = homes(tracks, &made, &mut steps).map_err(|_| too_many())? else { return Ok(None) };
    let mut homes: Vec<Vec<Stretch>> = homes.into_iter().zip(tracks).map(|(home, track)| joined(track, home, &seams)).collect();
    for (run, track) in tracks.iter().enumerate() {
        for gap in gaps.get(run).into_iter().flatten() {
            let (cuts, shared) = cuts_in(tracks, touches, &mut homes, gap, &tips, &mut steps).map_err(|_| too_many())?;
            if let Some(home) = homes.get_mut(run) {
                fill(track, home, gap, &cuts, &shared);
            }
        }
    }
    let mut out: Vec<(Run, bool)> = Vec::new();
    for ((run, track), mut home) in runs.iter().zip(tracks).zip(homes) {
        // A closed path is told from its first cut on, and the piece that holds its start comes last.
        let start = |s: &Stretch| if track.closed() && !s.whole { (s.from + SAME).rem_euclid(track.count()) } else { s.from };
        home.retain(|s| s.to > s.from);
        home.sort_by(|a, b| start(a).total_cmp(&start(b)));
        for one in home {
            let piece = match one.piece.and_then(|k| made.get(k)) {
                Some(piece) => piece.clone(),
                None if one.whole => run.clone(),
                None => track.stretch(one.from, one.to),
            };
            if piece.has_extent() {
                out.push((piece, one.piece.is_none() && !one.whole));
            }
        }
    }
    once(out, &mut steps).map(Some).map_err(|_| too_many())
}
