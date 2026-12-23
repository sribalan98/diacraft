//! Which figures of a stencil keep their fill (M-STENCIL).
//!
//! draw.io paints the figures one after another, each whole, and the sections of one shape fill together by odd crossings, so each filled figure is compared with the earlier ones
//! that still have their fill, in the stencil's own `w` by `h` space: inside one of them it loses its fill, round some of them they lose theirs, partly over one both keep theirs and
//! the shape is said to have gaps, and apart from all of them it keeps its fill. A figure left with neither fill nor line is no section.

use std::f64::consts::{FRAC_PI_2, PI, TAU};

use super::arc_of::{ArcForm, arc_form};
use super::figure::Figure;
use super::{Command, P, Painted};

/// The most pairs of lines compared for one stencil; past them the figures left keep their fill and the shape is counted.
const MOST_PAIRS: u64 = 1_000_000;

/// The most points the figures of one stencil are taken as; past them the figures left keep their fill and the shape is counted.
const MOST_POINTS: usize = 100_000;

/// The most lines one curve or arc is taken as.
const MOST_PIECES: u32 = 256;

/// The most pairs of boxes compared for one stencil, far past what a drawing needs; past them, as past the pairs of lines.
const MOST_BOXES: usize = 16_000_000;

/// The pairs of boxes that the read pays for as one pair of lines.
const BOXES_A_PAIR: usize = 16;

/// A figure as the closed polygons of its subpaths, with the box round them.
struct Polygons {
    subpaths: Vec<Vec<P>>,
    /// `(left, top, right, bottom)`.
    around: (f64, f64, f64, f64),
}

/// Where the parts of one outline are, as to the filled area of another: some inside, some outside. A part within the tolerance of the other outline is on it, and neither.
#[derive(Default)]
struct Parts {
    inside: bool,
    outside: bool,
}

/// What a comparison gave.
pub(super) struct Compared {
    /// Some figures lie partly over one another, or there were too many to compare.
    pub(super) overlap: bool,
    /// The work done, for the read to pay: the pairs of lines compared, one for each [`BOXES_A_PAIR`] pairs of boxes, and one for each point of the figures' outlines.
    pub(super) pairs: u64,
}

/// The work left to one stencil.
struct Budget {
    pairs: u64,
    points: usize,
    boxes: usize,
}

impl Budget {
    /// Takes `n` pairs of lines; false when they are not there.
    fn compare(&mut self, n: usize) -> bool {
        let n = u64::try_from(n).unwrap_or(u64::MAX);
        let Some(left) = self.pairs.checked_sub(n) else { return false };
        self.pairs = left;
        true
    }
}

/// Takes the fill from the figures that another one covers, as M-STENCIL says, and leaves out a figure that draws nothing after it.
pub(super) fn one_fill(figures: &mut Vec<Painted>, w: f64, h: f64) -> Compared {
    let tolerance = w.max(h) / 1000.0;
    let mut budget = Budget { pairs: MOST_PAIRS, points: MOST_POINTS, boxes: MOST_BOXES };
    let mut overlap = false;
    // The polygons of the figures compared so far, by their places in `figures`.
    let mut held: Vec<Option<Polygons>> = Vec::with_capacity(figures.len());
    for n in 0..figures.len() {
        let filled = figures.get(n).filter(|painted| painted.fill);
        let Some(painted) = filled else {
            held.push(None);
            continue;
        };
        let Some(new) = polygons(&painted.figure, tolerance, &mut budget.points) else {
            // The points were worked out as far as the last one left.
            budget.points = 0;
            overlap = true;
            break;
        };
        // The box of this figure is compared with that of each one before it.
        let Some(left) = budget.boxes.checked_sub(held.len()) else {
            overlap = true;
            break;
        };
        budget.boxes = left;
        let (mut inside, mut partly, mut covered) = (false, false, Vec::new());
        let mut spent = false;
        for (k, old) in held.iter().enumerate() {
            let Some(old) = old.as_ref().filter(|_| figures.get(k).is_some_and(|painted| painted.fill)) else { continue };
            if !shares_area(old.around, new.around) {
                continue;
            }
            let (Some(of_new), Some(of_old)) = (parts(&new, old, tolerance, &mut budget), parts(old, &new, tolerance, &mut budget)) else {
                spent = true;
                break;
            };
            if !of_new.outside && !of_old.inside {
                inside = true;
                break;
            }
            if !of_old.outside && !of_new.inside {
                covered.push(k);
                continue;
            }
            partly |= (of_new.inside && (of_new.outside || of_old.outside)) || (of_old.inside && (of_old.outside || of_new.outside));
        }
        if spent {
            overlap = true;
            break;
        }
        let lost = if inside { vec![n] } else { covered };
        overlap |= lost.is_empty() && partly;
        for k in lost {
            if let Some(painted) = figures.get_mut(k) {
                painted.fill = false;
            }
        }
        held.push(Some(new));
    }
    figures.retain(|painted| painted.fill || painted.line);
    let besides = (MOST_BOXES.saturating_sub(budget.boxes) / BOXES_A_PAIR).saturating_add(MOST_POINTS.saturating_sub(budget.points));
    Compared { overlap, pairs: MOST_PAIRS.saturating_sub(budget.pairs).saturating_add(u64::try_from(besides).unwrap_or(u64::MAX)) }
}

/// Whether two boxes share more than an edge or a corner.
fn shares_area(a: (f64, f64, f64, f64), b: (f64, f64, f64, f64)) -> bool {
    a.2.min(b.2) > a.0.max(b.0) && a.3.min(b.3) > a.1.max(b.1)
}

/// The lines of `polygons`, each as its two ends.
fn lines(polygons: &Polygons) -> impl Iterator<Item = (P, P)> + '_ {
    polygons.subpaths.iter().flat_map(|points| points.iter().copied().zip(points.iter().copied().cycle().skip(1)))
}

/// Where the parts of the outline of `subject` are as to `other`; `None` when the pairs of lines run out. Each line of `subject` is cut where it crosses a line of `other` and
/// beside each corner of `other` that is within the tolerance of it, so that each piece is wholly inside, outside or on `other`.
fn parts(subject: &Polygons, other: &Polygons, tolerance: f64, budget: &mut Budget) -> Option<Parts> {
    let across = lines(other).count();
    let mut found = Parts::default();
    let mut cuts = Vec::new();
    for (from, to) in lines(subject) {
        if !budget.compare(across) {
            return None;
        }
        cuts.clear();
        cuts.extend([0.0, 1.0]);
        for (a, b) in lines(other) {
            cuts.extend(crossing(from, to, a, b));
            cuts.extend(beside(from, to, a, tolerance));
        }
        cuts.sort_by(f64::total_cmp);
        for pair in cuts.windows(2) {
            let &[start, end] = pair else { continue };
            if end <= start {
                continue;
            }
            let at = (start + end) / 2.0;
            let middle = (from.0 + (to.0 - from.0) * at, from.1 + (to.1 - from.1) * at);
            if !budget.compare(across) {
                return None;
            }
            match inside(other, middle, tolerance) {
                Some(true) => found.inside = true,
                Some(false) => found.outside = true,
                None => {}
            }
        }
        // Both found: no line left can say more.
        if found.inside && found.outside {
            break;
        }
    }
    Some(found)
}

/// Where along the line from `from` to `to` the line from `a` to `b` crosses it, as a share of the first.
fn crossing(from: P, to: P, a: P, b: P) -> Option<f64> {
    let (d, e) = ((to.0 - from.0, to.1 - from.1), (b.0 - a.0, b.1 - a.1));
    let across = d.0 * e.1 - d.1 * e.0;
    if across == 0.0 {
        return None;
    }
    let off = (a.0 - from.0, a.1 - from.1);
    let along = (off.0 * e.1 - off.1 * e.0) / across;
    let on_other = (off.0 * d.1 - off.1 * d.0) / across;
    ((0.0..=1.0).contains(&on_other) && along > 0.0 && along < 1.0).then_some(along)
}

/// Where along the line from `from` to `to` the point `p` stands beside it, when it is within `tolerance` of it, as a share of the line.
fn beside(from: P, to: P, p: P, tolerance: f64) -> Option<f64> {
    let d = (to.0 - from.0, to.1 - from.1);
    let length = d.0 * d.0 + d.1 * d.1;
    if length <= 0.0 {
        return None;
    }
    let along = ((p.0 - from.0) * d.0 + (p.1 - from.1) * d.1) / length;
    let near = (from.0 + d.0 * along - p.0).hypot(from.1 + d.1 * along - p.1) <= tolerance;
    (near && along > 0.0 && along < 1.0).then_some(along)
}

/// Whether `p` is in the area that odd crossings fill, or `None` when it is within `tolerance` of the outline.
fn inside(polygons: &Polygons, p: P, tolerance: f64) -> Option<bool> {
    let mut odd = false;
    for (a, b) in lines(polygons) {
        let d = (b.0 - a.0, b.1 - a.1);
        let length = d.0 * d.0 + d.1 * d.1;
        let along = if length > 0.0 { (((p.0 - a.0) * d.0 + (p.1 - a.1) * d.1) / length).clamp(0.0, 1.0) } else { 0.0 };
        if (a.0 + d.0 * along - p.0).hypot(a.1 + d.1 * along - p.1) <= tolerance {
            return None;
        }
        if (a.1 > p.1) != (b.1 > p.1) && a.0 + (p.1 - a.1) / (b.1 - a.1) * d.0 > p.0 {
            odd = !odd;
        }
    }
    Some(odd)
}

/// `figure` as closed polygons within `tolerance` of it, taking their points from `left`; `None` when there are not enough.
fn polygons(figure: &Figure, tolerance: f64, left: &mut usize) -> Option<Polygons> {
    let subpaths = match figure {
        Figure::Path(commands) => subpaths(commands, tolerance, *left)?,
        Figure::Rect { x, y, w, h } => vec![vec![(*x, *y), (x + w, *y), (x + w, y + h), (*x, y + h)]],
        Figure::Round { x, y, w, h, share } => vec![rounded(*x, *y, *w, *h, *share, tolerance)],
        Figure::Ellipse { x, y, w, h } => {
            let (centre, rx, ry) = ((x + w / 2.0, y + h / 2.0), (w / 2.0).abs(), (h / 2.0).abs());
            let n = pieces(TAU, rx.max(ry), tolerance).max(8);
            let at = |k: u32| TAU * f64::from(k) / f64::from(n);
            vec![(0..n).map(|k| (centre.0 + rx * at(k).cos(), centre.1 + ry * at(k).sin())).collect()]
        }
    };
    let count = subpaths.iter().map(Vec::len).fold(0usize, usize::saturating_add);
    *left = left.checked_sub(count)?;
    let around =
        subpaths.iter().flatten().fold((f64::MAX, f64::MAX, f64::MIN, f64::MIN), |b, p| (b.0.min(p.0), b.1.min(p.1), b.2.max(p.0), b.3.max(p.1)));
    Some(Polygons { subpaths, around })
}

/// The lines an arc of `turn` radians and radius `r` is taken as, so that none is farther than `tolerance` from it.
fn pieces(turn: f64, r: f64, tolerance: f64) -> u32 {
    if r.is_nan() || r <= tolerance {
        return 1;
    }
    let step = 2.0 * (1.0 - tolerance / r).acos();
    #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "clamped to a few hundred")]
    let n = (turn.abs() / step).ceil().clamp(1.0, f64::from(MOST_PIECES)) as u32;
    n
}

/// The corners of a rounded rectangle, whose radius is `share` of its shorter side.
fn rounded(x: f64, y: f64, w: f64, h: f64, share: f64, tolerance: f64) -> Vec<P> {
    let (w, h) = (w.abs(), h.abs());
    let r = share * w.min(h);
    let n = pieces(FRAC_PI_2, r, tolerance);
    let quarter = |centre: P, from: f64| {
        (0..=n).map(move |k| {
            let t = from + FRAC_PI_2 * f64::from(k) / f64::from(n);
            (centre.0 + r * t.cos(), centre.1 + r * t.sin())
        })
    };
    quarter((x + w - r, y + r), -FRAC_PI_2)
        .chain(quarter((x + w - r, y + h - r), 0.0))
        .chain(quarter((x + r, y + h - r), FRAC_PI_2))
        .chain(quarter((x + r, y + r), PI))
        .collect()
}

/// The subpaths of a `path` as points: curves and arcs taken as lines within `tolerance`. Commands before the first `move` draw nothing.
fn subpaths(commands: &[Command], tolerance: f64, most: usize) -> Option<Vec<Vec<P>>> {
    let mut all: Vec<Vec<P>> = Vec::new();
    let mut points = 0usize;
    // The pen and the start of the subpath; `None` until a `move`.
    let mut pen: Option<(P, P)> = None;
    for command in commands {
        if let Command::Move(p) = *command {
            all.push(vec![p]);
            points = points.saturating_add(1);
            pen = Some((p, p));
            continue;
        }
        let Some((at, start)) = pen else { continue };
        let Some(current) = all.last_mut() else { continue };
        let before = current.len();
        let to = match *command {
            Command::Move(p) | Command::Line(p) => {
                current.push(p);
                p
            }
            Command::Quad(c, p) => {
                curve(current, tolerance, [at, c, p], |t, [a, c, b]| {
                    let u = 1.0 - t;
                    (u * u * a.0 + 2.0 * u * t * c.0 + t * t * b.0, u * u * a.1 + 2.0 * u * t * c.1 + t * t * b.1)
                });
                p
            }
            Command::Curve(c1, c2, p) => {
                curve(current, tolerance, [at, c1, c2, p], |t, [a, c1, c2, b]| {
                    let u = 1.0 - t;
                    let (ka, kc1, kc2, kb) = (u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t);
                    (ka * a.0 + kc1 * c1.0 + kc2 * c2.0 + kb * b.0, ka * a.1 + kc1 * c1.1 + kc2 * c2.1 + kb * b.1)
                });
                p
            }
            Command::Arc { rx, ry, rotation, large, sweep, to } => {
                match arc_form(at, rx, ry, rotation, large, sweep, to) {
                    ArcForm::Nothing => {}
                    ArcForm::Line => current.push(to),
                    ArcForm::Ellipse(arc) => {
                        let n = pieces(arc.sweep, arc.rx.max(arc.ry), tolerance);
                        current.extend((1..n).map(|k| arc.at(arc.start + arc.sweep * f64::from(k) / f64::from(n))));
                        current.push(to);
                    }
                }
                to
            }
            Command::Close => {
                current.push(start);
                start
            }
        };
        points = points.saturating_add(current.len().saturating_sub(before));
        if points > most {
            return None;
        }
        pen = Some((to, start));
    }
    Some(all)
}

/// The points of a Bézier with the control points `ends`, evaluated by `at`, pushed onto `out`: as many as keep it within `tolerance`, by the size of its second differences.
fn curve<const N: usize>(out: &mut Vec<P>, tolerance: f64, ends: [P; N], at: impl Fn(f64, [P; N]) -> P) {
    let bend = ends
        .windows(3)
        .filter_map(|w| <[P; 3]>::try_from(w).ok())
        .map(|[a, b, c]| (a.0 - 2.0 * b.0 + c.0).hypot(a.1 - 2.0 * b.1 + c.1))
        .fold(0.0, f64::max);
    let degree = f64::from(u8::try_from(N.saturating_sub(1)).unwrap_or(3));
    #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "clamped to a few hundred")]
    let n = (degree * (degree - 1.0) / 8.0 * bend / tolerance).sqrt().ceil().clamp(1.0, f64::from(MOST_PIECES)) as u32;
    out.extend((1..=n).map(|k| at(f64::from(k) / f64::from(n), ends)));
}
