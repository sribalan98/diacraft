//! A scene as the fit reads it: its camera and its solids.

use super::Budget;
use super::PathWalk;
use super::SolidStyle;
use crate::write::model::kept_styles::KeptStyles;
use crate::write::splice::shapes::scene_turn::Camera;
use crate::write::splice::shapes::scene_turn::IDENTITY;
use crate::write::splice::shapes::scene_turn::Solid;
use crate::write::splice::shapes::scene_turn::Unfit;
use crate::write::splice::shapes::scene_turn::V3;
use crate::write::splice::shapes::scene_turn::along;
use crate::write::splice::shapes::scene_turn::extent2;
use crate::write::splice::shapes::scene_turn::extent3;
use crate::write::splice::shapes::scene_turn::is_gap;
use crate::write::splice::shapes::scene_turn::list_map;
use crate::write::splice::shapes::scene_turn::minus;
use crate::write::splice::shapes::scene_turn::number;
use crate::write::splice::shapes::scene_turn::parse_terms;
use crate::write::splice::shapes::scene_turn::plus;
use crate::write::splice::shapes::scene_turn::triple;
use diacraft_doc::{Passthrough, RawElement, RawNode};

const MOST_SOLIDS: usize = 4096;

const MOST_NUMBERS: usize = 100_000;

const MOST_SEGMENTS: usize = 720;

/// The most work the solids of one scene may cost to read: the bytes of every path and the points carried round every lathe, summed over the solids (a scene past it is not predicted).
const MOST_WORK: usize = 2_000_000;

enum PathToken {
    Cmd(char),
    Num(f64),
}

/// A scene as the fit reads it: its camera and its solids.
#[derive(Clone, Debug)]
pub(crate) struct SceneIn {
    pub(super) camera: Camera,
    pub(super) solids: Result<Vec<Solid>, Unfit>,
    /// The work reading the solids cost: the writer charges it to its own budget.
    pub(super) work: usize,
}

impl SceneIn {
    /// The scene whose attributes `attr` gives and whose children are `children`, the solids' styles looked for in `styles`. `None` for a camera whose attributes are no triples.
    pub(crate) fn of(attr: &dyn Fn(&str) -> Option<String>, children: &Passthrough, styles: KeptStyles<'_>) -> Option<SceneIn> {
        let (solids, work) = solids_of(children, styles);
        Some(SceneIn { camera: Camera::of(attr)?, solids, work })
    }
}

fn local(name: &str) -> &str {
    name.rsplit(':').next().unwrap_or(name)
}

/// The attribute of an element by its local name.
fn attr_local<'a>(el: &'a RawElement, name: &str) -> Option<&'a str> {
    el.attrs.iter().find(|(n, _)| local(n) == name).map(|(_, v)| v)
}

/// The style of a solid: the graphic style `name` the document kept of the scene's part, whose properties are read; the defaults for a name nothing kept.
fn solid_style(styles: KeptStyles<'_>, name: Option<&str>) -> SolidStyle {
    let mut style = SolidStyle::default();
    let Some(name) = name else { return style };
    let found = styles.graphic(name);
    let props = found.and_then(|s| {
        s.element.children.iter().find_map(|node| match node {
            RawNode::Element(el) if local(&el.name) == "graphic-properties" => Some(el),
            _ => None,
        })
    });
    let Some(props) = props else { return style };
    if let Some(depth) = attr_local(props, "depth").and_then(number) {
        style.depth = depth;
    }
    if let Some(angle) = attr_local(props, "end-angle").and_then(|a| a.trim().parse::<f64>().ok()).filter(|a| a.is_finite()) {
        style.end_angle = angle;
    }
    if let Some(segments) = attr_local(props, "horizontal-segments").and_then(|a| a.trim().parse::<usize>().ok()) {
        style.segments = segments;
    }
    if let Some(scale) = attr_local(props, "back-scale").and_then(|a| a.trim().trim_end_matches('%').parse::<f64>().ok()) {
        style.back_scale = scale;
    }
    style
}

/// The numbers and the commands of an SVG path.
fn path_tokens(d: &str) -> Option<Vec<PathToken>> {
    let bytes = d.as_bytes();
    let mut out = Vec::new();
    let mut i = 0usize;
    while i < bytes.len() {
        let c = char::from(*bytes.get(i)?);
        if is_gap(c) {
            i += 1;
        } else if c.is_ascii_alphabetic() {
            out.push(PathToken::Cmd(c));
            i += 1;
        } else {
            let start = i;
            let digits = |at: &mut usize| {
                while bytes.get(*at).is_some_and(|b| b.is_ascii_digit() || *b == b'.') {
                    *at += 1;
                }
            };
            if matches!(c, '+' | '-') {
                i += 1;
            }
            digits(&mut i);
            if matches!(bytes.get(i), Some(b'e' | b'E')) {
                i += 1;
                if matches!(bytes.get(i), Some(b'+' | b'-')) {
                    i += 1;
                }
                digits(&mut i);
            }
            let value = d.get(start..i)?.parse::<f64>().ok().filter(|v| v.is_finite())?;
            out.push(PathToken::Num(value));
        }
        if out.len() > MOST_NUMBERS {
            return None;
        }
    }
    Some(out)
}

/// How many numbers a path command takes. `None` for one this module does not read (an arc, a smooth curve).
fn path_arity(command: char) -> Option<usize> {
    match command.to_ascii_uppercase() {
        'M' | 'L' => Some(2),
        'H' | 'V' => Some(1),
        'Q' => Some(4),
        'C' => Some(6),
        _ => None,
    }
}

/// The points of an SVG path that bound it: the ends of its segments and the places where a curve turns. `None` for a path with an arc, a smooth curve or a number too many.
fn path_points(d: &str, budget: &mut Budget) -> Option<Vec<(f64, f64)>> {
    budget.take(d.len()).ok()?;
    let tokens = path_tokens(d)?;
    let mut walk = PathWalk::default();
    let mut command: Option<char> = None;
    let mut i = 0usize;
    while i < tokens.len() {
        if let Some(PathToken::Cmd(c)) = tokens.get(i) {
            command = Some(*c);
            i += 1;
            if matches!(*c, 'Z' | 'z') {
                walk.cur = walk.start;
                continue;
            }
        }
        let c = command?;
        let count = path_arity(c)?;
        let args = (0..count)
            .map(|k| match tokens.get(i + k) {
                Some(PathToken::Num(n)) => Some(*n),
                _ => None,
            })
            .collect::<Option<Vec<f64>>>()?;
        i += count;
        walk.segment(c, &args);
        // The numbers that follow a move are lines.
        if c.eq_ignore_ascii_case(&'m') {
            command = Some(if c.is_ascii_lowercase() { 'l' } else { 'L' });
        }
    }
    (!walk.out.is_empty()).then_some(walk.out)
}

/// The box of an extrusion: its profile in x and y, and z from 0 to the style's depth.
fn extrude_box(d: &str, style: &SolidStyle, budget: &mut Budget) -> Option<(V3, V3)> {
    let (lo, hi) = extent2(&path_points(d, budget)?);
    Some(([lo.0, lo.1, 0.0], [hi.0, hi.1, style.depth]))
}

/// The box of a lathe: its profile turned about the y axis from 0 through the style's end angle, from x towards -z, in the style's segments.
#[expect(clippy::cast_precision_loss, reason = "the segment count is held to MOST_SEGMENTS (720), so it and k are exact in f64")]
fn rotate_box(d: &str, style: &SolidStyle, budget: &mut Budget) -> Option<(V3, V3)> {
    if style.segments == 0 || style.segments > MOST_SEGMENTS {
        return None;
    }
    let profile = path_points(d, budget)?;
    budget.take(profile.len().saturating_mul(style.segments.saturating_add(1))).ok()?;
    let turned = (0..=style.segments).flat_map(|k| {
        let (s, c) = (style.end_angle * k as f64 / style.segments as f64).to_radians().sin_cos();
        profile.iter().map(move |(x, y)| [x * c, *y, -x * s])
    });
    extent3(turned)
}

/// A solid of the scene from its element.
fn solid_of(el: &RawElement, styles: KeptStyles<'_>, budget: &mut Budget) -> Result<Option<Solid>, Unfit> {
    let kind = local(&el.name);
    if !matches!(kind, "cube" | "sphere" | "extrude" | "rotate") {
        return match kind {
            "scene" => Err(Unfit::Nested),
            "light" => Ok(None),
            _ => Err(Unfit::Unreadable),
        };
    }
    let style = solid_style(styles, attr_local(el, "style-name"));
    let triple_of = |name: &str| attr_local(el, name).and_then(triple);
    let own = match kind {
        "cube" => triple_of("min-edge").zip(triple_of("max-edge")).map(|(a, b)| {
            let pick = |f: fn(f64, f64) -> f64| [f(a[0], b[0]), f(a[1], b[1]), f(a[2], b[2])];
            (pick(f64::min), pick(f64::max))
        }),
        "sphere" => triple_of("center").zip(triple_of("size")).map(|(c, s)| (minus(c, along(s, 0.5)), plus(c, along(s, 0.5)))),
        "extrude" | "rotate" => {
            if (style.back_scale - 100.0).abs() > 1e-9 {
                return Err(Unfit::BackScale);
            }
            let d = attr_local(el, "d").ok_or(Unfit::Unreadable)?;
            if kind == "extrude" { extrude_box(d, &style, budget) } else { rotate_box(d, &style, budget) }
        }
        _ => None,
    };
    let (lo, hi) = own.ok_or(Unfit::Unreadable)?;
    let map = match attr_local(el, "transform") {
        Some(text) => {
            budget.take(text.len())?;
            list_map(&parse_terms(text).ok_or(Unfit::Unreadable)?).ok_or(Unfit::Unreadable)?
        }
        None => IDENTITY,
    };
    Ok(Some(Solid { lo, hi, map }))
}

/// The solids among the children a scene kept, and the work reading them cost. The first thing the fit cannot read is the reason it is not predicted.
fn solids_of(children: &Passthrough, styles: KeptStyles<'_>) -> (Result<Vec<Solid>, Unfit>, usize) {
    let mut budget = Budget(MOST_WORK);
    let found = read_solids(children, styles, &mut budget);
    (found, MOST_WORK.saturating_sub(budget.0))
}

fn read_solids(children: &Passthrough, styles: KeptStyles<'_>, budget: &mut Budget) -> Result<Vec<Solid>, Unfit> {
    let mut out = Vec::new();
    for placed in children.iter() {
        let RawNode::Element(el) = &placed.node else { continue };
        if !el.name.starts_with("dr3d:") {
            continue;
        }
        if out.len() >= MOST_SOLIDS {
            return Err(Unfit::Unreadable);
        }
        if let Some(solid) = solid_of(el, styles, budget)? {
            out.push(solid);
        }
    }
    Ok(out)
}

#[cfg(test)]
#[path = "../../../../../../../unit-tests/crates/odg/src/write/splice/shapes/scene_turn/scene_in/tests.rs"]
mod tests;
