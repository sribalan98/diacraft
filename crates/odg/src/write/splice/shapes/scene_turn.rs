//! The turn of a 3-D scene, worked out as LibreOffice fits a scene into its box (the bullet on objects written again, items 5
//! and 6); the splice writer and the model writer both write a scene through [`turned_scene`].
//!
//! ODF gives `dr3d:scene` no `draw:transform`, so the turn goes into `dr3d:transform`, and LibreOffice maps the upright box of the projected scene
//! onto the scene's frame, x and y each by its own scale. The writer boxes each solid by its own terms ([`Solid`]), carries the eight corners by the
//! scene's terms and projects them ([`Axes::project`]); it adds its own terms last, a stretch when the frame is not in the scene's proportions and
//! the turn about the line of sight (`scale (<k> 1 1)` and `rotatez (<degrees>)` for a camera on the z axis, else one `matrix`), and places the
//! upright box of the carried corners so that the middle of the unturned picture, turned, falls on the frame's middle. Where the fit is not predicted
//! ([`Unfit`]), the turn is written in the upright box of the turned frame ([`upright_box`]), and the save says so.
mod axes;
mod budget;
mod camera;
mod map;
mod path_walk;
mod scene_in;
mod solid;
mod solid_style;

use crate::read::values::units::{HUNDREDTHS_PER_INCH, length};
use axes::Axes;
use budget::Budget;
pub(crate) use camera::Camera;
use map::Map;
use path_walk::PathWalk;
pub(crate) use scene_in::SceneIn;
pub(crate) use solid::Solid;
use solid_style::SolidStyle;

/// The most terms of a `dr3d:transform` read, solids of a scene, numbers of a path and segments of a lathe.
const MOST_TERMS: usize = 256;

/// The stretch is left out when the frame's proportions are the scene's within this.
const NO_STRETCH: f64 = 1e-4;
/// A turn smaller than this is no turn.
const NO_TURN: f64 = 1e-9;

const IDENTITY: Map = Map { m: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]], t: [0.0; 3] };

/// Why a scene's fit is not predicted: the save writes (a)'s box and says so ([`crate::SaveNote::SceneTurnApproximate`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Unfit {
    /// A perspective scene with no `dr3d:vrp`: LibreOffice places a camera of its own.
    NoVrp,
    /// An extrusion whose `dr3d:back-scale` is not 100%.
    BackScale,
    /// A `dr3d:scene` inside the scene.
    Nested,
    /// A solid, a term or an outline the writer cannot read.
    Unreadable,
}

// ---- the terms of a dr3d:transform ----------------------------------------------------------------------------------------------------------------------------

/// A term of a `dr3d:transform`: its name and its numbers (a length in hundredths of a millimetre, an angle in degrees).
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Term {
    name: String,
    args: Vec<f64>,
}

/// What the fit gives: the terms added, and the box (the middle and the size, inches, y up).
struct Fit {
    added: Vec<String>,
    centre: (f64, f64),
    size: (f64, f64),
}

/// What the scene was written with: the turn it has in DiaCraft's data and the size of its frame.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Was {
    pub turn: f64,
    pub size: (f64, f64),
}

/// What the scene is now: the middle of its frame and its size (inches, y up), and its turn (radians, its flips undone).
#[derive(Clone, Copy, Debug)]
pub(crate) struct Now {
    pub centre: (f64, f64),
    pub size: (f64, f64),
    pub turn: f64,
}

/// A scene written for the turn and the flips it has now.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Turned {
    /// The scene's `dr3d:transform`: empty for no term left.
    pub list: String,
    /// The middle and the size of the box it is written in (inches, y up).
    pub centre: (f64, f64),
    pub size: (f64, f64),
    /// Why the box is (a)'s and not the fit's: the save notes it.
    pub unfit: Option<Unfit>,
    /// The work reading the solids cost, which the writer charges.
    pub work: usize,
}

type V3 = [f64; 3];

// ---- vectors and maps ---------------------------------------------------------------------------------------------------------------------------------------

fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn along(a: V3, k: f64) -> V3 {
    [a[0] * k, a[1] * k, a[2] * k]
}

fn plus(a: V3, b: V3) -> V3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

fn minus(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

/// A number of a term or a triple: a length with a unit is read in hundredths of a millimetre, as a plain number is (`translate (4000 0 0)` drew as `translate (4cm 0cm 0cm)`).
fn number(token: &str) -> Option<f64> {
    let value = match length(token) {
        Some(l) => l.inches * HUNDREDTHS_PER_INCH,
        None => token.parse::<f64>().ok()?,
    };
    value.is_finite().then_some(value)
}

fn is_gap(c: char) -> bool {
    c.is_ascii_whitespace() || c == ','
}

/// The terms of a `dr3d:transform`, in order. `None` for a text that is no list of terms.
pub(crate) fn parse_terms(text: &str) -> Option<Vec<Term>> {
    let mut out = Vec::new();
    let mut rest = text.trim_start_matches(is_gap);
    while !rest.is_empty() {
        if out.len() >= MOST_TERMS {
            return None;
        }
        let (name, after) = rest.split_once('(')?;
        let (inside, tail) = after.split_once(')')?;
        let args = inside.split(is_gap).filter(|a| !a.is_empty()).map(number).collect::<Option<Vec<f64>>>()?;
        out.push(Term { name: name.trim().to_owned(), args });
        rest = tail.trim_start_matches(is_gap);
    }
    Some(out)
}

/// Where each term of a list starts and ends, in order. `None` for a text that is no list of terms.
fn spans_of(text: &str) -> Option<Vec<(usize, usize)>> {
    let mut out = Vec::new();
    let mut at = 0usize;
    loop {
        let rest = text.get(at..)?;
        at += rest.len() - rest.trim_start_matches(is_gap).len();
        let rest = text.get(at..)?;
        if rest.is_empty() {
            return Some(out);
        }
        if out.len() >= MOST_TERMS {
            return None;
        }
        let end = at + rest.find(')')? + 1;
        out.push((at, end));
        at = end;
    }
}

/// Whether two terms say the same (the numbers within 1E-6).
fn same_term(a: &str, b: &str) -> bool {
    match (parse_terms(a).as_deref(), parse_terms(b).as_deref()) {
        (Some([x]), Some([y])) => x.name == y.name && x.args.len() == y.args.len() && x.args.iter().zip(&y.args).all(|(p, q)| (p - q).abs() <= 1e-6),
        _ => false,
    }
}

fn turn_about(axis: usize, degrees: f64) -> Map {
    let (s, c) = degrees.to_radians().sin_cos();
    let m = match axis {
        0 => [[1.0, 0.0, 0.0], [0.0, c, -s], [0.0, s, c]],
        1 => [[c, 0.0, s], [0.0, 1.0, 0.0], [-s, 0.0, c]],
        _ => [[c, -s, 0.0], [s, c, 0.0], [0.0, 0.0, 1.0]],
    };
    Map { m, t: [0.0; 3] }
}

/// The map a term does. `None` for a term this module does not read (a skew).
fn term_map(term: &Term) -> Option<Map> {
    Some(match (term.name.as_str(), term.args.as_slice()) {
        ("rotatex", [a]) => turn_about(0, *a),
        ("rotatey", [a]) => turn_about(1, *a),
        ("rotatez", [a]) => turn_about(2, *a),
        ("scale", [x, y, z]) => Map { m: [[*x, 0.0, 0.0], [0.0, *y, 0.0], [0.0, 0.0, *z]], t: [0.0; 3] },
        ("translate", [x, y, z]) => Map { t: [*x, *y, *z], ..IDENTITY },
        ("matrix", a) if a.len() == 12 => {
            // Twelve numbers: three columns of the linear part, then the translation.
            let at = |r: usize, c: usize| a.get(c * 3 + r).copied().unwrap_or(0.0);
            Map {
                m: [[at(0, 0), at(0, 1), at(0, 2)], [at(1, 0), at(1, 1), at(1, 2)], [at(2, 0), at(2, 1), at(2, 2)]],
                t: [a.get(9).copied().unwrap_or(0.0), a.get(10).copied().unwrap_or(0.0), a.get(11).copied().unwrap_or(0.0)],
            }
        }
        _ => return None,
    })
}

/// The map of a whole list, its terms acting first to last.
fn list_map(terms: &[Term]) -> Option<Map> {
    terms.iter().try_fold(IDENTITY, |acc, term| Some(acc.then(&term_map(term)?)))
}

// ---- the camera -----------------------------------------------------------------------------------------------------------------------------------------------

/// `(x y z)`.
fn triple(text: &str) -> Option<V3> {
    let inside = text.trim().strip_prefix('(')?.strip_suffix(')')?;
    let numbers = inside.split(is_gap).filter(|a| !a.is_empty()).map(number).collect::<Option<Vec<f64>>>()?;
    <V3>::try_from(numbers).ok()
}

// ---- the solids -----------------------------------------------------------------------------------------------------------------------------------------------

fn corners(lo: V3, hi: V3) -> [V3; 8] {
    let pick = |upper: bool, axis: usize| if upper { hi[axis] } else { lo[axis] };
    let mut out = [[0.0; 3]; 8];
    for (i, corner) in out.iter_mut().enumerate() {
        *corner = [pick(i & 1 != 0, 0), pick(i & 2 != 0, 1), pick(i & 4 != 0, 2)];
    }
    out
}

fn extent3(points: impl Iterator<Item = V3>) -> Option<(V3, V3)> {
    let mut found: Option<(V3, V3)> = None;
    for p in points {
        let (lo, hi) = found.get_or_insert((p, p));
        for ((l, h), v) in lo.iter_mut().zip(hi.iter_mut()).zip(p) {
            *l = l.min(v);
            *h = h.max(v);
        }
    }
    found
}

fn extent2(points: &[(f64, f64)]) -> ((f64, f64), (f64, f64)) {
    let (mut lo, mut hi) = ((f64::INFINITY, f64::INFINITY), (f64::NEG_INFINITY, f64::NEG_INFINITY));
    for p in points {
        lo = (lo.0.min(p.0), lo.1.min(p.1));
        hi = (hi.0.max(p.0), hi.1.max(p.1));
    }
    (lo, hi)
}

// ---- the fit ------------------------------------------------------------------------------------------------------------------------------------------------------

/// The box a scene is written in when its frame is turned by `angle` and the fit is not predicted ((a)'s box): the upright box of the turned frame, about the same middle.
pub(crate) fn upright_box(size: (f64, f64), angle: f64) -> (f64, f64) {
    let (s, c) = angle.sin_cos();
    (size.0 * c.abs() + size.1 * s.abs(), size.0 * s.abs() + size.1 * c.abs())
}

/// The picture of the scene's box under `base`: its eight corners projected.
fn picture(scene: &SceneIn, ax: &Axes, base: &[Term]) -> Result<Vec<(f64, f64)>, Unfit> {
    if scene.camera.perspective && scene.camera.vrp.is_none() {
        return Err(Unfit::NoVrp);
    }
    let solids = scene.solids.as_ref().map_err(|e| *e)?;
    let (lo, hi) = extent3(solids.iter().filter_map(Solid::world_box).flat_map(|(lo, hi)| [lo, hi])).ok_or(Unfit::Unreadable)?;
    let map = list_map(base).ok_or(Unfit::Unreadable)?;
    let points = corners(lo, hi).into_iter().map(|c| ax.project(map.apply(c))).collect::<Option<Vec<(f64, f64)>>>().ok_or(Unfit::Unreadable)?;
    let (qlo, qhi) = extent2(&points);
    if qhi.0 - qlo.0 <= 1e-9 || qhi.1 - qlo.1 <= 1e-9 {
        return Err(Unfit::Unreadable);
    }
    Ok(points)
}

/// The ratio of the frame `size`'s proportions to the picture's (x over y): 1 for a frame in the scene's own proportions.
fn ratio(points: &[(f64, f64)], size: (f64, f64)) -> f64 {
    let (lo, hi) = extent2(points);
    (size.0 / (hi.0 - lo.0)) / (size.1 / (hi.1 - lo.1))
}

/// The terms to add to `base` and the box, for a frame (its middle and its size, inches, y up) turned by `turn` (radians).
fn fit(scene: &SceneIn, ax: &Axes, base: &[Term], frame: ((f64, f64), (f64, f64)), turn: f64) -> Result<Fit, Unfit> {
    let points = picture(scene, ax, base)?;
    let (qlo, qhi) = extent2(&points);
    let (centre, size) = frame;
    let sy = size.1 / (qhi.1 - qlo.1);
    let mut k = ratio(&points, size);
    let stretch = (k - 1.0).abs() > NO_STRETCH;
    if !stretch {
        k = 1.0;
    }
    let (s, c) = turn.sin_cos();
    let carry = |p: (f64, f64)| (p.0 * k * c - p.1 * s, p.0 * k * s + p.1 * c);
    let moved: Vec<(f64, f64)> = points.iter().map(|p| carry(*p)).collect();
    let (lo, hi) = extent2(&moved);
    let middle = carry(((qlo.0 + qhi.0) / 2.0, (qlo.1 + qhi.1) / 2.0));
    let mut added = Vec::with_capacity(2);
    if stretch {
        added.push(ax.stretch_term(k));
    }
    added.push(ax.turn_term(turn));
    Ok(Fit {
        added,
        centre: (centre.0 + sy * ((lo.0 + hi.0) / 2.0 - middle.0), centre.1 + sy * ((lo.1 + hi.1) / 2.0 - middle.1)),
        size: (sy * (hi.0 - lo.0), sy * (hi.1 - lo.1)),
    })
}

// ---- the list of terms ----------------------------------------------------------------------------------------------------------------------------------------

fn still(turn: f64) -> bool {
    super::super::super::elements::own::wrap_turn(turn).abs() <= NO_TURN
}

/// The list without the terms DiaCraft added for the turn the scene had (`was`): the turn term, and the stretch before it. A turn term the camera does not say, or one that is not last, leaves
/// the list as it is.
fn strip_added(held: &str, scene: &SceneIn, ax: &Axes, was: &Was) -> String {
    let mut list = held.trim().to_owned();
    if still(was.turn) {
        return list;
    }
    let cut = |list: &mut String, from: usize| {
        list.truncate(from);
        *list = list.trim_end().to_owned();
    };
    let last = |list: &str| spans_of(list).and_then(|spans| spans.last().copied());
    let Some((from, to)) = last(&list) else { return list };
    if !list.get(from..to).is_some_and(|term| same_term(term, &ax.turn_term(was.turn))) {
        return list;
    }
    cut(&mut list, from);
    let Some((from, to)) = last(&list) else { return list };
    let before = list.get(..from).unwrap_or_default();
    let expected = parse_terms(before).and_then(|base| picture(scene, ax, &base).ok()).map(|points| ax.stretch_term(ratio(&points, was.size)));
    if expected.is_some_and(|stretch| list.get(from..to).is_some_and(|term| same_term(term, &stretch))) {
        cut(&mut list, from);
    }
    list
}

/// The list with the mirror of each axis of `toggled` (x, y) put last, or taken out when the list already ends with it, so that a flip and a flip back leave the list as it was.
fn mirrored_list(held: &str, ax: &Axes, toggled: (bool, bool)) -> String {
    let mirrors = [ax.mirror_term(0), ax.mirror_term(1)];
    let spans = spans_of(held).unwrap_or_default();
    let term = |(from, to): (usize, usize)| held.get(from..to).unwrap_or_default();
    // The mirrors the list ends with: they commute, so any of them may be taken out.
    let first = spans.iter().rposition(|s| !mirrors.iter().any(|m| same_term(term(*s), m))).map_or(0, |at| at + 1);
    let mut gone: Vec<usize> = Vec::new();
    let mut put: Vec<&str> = Vec::new();
    for (axis, mirror) in mirrors.iter().enumerate() {
        if !(if axis == 0 { toggled.0 } else { toggled.1 }) {
            continue;
        }
        match (first..spans.len()).rev().find(|i| !gone.contains(i) && spans.get(*i).is_some_and(|s| same_term(term(*s), mirror))) {
            Some(i) => gone.push(i),
            None => put.push(mirror),
        }
    }
    if gone.is_empty() {
        let mut out = held.trim().to_owned();
        for mirror in put {
            if !out.is_empty() {
                out.push(' ');
            }
            out.push_str(mirror);
        }
        return out;
    }
    let kept = spans.iter().enumerate().filter(|(i, _)| !gone.contains(i)).map(|(_, s)| term(*s));
    kept.chain(put).collect::<Vec<&str>>().join(" ")
}

fn joined(list: &str, added: &[String]) -> String {
    let mut out = list.to_owned();
    for term in added {
        if !out.is_empty() {
            out.push(' ');
        }
        out.push_str(term);
    }
    out
}

/// **A scene's `dr3d:transform` and box for the flips and the turn it has now** (the bullet on objects written again, items 5 and 6): the list `held` without the terms DiaCraft added for the turn
/// it had (`was`), the mirror of each axis of `toggled` put last (or taken out, when the list ends with it), and, for a turn, the terms the fit works out ([`fit`]) with the box it makes.
/// With no turn the box is the frame. `None` for a camera that gives no axis.
pub(crate) fn turned_scene(held: &str, scene: &SceneIn, toggled: (bool, bool), was: &Was, now: &Now) -> Option<Turned> {
    let ax = Axes::of(&scene.camera)?;
    let mirrored = mirrored_list(&strip_added(held, scene, &ax, was), &ax, toggled);
    if still(now.turn) {
        return Some(Turned { list: mirrored, centre: now.centre, size: now.size, unfit: None, work: scene.work });
    }
    let outcome = parse_terms(&mirrored).ok_or(Unfit::Unreadable).and_then(|base| fit(scene, &ax, &base, (now.centre, now.size), now.turn));
    Some(match outcome {
        Ok(fit) => Turned { list: joined(&mirrored, &fit.added), centre: fit.centre, size: fit.size, unfit: None, work: scene.work },
        Err(why) => Turned {
            list: joined(&mirrored, &[ax.turn_term(now.turn)]),
            centre: now.centre,
            size: upright_box(now.size, now.turn),
            unfit: Some(why),
            work: scene.work,
        },
    })
}

#[cfg(test)]
#[path = "../../../../../../unit-tests/crates/odg/src/write/splice/shapes/scene_turn/tests.rs"]
mod tests;
