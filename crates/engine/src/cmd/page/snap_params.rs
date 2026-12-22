//! The `snap` parameter of the editing commands, and the JSON a snap is told in. What each command snaps, the words it takes and its refusals are in
//! `docs/commands/page.md`, "What a command snaps" and "Words of `snap`".
//!
//! `snap` is left out, `false` or `null` for no snapping, `true` to snap by the document's own settings (`snap.settings`), or an object of the
//! words the command has ([`Words`]). `zoom` is the screen points to a paper inch (96 when it is not given) and `scaling` the screen's device pixels
//! to a point (1 when it is not given): a variable grid's pitch, its finest lines and how far a target pulls depend on them.
//! Each command snaps by [`crate::snap::snap`], the function the window's drags call. A word of another
//! command is refused in words, and not taken in silence.

mod ask;
mod settled;

use serde_json::{Map, Value, json};

use crate::error::{Result, bad};
use crate::snap::{Axis, DEFAULT_ZOOM, Glue, Hovered, MAX_HOVERED, Nudge, Over, P, SnapMark, SnapPage, Snapped};

// The box of the shapes that move, their own connection points, the edges a resize moves and whether a shape is square to the page are the snap
// module's (`snap/subject.rs`), so that a window's preview calls the same functions.
pub(in crate::cmd) use crate::snap::{
    MAX_OWN_SHAPES, MAX_SNAPPED_SHAPES, bounds_each, bounds_of, box_of, frame_of_shapes, is_square, own_points, own_points_each, resized_by,
    snaps_in_its_own_axes,
};
pub(in crate::cmd) use ask::{Ask, run_on, run_turn, run_with};
pub(in crate::cmd) use settled::{Settled, read_before_edit, read_for};

/// Every word of `snap` there is.
const ALL_WORDS: [&str; 8] = ["zoom", "scaling", "lock", "view", "keep", "radius", "nudge", "hovered"];

/// What a zoom must be beside a number above 0, for the words of a refusal: one at which the strongest pull is a distance on the page ([`crate::snap::takes_zoom`]).
pub(in crate::cmd) const ZOOM_WORDS: &str = "at which the strongest pull (999 points) is a distance on the page (5.6E-306 points to an inch or more)";

/// Which of the words of `snap` a command has beyond `zoom` and `view`.
#[derive(Clone, Copy, Debug)]
pub(in crate::cmd) struct Words {
    pub lock: bool,
    pub keep: bool,
    pub radius: bool,
    pub nudge: bool,
    pub hovered: bool,
}

impl Words {
    /// `zoom`, `scaling` and `view` only: a drop, a place, the ends of a new connector.
    pub const PLACE: Words = Words { lock: false, keep: false, radius: false, nudge: false, hovered: false };
    /// `connector.reconnect`: the end knows which shapes the pointer came near.
    pub const END: Words = Words { hovered: true, ..Words::PLACE };
    /// `shape.move`: the move keeps to an axis, or is one press of an arrow key.
    pub const MOVE: Words = Words { lock: true, nudge: true, ..Words::PLACE };
    /// `shape.resize`: the resize keeps the shape's proportions.
    pub const RESIZE: Words = Words { keep: true, ..Words::PLACE };
    /// `shape.rotate`: the turn knows how far the pointer is from the pin.
    pub const ROTATE: Words = Words { radius: true, ..Words::PLACE };

    /// The words, in the order the docs give them.
    fn names(&self) -> Vec<&'static str> {
        let mut names = vec!["zoom", "scaling", "view"];
        for (has, name) in [(self.lock, "lock"), (self.nudge, "nudge"), (self.keep, "keep"), (self.radius, "radius"), (self.hovered, "hovered")] {
            if has {
                names.push(name);
            }
        }
        names
    }

    /// "zoom, scaling and view", "zoom, scaling, view, lock and nudge".
    fn listed(&self) -> String {
        let names = self.names();
        match names.split_last() {
            Some((last, [])) => (*last).to_owned(),
            Some((last, rest)) => format!("{} and {last}", rest.join(", ")),
            None => String::new(),
        }
    }
}

/// The axis a `lock` names, `name` being the word as the caller wrote it.
pub(in crate::cmd) fn lock_word(v: Option<&Value>, cmd: &str, name: &str) -> Result<Option<Axis>> {
    match v {
        None | Some(Value::Null) => Ok(None),
        Some(Value::String(a)) if a == "x" => Ok(Some(Axis::X)),
        Some(Value::String(a)) if a == "y" => Ok(Some(Axis::Y)),
        Some(_) => Err(bad(cmd, format!("`{name}` must be \"x\" or \"y\""))),
    }
}

/// The four numbers of a `view`: `[x0, y0, x1, y1]`, every one a finite number.
pub(in crate::cmd) fn view_word(v: Option<&Value>, cmd: &str, name: &str) -> Result<Option<[f64; 4]>> {
    let refuse = || bad(cmd, format!("`{name}` must be four numbers [x0, y0, x1, y1]"));
    match v {
        None | Some(Value::Null) => Ok(None),
        Some(Value::Array(a)) => {
            let numbers: Option<Vec<f64>> = a.iter().map(|n| n.as_f64().filter(|n| n.is_finite())).collect();
            match numbers.as_deref() {
                Some([x0, y0, x1, y1]) => Ok(Some([*x0, *y0, *x1, *y1])),
                _ => Err(refuse()),
            }
        }
        Some(_) => Err(refuse()),
    }
}

/// Whether `keep` is asked: the one word it has is `"proportions"`.
pub(in crate::cmd) fn keep_word(v: Option<&Value>, cmd: &str, name: &str) -> Result<bool> {
    match v {
        None | Some(Value::Null) => Ok(false),
        Some(Value::String(k)) if k == "proportions" => Ok(true),
        Some(_) => Err(bad(cmd, format!("`{name}` must be \"proportions\""))),
    }
}

/// The shapes the pointer came near, the last one first: an array of at most [`MAX_HOVERED`] objects `{shape, x, y}`, each with the place of the shape the pointer was at.
pub(in crate::cmd) fn hovered_word(v: Option<&Value>, cmd: &str, name: &str) -> Result<Hovered> {
    let refuse = || {
        let what =
            format!("`{name}` must be an array of at most {MAX_HOVERED} objects {{shape, x, y}}: a shape the pointer came near and where, in inches");
        bad(cmd, what)
    };
    let list = match v {
        None | Some(Value::Null) => return Ok(Hovered::default()),
        Some(Value::Array(list)) if list.len() <= MAX_HOVERED => list,
        Some(_) => return Err(refuse()),
    };
    let over = |one: &Value| {
        let one = one.as_object().filter(|o| o.keys().all(|k| matches!(k.as_str(), "shape" | "x" | "y")))?;
        let number = |key: &str| one.get(key).and_then(Value::as_f64).filter(|n| n.is_finite());
        let shape = one.get("shape").and_then(Value::as_u64).and_then(|n| u32::try_from(n).ok())?;
        Some(Over { shape, at: (number("x")?, number("y")?) })
    };
    let over: Option<Vec<Over>> = list.iter().map(over).collect();
    over.map(|list| Hovered::new(&list)).ok_or_else(refuse)
}

/// The display's `scaling` (device pixels to a screen point): a finite number above 0, or `None` (1, 100% display scaling) when it is left out.
pub(in crate::cmd) fn scaling_word(v: Option<&Value>, cmd: &str, name: &str) -> Result<Option<f64>> {
    match v {
        None | Some(Value::Null) => Ok(None),
        Some(n) => Ok(Some(n.as_f64().filter(|n| n.is_finite() && *n > 0.0).ok_or_else(|| {
            bad(cmd, format!("`{name}` must be a number above 0: the screen's device pixels to a point (1 at 100% display scaling)"))
        })?)),
    }
}

/// The `tick` of a nudge, in inches: above 0, or `None` for the ruler's at the zoom.
pub(in crate::cmd) fn tick_word(v: Option<&Value>, cmd: &str, name: &str) -> Result<Option<f64>> {
    match v {
        None | Some(Value::Null) => Ok(None),
        Some(t) => Ok(Some(t.as_f64().filter(|t| t.is_finite() && *t > 0.0).ok_or_else(|| bad(cmd, format!("`{name}` must be a number above 0")))?)),
    }
}

/// The `snap` parameter of `p`, for a command that has the words `words`: `None` for no snapping.
pub(in crate::cmd) fn parse(p: &Value, cmd: &str, words: Words) -> Result<Option<Ask>> {
    match p.get("snap") {
        None | Some(Value::Null) | Some(Value::Bool(false)) => Ok(None),
        Some(Value::Bool(true)) => Ok(Some(Ask::at_zoom(DEFAULT_ZOOM))),
        Some(Value::Object(map)) => {
            let takes = words.names();
            if let Some(unknown) = map.keys().find(|k| !takes.contains(&k.as_str())) {
                let shown = crate::error::shown(unknown);
                return Err(if ALL_WORDS.contains(&unknown.as_str()) {
                    bad(cmd, format!("`snap.{shown}` is not a word of `{cmd}`, which takes {}", words.listed()))
                } else {
                    bad(cmd, format!("`snap` has an unknown key `{shown}`, and `{cmd}` takes {}", words.listed()))
                });
            }
            let lock = lock_word(map.get("lock"), cmd, "snap.lock")?;
            let zoom = match map.get("zoom") {
                None | Some(Value::Null) => DEFAULT_ZOOM,
                Some(v) => v
                    .as_f64()
                    .filter(|z| crate::snap::takes_zoom(*z))
                    .ok_or_else(|| bad(cmd, format!("`snap.zoom` must be a number above 0, {ZOOM_WORDS}")))?,
            };
            let scaling = scaling_word(map.get("scaling"), cmd, "snap.scaling")?;
            let view = view_word(map.get("view"), cmd, "snap.view")?;
            let keep = keep_word(map.get("keep"), cmd, "snap.keep")?;
            let radius = match map.get("radius") {
                None | Some(Value::Null) => None,
                Some(v) => {
                    Some(v.as_f64().filter(|r| r.is_finite() && *r >= 0.0).ok_or_else(|| bad(cmd, "`snap.radius` must be a number, 0 or more"))?)
                }
            };
            let nudge = match map.get("nudge") {
                None | Some(Value::Null) => None,
                Some(Value::Object(n)) => {
                    if let Some(unknown) = n.keys().find(|k| k.as_str() != "tick") {
                        return Err(bad(cmd, format!("`snap.nudge` has an unknown key `{}`; it takes tick", crate::error::shown(unknown))));
                    }
                    Some(tick_word(n.get("tick"), cmd, "snap.nudge.tick")?)
                }
                Some(_) => return Err(bad(cmd, "`snap.nudge` must be an object {tick}")),
            };
            let hovered = hovered_word(map.get("hovered"), cmd, "snap.hovered")?;
            Ok(Some(Ask { zoom, scaling, lock, view, keep, ratio: None, radius, nudge, pressed: None, frame: None, hovered }))
        }
        Some(_) => Err(bad(cmd, "`snap` must be true, false, or an object {zoom}")),
    }
}

/// How far a press of an arrow key goes, `snapped` being what the snap said of it (`None` when the call asked for no snap): to the next place it can snap to, however
/// far, and with nothing ahead (or with the Snap switch off, when the snap says nothing) one tick of the press. `shape.move` and `snap.at` both take it from here.
pub(in crate::cmd) fn nudged(snapped: Option<&Snapped>, press: Nudge) -> (f64, f64) {
    let by = |d: f64| if press.axis == Axis::X { (d, 0.0) } else { (0.0, d) };
    let tick = if press.forward { press.tick } else { -press.tick };
    match snapped {
        Some(sn) if sn.dx == 0.0 && sn.dy == 0.0 && sn.hits.is_empty() => by(tick),
        Some(sn) => (sn.dx, sn.dy),
        None => by(tick),
    }
}

/// The ruler's tick on `axis` at `zoom` on the page read `read`, in paper inches: how far an arrow key moves a shape when nothing is ahead. A page whose
/// ruler has none gives the pitch of the grid drawn at `zoom` on a display of `scaling`, and a page with neither (or none) an eighth of an inch.
pub(in crate::cmd) fn ruler_tick(read: Option<&SnapPage>, axis: Axis, zoom: f64, scaling: Option<f64>) -> f64 {
    let Some(snap_page) = read else { return 0.125 };
    let k = snap_page.k;
    snap_page.grid.ruler(axis, k, zoom).or_else(|| snap_page.grid.grid(axis, k, zoom, scaling.unwrap_or(1.0))).map_or(0.125, |m| m.pitch)
}

fn number(n: f64) -> Value {
    // A millionth of an inch: arithmetic noise does not reach a caller.
    json!((n * 1.0e6).round() / 1.0e6)
}

/// The marks of a snap, told: each is `{mark: "line" | "gap" | "place" | "extension", ...}` with `hit` (it was snapped to, or only holds where the box lands).
fn marks_json(marks: &[SnapMark]) -> Vec<Value> {
    let at = |p: P| json!([number(p.0), number(p.1)]);
    marks
        .iter()
        .map(|m| match m {
            SnapMark::Line { axis, normal, at: line, from, to, targets, shape, count, hit } => json!({
                "mark": "line", "axis": normal.map_or(json!(axis.name()), |_| Value::Null), "normal": normal.map(|t| number(t.to_degrees())), "at": number(*line),
                "from": at(*from), "to": at(*to), "targets": targets.iter().map(|t| t.name()).collect::<Vec<_>>(), "shape": shape, "count": count, "hit": hit,
            }),
            SnapMark::Gap { axis, normal, from, to, value, label, chain, own, hit } => json!({
                "mark": "gap", "axis": normal.map_or(json!(axis.name()), |_| Value::Null), "normal": normal.map(|t| number(t.to_degrees())), "from": at(*from), "to": at(*to),
                "value": number(*value), "label": label, "chain": chain, "own": own, "hit": hit,
            }),
            SnapMark::Place { at: place, target, shape, point, hit } => json!({
                "mark": "place", "at": at(*place), "target": target.name(), "shape": shape, "point": point, "hit": hit,
            }),
            SnapMark::Extension { kind, points, shape, hit } => json!({
                "mark": "extension", "option": kind.option(), "points": points.iter().map(|p| at(*p)).collect::<Vec<_>>(), "shape": shape, "hit": hit,
            }),
            SnapMark::Angle { pivot, degrees, label, matched, step, hit } => json!({
                "mark": "angle", "pivot": at(*pivot), "degrees": number(*degrees), "label": label, "matched": matched, "step": step.map(number), "hit": hit,
            }),
            SnapMark::Size { value, label, side, matched, count, hit } => json!({
                "mark": "size", "value": number(*value), "label": label, "side": [at(side.0), at(side.1)],
                "matched": matched.map(|(id, l)| json!({"shape": id, "side": [at(l.0), at(l.1)]})), "count": count, "hit": hit,
            }),
        })
        .collect()
}

/// A snap, told: `{dx, dy, hits: [...], marks: [...], glue, truncated, examined}`.
pub(in crate::cmd) fn snapped_json(s: &Snapped) -> Value {
    let hits: Vec<Value> = s
        .hits
        .iter()
        .map(|h| {
            let mut m = Map::new();
            m.insert("target".into(), json!(h.target.name()));
            if let Some(kind) = h.extension {
                m.insert("option".into(), json!(kind.option()));
            }
            if let Some(axis) = h.axis {
                m.insert("axis".into(), json!(axis.name()));
                m.insert("line".into(), number(h.line));
            }
            // A line along no axis (a side of a turned shape's own, a slanted guide): told by its normal in degrees and its offset along it.
            if let Some(normal) = h.normal {
                m.insert("normal".into(), number(normal.to_degrees()));
                m.insert("line".into(), number(h.line));
            }
            if let Some((x, y)) = h.at {
                m.insert("at".into(), json!([number(x), number(y)]));
            }
            m.insert("anchor".into(), json!(h.anchor.name()));
            if let Some(shape) = h.shape {
                m.insert("shape".into(), json!(shape));
            }
            if let Some(point) = h.point {
                m.insert("point".into(), json!(point));
            }
            if let Some((a, b)) = h.span {
                m.insert("span".into(), json!([number(a), number(b)]));
            }
            if let Some(gap) = h.gap {
                m.insert("gap".into(), number(gap));
            }
            Value::Object(m)
        })
        .collect();
    let glue = s.glue.map_or(Value::Null, |g| match g {
        Glue::ConnectionPoint { shape, point } => json!({ "kind": "connection_point", "shape": shape, "point": point }),
        Glue::Vertex { shape } => json!({ "kind": "vertex", "shape": shape }),
        Glue::Handle { shape } => json!({ "kind": "handle", "shape": shape }),
        Glue::Outline { shape } => json!({ "kind": "outline", "shape": shape }),
    });
    // The guides a box is held to, with the alignment cell each glues.
    let holds: Vec<Value> = s
        .holds
        .iter()
        .map(|h| json!({ "guide": h.guide, "axis": h.axis.name(), "anchor": h.anchor.name(), "cell": h.cell().map_or(Value::Null, |c| json!(c)) }))
        .collect();
    json!({ "dx": number(s.dx), "dy": number(s.dy), "hits": hits, "marks": marks_json(&s.marks), "angle": s.turned.map(|a| number(a.to_degrees())), "landed": s.landed.map(|l| json!([number(l.x0), number(l.y0), number(l.x1), number(l.y1)])), "frame": s.frame.map(|f| json!({"centre": [number(f.centre.0), number(f.centre.1)], "width": number(f.width), "height": number(f.height), "angle": number(f.angle.to_degrees())})), "glue": glue, "holds": holds, "truncated": s.truncated, "corner_boxes": s.corner_boxes, "examined": s.examined })
}
